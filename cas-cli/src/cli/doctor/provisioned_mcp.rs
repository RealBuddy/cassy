//! Doctor rows for the MCP servers Cassy provisions for every project: the
//! registration follows the row's launch rules, its prerequisites resolve, and
//! it starts within a bound. Starting lists tools only; Chrome itself launches
//! on a tool call, and the registration is headless.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use cmcp_core::config::{Config, ServerConfig};

use super::{Check, CheckStatus};
use crate::cli::tools_cmd::provisioned::{PROVISIONED, Problem, Provisioned};

/// A cold `npx` fetch of the package is the slow part.
const START_BOUND: Duration = Duration::from_secs(30);

/// Where a Chrome binary may be, by PATH name or absolute path.
const CHROME: [&str; 5] = [
    "google-chrome-stable",
    "google-chrome",
    "chrome",
    "chromium",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
];

#[derive(Debug, PartialEq, Eq)]
enum Absent {
    Command(String),
    Chrome,
}

/// The value of `flags` in `args`, written `--flag=value` or `--flag value`.
fn value_of<'a>(args: &'a [String], flags: &[&str]) -> Option<&'a str> {
    args.iter().enumerate().find_map(|(index, arg)| {
        flags.iter().find_map(|flag| match arg.strip_prefix(flag) {
            Some("") => args.get(index + 1).map(String::as_str),
            Some(rest) => rest.strip_prefix('='),
            None => None,
        })
    })
}

/// What the registration needs and `on_path` cannot find: its command, and a
/// Chrome unless it names its own or attaches to one already running.
fn absent(command: &str, args: &[String], on_path: impl Fn(&str) -> bool) -> Vec<Absent> {
    let mut found = Vec::new();
    if !on_path(command) {
        found.push(Absent::Command(command.to_string()));
    }
    let attaches = value_of(args, &["--browser-url", "--browserUrl", "--ws-endpoint", "--wsEndpoint"]).is_some();
    let chrome_present = match value_of(args, &["--executable-path", "--executablePath"]) {
        Some(path) => on_path(path),
        None => attaches || CHROME.iter().any(|candidate| on_path(candidate)),
    };
    if !chrome_present {
        found.push(Absent::Chrome);
    }
    found
}

/// Whether a provisioned row reports on `name`.
pub(super) fn owns(name: &str) -> bool {
    PROVISIONED.iter().any(|row| row.name == name)
}

fn fix(problem: &Problem, row: &Provisioned) -> String {
    match problem {
        Problem::NotStdio | Problem::Unrunnable => format!("{} must be a stdio server with a runnable command", row.name),
        Problem::Missing(flag) => format!("missing {flag}"),
        Problem::Forbidden(flag) => format!("remove {flag}"),
    }
}

fn starts(name: &str, server: &ServerConfig) -> Result<usize, String> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|error| format!("could not create the probe runtime: {error}"))?;
    let snapshot = runtime
        .block_on(cmcp_core::ProxyEngine::probe_configs(HashMap::from([(name.to_string(), server.clone())]), START_BOUND))
        .map_err(|error| format!("probe failed: {error}"))?;
    let upstream = snapshot.servers.into_iter().next().ok_or("probe returned no upstream")?;
    if upstream.state == cmcp_core::UpstreamState::Healthy {
        Ok(upstream.tool_count)
    } else {
        Err(upstream.last_error.or(upstream.last_error_code).unwrap_or_else(|| "no diagnostic detail".into()))
    }
}

fn broken(name: String, row: &Provisioned, problems: &[Problem]) -> Check {
    let fixes = problems.iter().map(|problem| fix(problem, row)).collect::<Vec<_>>().join("; ");
    Check::new(name, CheckStatus::Warning, format!("registration breaks its launch rules ({fixes}); run `cas tools init` to replace it"))
}

fn check_row(row: &Provisioned, config: &Config) -> Check {
    let name = format!("provisioned MCP {}", row.name);
    let Some(server) = config.servers.get(row.name) else {
        return Check::new(name, CheckStatus::Info, format!("not registered here; run `cas tools init` to register {} for this project", row.name));
    };
    let problems = row.problems(server);
    let ServerConfig::Stdio { command, args, .. } = server else { return broken(name, row, &problems) };
    if !problems.is_empty() {
        return broken(name, row, &problems);
    }
    let gone = absent(command, args, |candidate| cmcp_core::resolve_stdio_executable(candidate).is_some());
    if !gone.is_empty() {
        let fixes = gone
            .iter()
            .map(|missing| match missing {
                Absent::Command(command) => format!("`{command}` is not on PATH: install Node.js LTS (nodejs.org) so npx resolves"),
                Absent::Chrome => "no Google Chrome found: install Chrome stable, or add `--executable-path=<chrome>` to the registration's args".into(),
            })
            .collect::<Vec<_>>()
            .join("; ");
        return Check::new(name, CheckStatus::Warning, fixes);
    }
    match starts(row.name, server) {
        Ok(tools) => Check::new(name, CheckStatus::Ok, format!("headless and isolated; prerequisites resolve; started and listed {tools} tools")),
        Err(error) => Check::new(name, CheckStatus::Warning, format!("did not start within {}s: {error}. Review why by running the registered command by hand", START_BOUND.as_secs())),
    }
}

pub(super) fn checks(cas_root: &Path) -> Vec<Check> {
    let proxy = cas_root.join("proxy.toml");
    match Config::load_merged_with_sources(proxy.exists().then_some(proxy.as_path())) {
        Ok((config, _)) => PROVISIONED.iter().map(|row| check_row(row, &config)).collect(),
        Err(error) => vec![Check::new("provisioned MCP", CheckStatus::Warning, format!("cannot read the proxy config: {error}"))],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn absent_names_what_is_missing_and_honors_a_chosen_browser() {
        let nothing = |_: &str| false;
        let everything = |_: &str| true;
        let only_chrome = |candidate: &str| candidate == "google-chrome";
        assert_eq!(absent("npx", &args(&[]), nothing), [Absent::Command("npx".into()), Absent::Chrome]);
        assert!(absent("npx", &args(&[]), everything).is_empty());
        assert_eq!(absent("npx", &args(&[]), only_chrome), [Absent::Command("npx".into())]);
        // A registration that names its Chrome is judged on that path alone.
        let own = args(&["--executable-path", "/opt/chrome/chrome"]);
        assert_eq!(absent("npx", &own, only_chrome), [Absent::Command("npx".into()), Absent::Chrome]);
        assert!(absent("npx", &own, |candidate| candidate != "google-chrome").is_empty());
        // A registration that attaches to a running Chrome needs no local binary.
        assert!(absent("npx", &args(&["--browser-url=http://127.0.0.1:9222"]), |c| c == "npx").is_empty());
    }

    #[test]
    fn row_states_follow_the_registration_without_starting_a_broken_one() {
        let row = &PROVISIONED[0];
        let mut config = Config::default();
        assert!(matches!(check_row(row, &config).status, CheckStatus::Info));
        config.add_server(
            row.name.into(),
            ServerConfig::Stdio { command: "npx".into(), args: args(&["chrome-devtools-mcp@latest", "--autoConnect"]), env: Default::default() },
        );
        assert!(matches!(check_row(row, &config).status, CheckStatus::Warning));
    }
}
