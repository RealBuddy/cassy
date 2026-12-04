//! What a Claude language-server plugin needs on this host before the worker
//! settings that enable it do anything (cas-c8ed5): the plugin installed, and
//! its server binary on `PATH`. A gap leaves the plugin inactive; spawning is
//! unaffected, so it is a warning with the command that closes it.

use std::path::{Path, PathBuf};

use super::{Check, CheckStatus};
use crate::claude_lsp::{LspPlugin, binary_on_path, plugin_installed_in, plugins_for};

/// One row per plugin the project's language gets.
pub(super) fn checks(project: &Path) -> Vec<Check> {
    let config_dir = dirs::home_dir().map(|home| {
        let configured = std::env::var("CLAUDE_CONFIG_DIR").ok();
        crate::ui::factory::daemon::runtime::teams::claude_config_dir_from(&home, configured.as_deref())
    });
    plugins_for(project)
        .into_iter()
        .map(|plugin| {
            let installed = config_dir.as_deref().is_some_and(|dir| plugin_installed_in(dir, plugin));
            check(plugin, binary_on_path(plugin.binary), installed)
        })
        .collect()
}

fn check(plugin: &LspPlugin, server: Option<PathBuf>, plugin_installed: bool) -> Check {
    let name = format!("language server {}", plugin.binary);
    let mut gaps = Vec::new();
    if server.is_none() {
        gaps.push(format!("{} is not on PATH; run `{}`", plugin.binary, plugin.install));
    }
    if !plugin_installed {
        gaps.push(format!("the plugin is not installed; run `{}`", plugin.plugin_install_command()));
    }
    match (gaps.is_empty(), server) {
        (true, Some(path)) => Check::new(name, CheckStatus::Ok, format!("{} found at {}", plugin.plugin, path.display())),
        _ => Check::new(
            name,
            CheckStatus::Warning,
            format!("{} is inactive for Claude workers: {}", plugin.plugin, gaps.join("; ")),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude_lsp::TYPESCRIPT;

    #[test]
    fn each_gap_warns_with_the_command_that_closes_it_and_a_ready_plugin_is_ok() {
        let server = || Some(PathBuf::from("/usr/bin/typescript-language-server"));

        let no_server = check(&TYPESCRIPT, None, true);
        assert!(matches!(no_server.status, CheckStatus::Warning));
        assert!(no_server.message.contains(TYPESCRIPT.install));
        assert!(!no_server.message.contains(&TYPESCRIPT.plugin_install_command()));

        let not_installed = check(&TYPESCRIPT, server(), false);
        assert!(matches!(not_installed.status, CheckStatus::Warning));
        assert!(not_installed.message.contains(&TYPESCRIPT.plugin_install_command()));
        assert!(!not_installed.message.contains(TYPESCRIPT.install));

        assert!(matches!(check(&TYPESCRIPT, server(), true).status, CheckStatus::Ok));
    }
}
