//! MCP servers the operator keeps out of every harness that a config still
//! registers (cas-d54b): doctor names them, and `--fix` removes them.

use std::path::Path;

use super::{Check, CheckStatus};
use crate::cli::Cli;
use crate::cli::integrate::removed_mcp::{self, Plan};
use crate::cli::tools_cmd::user_proxy_config;

const NAME: &str = "removed MCP servers";

fn listing(plans: &[Plan]) -> String {
    plans
        .iter()
        .map(|plan| format!("  {}: {}", plan.file.display(), plan.describe()))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn check(cas_root: &Path) -> Check {
    check_in(cas_root.parent().unwrap_or(Path::new(".")), dirs::home_dir().as_deref(), user_proxy_config().as_deref())
}

fn check_in(project_root: &Path, home: Option<&Path>, user_proxy: Option<&Path>) -> Check {
    let (plans, unreadable) = removed_mcp::scan(project_root, home, user_proxy);
    if plans.is_empty() && unreadable.is_empty() {
        return Check::new(NAME, CheckStatus::Ok, "no removed MCP server is registered");
    }
    let mut parts = Vec::new();
    if !plans.is_empty() {
        parts.push(format!(
            "{} config file(s) register MCP servers the operator keeps out of every harness:\n{}; run `cas doctor --fix` to preview their removal",
            plans.len(),
            listing(&plans)
        ));
    }
    if !unreadable.is_empty() {
        parts.push(format!("not checked: {}", unreadable.join("; ")));
    }
    Check::new(NAME, CheckStatus::Warning, parts.join("\n"))
}

pub(super) fn autofix(cas_root: &Path, yes: bool, cli: &Cli) -> Option<Check> {
    autofix_in(
        cas_root.parent().unwrap_or(Path::new(".")),
        dirs::home_dir().as_deref(),
        user_proxy_config().as_deref(),
        |summary| super::confirm_doctor_consent(cli, yes, summary),
    )
}

/// Remove the listed servers once `confirm` agrees; until then say what would change.
fn autofix_in(
    project_root: &Path,
    home: Option<&Path>,
    user_proxy: Option<&Path>,
    confirm: impl FnOnce(&str) -> bool,
) -> Option<Check> {
    let (plans, _) = removed_mcp::scan(project_root, home, user_proxy);
    if plans.is_empty() {
        return None;
    }
    let summary = format!(
        "Doctor found MCP servers the operator keeps out of every harness still registered:\n{}\nOnly those entries are removed; everything else in each file stays as written.",
        listing(&plans)
    );
    if !confirm(&summary) {
        return Some(Check::new(
            "auto-fix",
            CheckStatus::Info,
            format!("{summary} Dry run only; re-run `cas doctor --fix --yes` to apply."),
        ));
    }
    let mut problems = Vec::new();
    for plan in &plans {
        match plan.apply() {
            Ok(true) => {}
            Ok(false) => problems.push(format!("{} changed while it was being edited", plan.file.display())),
            Err(error) => problems.push(format!("{error:#}")),
        }
    }
    Some(if problems.is_empty() {
        Check::new(
            "auto-fix",
            CheckStatus::Ok,
            format!("fixed: removed MCP servers — edited {} config file(s)", plans.len()),
        )
    } else {
        Check::new(
            "auto-fix",
            CheckStatus::Warning,
            format!("removed MCP server cleanup incomplete: {}; re-run `cas doctor --fix --yes`", problems.join("; ")),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    /// Every regular file under `dir` with its bytes.
    fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in std::fs::read_dir(&next).unwrap().flatten() {
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    pending.push(entry.path());
                } else if kind.is_file() {
                    files.insert(entry.path(), std::fs::read(entry.path()).unwrap());
                }
            }
        }
        files
    }

    /// `after` only lost lines of `before`: none was rewritten or moved.
    fn only_lost_lines(before: &str, after: &str) -> bool {
        let mut rest = before.lines();
        after.lines().all(|line| rest.any(|candidate| candidate == line))
    }

    #[test]
    fn doctor_previews_then_removes_only_the_removed_servers_from_project_and_user_configs() {
        let project = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let (root, h) = (project.path(), home.path());

        let mcp = "{\n  \"mcpServers\": {\n    \"cas\": {\n      \"command\": \"cas\"\n    },\n    \"context7\": {\n      \"url\": \"https://mcp.context7.com/mcp\"\n    },\n    \"github\": {\n      \"type\": \"http\"\n    }\n  }\n}\n";
        let mcp_after = "{\n  \"mcpServers\": {\n    \"cas\": {\n      \"command\": \"cas\"\n    },\n    \"github\": {\n      \"type\": \"http\"\n    }\n  }\n}\n";
        let project_codex = "# kept note\n[mcp_servers.cs]\ncommand = \"cas\"\n\n# docs lookup\n[mcp_servers.context7]\nurl = \"https://mcp.context7.com/mcp\"\n\n[mcp_servers.context7.env]\nCONTEXT7_API_KEY = \"x\"\n\n[mcp_servers.playwright]\ncommand = \"npx\"\n";
        // Compact, with unicode escapes and a number form a re-serializer would change.
        let claude = r#"{"note":"\u2192 \u00e9","mcpServers":{"vercel":{"url":"x"},"keep":{"a":[1, 2]}},"n":1.50,"projects":{"p":{"mcpServers":{"context7":{},"mine":{"b":1}}},"q":{"mcpServers":{"context7":{}}}}}"#;
        let claude_after = r#"{"note":"\u2192 \u00e9","mcpServers":{"keep":{"a":[1, 2]}},"n":1.50,"projects":{"p":{"mcpServers":{"mine":{"b":1}}},"q":{"mcpServers":{}}}}"#;
        let account = "{\n  \"mcpServers\": {\n    \"neon\": {}\n  }\n}";
        let account_after = "{\n  \"mcpServers\": {}\n}";
        let base = "[mcp_servers.context7]\nurl = \"u\"\n\n[mcp_servers.playwright]\ncommand = \"npx\"\n";
        let clean = "# user note\n[mcp_servers.playwright]\ncommand = \"npx\"\n";
        let proxy = "allowlist = [\"exa.search\"]\n\n[servers.exa]\ntransport = \"stdio\"\ncommand = \"exa-mcp\"\n\n# docs lookup\n[servers.context7]\ntransport = \"http\"\nurl = \"https://mcp.context7.com/mcp\"\n\n[servers.context7.headers]\n";

        write(&root.join(".mcp.json"), mcp);
        write(&root.join(".codex/config.toml"), project_codex);
        write(&root.join(".cas/proxy.toml"), proxy);
        let user_proxy = h.join(".config/code-mode-mcp/config.toml");
        write(&user_proxy, proxy);
        write(&h.join(".claude.json"), claude);
        write(&h.join(".claude-a@x.com/.claude.json"), account);
        let base_path = h.join(".cas/codex-base/config.toml");
        write(&base_path, base);
        write(&h.join(".codex/config.toml"), clean);
        #[cfg(unix)]
        {
            let linked = h.join(".codex-a@x.com/config.toml");
            std::fs::create_dir_all(linked.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(&base_path, &linked).unwrap();
        }

        let before = (snapshot(root), snapshot(h));
        let preview = autofix_in(root, Some(h), Some(&user_proxy), |_| false).unwrap();
        assert!(matches!(preview.status, CheckStatus::Info), "{}", preview.message);
        assert_eq!((snapshot(root), snapshot(h)), before, "the dry run wrote a file");
        assert!(matches!(check_in(root, Some(h), Some(&user_proxy)).status, CheckStatus::Warning));

        let done = autofix_in(root, Some(h), Some(&user_proxy), |_| true).unwrap();
        assert!(matches!(done.status, CheckStatus::Ok), "{}", done.message);
        assert_eq!(read(&root.join(".mcp.json")), mcp_after);
        assert_eq!(read(&h.join(".claude.json")), claude_after);
        assert_eq!(read(&h.join(".claude-a@x.com/.claude.json")), account_after);
        for (file, original) in [
            (root.join(".codex/config.toml"), project_codex),
            (base_path.clone(), base),
            (root.join(".cas/proxy.toml"), proxy),
            (user_proxy.clone(), proxy),
        ] {
            let now = read(&file);
            assert!(!now.contains("context7"), "{}: {now}", file.display());
            assert!(only_lost_lines(original, &now), "{}: {now}", file.display());
        }
        assert!(read(&root.join(".codex/config.toml")).contains("[mcp_servers.playwright]"));
        assert!(read(&user_proxy).contains("[servers.exa]"));
        assert_eq!(read(&h.join(".codex/config.toml")), clean);
        #[cfg(unix)]
        assert_eq!(std::fs::read_link(h.join(".codex-a@x.com/config.toml")).unwrap(), base_path);

        assert!(matches!(check_in(root, Some(h), Some(&user_proxy)).status, CheckStatus::Ok));
        assert!(autofix_in(root, Some(h), Some(&user_proxy), |_| true).is_none());
    }
}
