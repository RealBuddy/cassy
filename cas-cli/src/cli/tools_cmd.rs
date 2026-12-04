//! `cas tools init`: seed `.cas/tools.toml` from the configs agents already
//! read, and report where those configs contradict each other.
//!
//! Sources: `.mcp.json`, the project and user Codex config, the proxy config,
//! the `[factory]` worker deny lists and the files `cas integrate` writes.
//! The seed describes what those sources allow today; it never grants more.
//! A role no source says anything about (the verifier) starts at none, and
//! the operator raises access by hand. The only file written is
//! `.cas/tools.toml`, and only tools it does not already list are added.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Subcommand;

use super::integrate::contradictions::{self, Contradiction, ContradictionKind};
use crate::hooks::handlers::handlers_events::glob_matches;
use crate::tools_manifest::{Access, Level, MANIFEST_FILE, RoleAccess, Tool, ToolsManifest};

/// Cassy's own MCP server keys (Claude Code `cas`, Codex `cs`); the shared
/// tool contract governs those, not the manifest.
const CASSY_SERVERS: [&str; 2] = ["cas", "cs"];

/// MCP servers the operator keeps out of every harness: Neon and Vercel are
/// used through their CLIs.
const CLI_ONLY_SERVERS: [&str; 2] = ["neon", "vercel"];

const NEON_COPY_VIA: &str = "factory action=db_branch_create";

const HEADER: &str = "# Tools agents use here. `cas tools init` only adds tools this file lacks;\n# edit access by hand.\n\n";

#[derive(Subcommand, Debug, Clone)]
pub enum ToolsCommands {
    /// Seed .cas/tools.toml from .mcp.json, the Codex config, proxy.toml, the
    /// factory deny lists and `cas integrate` outputs, and print every place
    /// they contradict each other. Existing entries are left as written.
    Init,
}

pub struct Seed {
    pub tools: BTreeMap<String, Tool>,
    pub contradictions: Vec<Contradiction>,
}

pub struct InitReport {
    pub added: Vec<String>,
    pub kept: usize,
    pub contradictions: Vec<Contradiction>,
}

#[derive(Default)]
struct ProxyFacts {
    /// Server name to its source file and, for a stdio server, its command.
    servers: BTreeMap<String, (String, Option<String>)>,
    read_only: BTreeSet<String>,
    supervisor_only: BTreeSet<String>,
}

#[cfg(feature = "mcp-proxy")]
fn proxy_facts(project_root: &Path, user_config: Option<&Path>) -> ProxyFacts {
    use cmcp_core::config::{Config, ServerConfig, WorkerAccess};
    let project = project_root.join(".cas").join("proxy.toml");
    let Ok((config, sources)) = Config::load_merged_with_sources_from(user_config, Some(project.as_path())) else {
        return ProxyFacts::default();
    };
    let mut facts = ProxyFacts::default();
    for (name, server) in &config.servers {
        let source = sources
            .get(name)
            .map(|path| path.strip_prefix(project_root).unwrap_or(path).display().to_string())
            .unwrap_or_default();
        let command = match server {
            ServerConfig::Stdio { command, .. } => Some(command.clone()),
            _ => None,
        };
        facts.servers.insert(name.clone(), (source, command));
        if matches!(config.worker_access.get(name), Some(WorkerAccess::ReadOnly)) {
            facts.read_only.insert(name.clone());
        }
        let routes: Vec<_> = config.allowlist.iter().filter(|route| route.server == *name || route.server == "*").collect();
        if !routes.is_empty() && routes.iter().all(|route| route.supervisor_only) {
            facts.supervisor_only.insert(name.clone());
        }
    }
    facts
}

#[cfg(not(feature = "mcp-proxy"))]
fn proxy_facts(_project_root: &Path, _user_config: Option<&Path>) -> ProxyFacts {
    ProxyFacts::default()
}

/// A command a proxy can start: not empty, not a flag, not a URL scheme.
fn runnable(command: &str) -> bool {
    let command = command.trim();
    !command.is_empty() && !command.starts_with('-') && !command.contains("://") && !matches!(command, "http" | "https")
}

fn mcp_json_servers(project_root: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(project_root.join(".mcp.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|document| document.get("mcpServers").and_then(serde_json::Value::as_object).map(|servers| servers.keys().cloned().collect()))
        .unwrap_or_default()
}

fn codex_servers(codex_dir: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(codex_dir.join("config.toml"))
        .ok()
        .and_then(|raw| toml::from_str::<toml::Table>(&raw).ok())
        .and_then(|document| document.get("mcp_servers").and_then(toml::Value::as_table).map(|servers| servers.keys().cloned().collect()))
        .unwrap_or_default()
}

/// Build the manifest the sources describe and every contradiction among them.
/// `home` holds the user's `.cas` and `.codex`; `user_proxy_config` is the
/// user-level proxy file.
pub fn seed(project_root: &Path, home: Option<&Path>, user_proxy_config: Option<&Path>) -> Seed {
    let user_cas_dir = home.map(|home| home.join(".cas"));
    let mut contradictions = contradictions::check_factory(project_root, user_cas_dir.as_deref());
    let mut tools: BTreeMap<String, Tool> = BTreeMap::new();

    if let Ok(binding) = crate::db_branch::project_binding(project_root) {
        let neon = tools.entry("neon".into()).or_default();
        neon.purpose = format!("Postgres for this app: Neon project {}", binding.project_id);
        neon.paved = Some(format!("neonctl --project-id {} --output json", binding.project_id));
        neon.skill = Some("neon-database".into());
        neon.copy_via = Some(NEON_COPY_VIA.into());
    }
    if project_root.join(super::integrate::vercel::REL_CLAUDE_SKILL).exists() {
        let vercel = tools.entry("vercel".into()).or_default();
        vercel.purpose = "Deployments and environment for this app".into();
        vercel.skill = Some("vercel-deployments".into());
    }
    if project_root.join(super::integrate::github::CLAUDE_SKILL_REL).exists() {
        let github = tools.entry("github".into()).or_default();
        github.purpose = "Issues, pull requests and CI for this repository".into();
        github.paved = Some("gh".into());
        github.skill = Some("github-repo".into());
    }

    let mut registrations = vec![
        (".mcp.json#mcpServers".to_string(), mcp_json_servers(project_root)),
        (".codex/config.toml#mcp_servers".to_string(), codex_servers(&project_root.join(".codex"))),
    ];
    if let Some(home) = home {
        registrations.push((format!("{}#mcp_servers", home.join(".codex/config.toml").display()), codex_servers(&home.join(".codex"))));
    }
    for (label, names) in &registrations {
        for name in names.iter().filter(|name| !CASSY_SERVERS.contains(&name.as_str())) {
            let tool = tools.entry(name.clone()).or_default();
            tool.surface = tool.surface.max(Level::Registered);
            if tool.purpose.is_empty() {
                tool.purpose = format!("MCP server `{name}` registered in {}", label.split('#').next().unwrap_or(label));
            }
            let lower = name.to_ascii_lowercase();
            if CLI_ONLY_SERVERS.iter().any(|banned| lower.contains(banned)) {
                contradictions.push(Contradiction {
                    kind: ContradictionKind::ForbiddenMcpRegistered,
                    source: format!("{label}.{name}"),
                    detail: "Neon and Vercel are used through their CLIs; remove the MCP registration".into(),
                });
            }
        }
    }

    let proxy = proxy_facts(project_root, user_proxy_config);
    for (name, (source, command)) in &proxy.servers {
        let tool = tools.entry(name.clone()).or_default();
        tool.surface = tool.surface.max(Level::Proxied);
        if tool.purpose.is_empty() {
            tool.purpose = format!("MCP server `{name}` behind the Cassy proxy");
        }
        if let Some(command) = command.as_deref().filter(|command| !runnable(command)) {
            contradictions.push(Contradiction {
                kind: ContradictionKind::MalformedProxyServer,
                source: format!("{source}#servers.{name}"),
                detail: format!("command {command:?} cannot run; give the server's real command or URL"),
            });
        }
    }

    let (denied_clis, denied_mcp) = contradictions::effective_worker_denials(&project_root.join(".cas"), user_cas_dir.as_deref());
    for cli in denied_clis.iter().map(|cli| cli.trim()).filter(|cli| !cli.is_empty()) {
        let lower = cli.to_ascii_lowercase();
        let owner = tools.keys().find(|name| !name.is_empty() && lower.starts_with(&name.to_ascii_lowercase())).cloned().unwrap_or(lower);
        let tool = tools.entry(owner).or_default();
        if tool.purpose.is_empty() {
            tool.purpose = format!("`{cli}` CLI, denied to workers");
        }
        tool.deny_cli.push(cli.to_string());
    }
    for (name, tool) in tools.iter_mut() {
        let probe = format!("mcp__{name}__tool");
        tool.deny_mcp = denied_mcp
            .iter()
            .map(|pattern| pattern.trim())
            .filter(|pattern| !pattern.is_empty() && glob_matches(pattern, &probe))
            .map(str::to_string)
            .collect();
        let cli_open = (tool.paved.is_some() || tool.skill.is_some()) && tool.deny_cli.is_empty();
        let mcp_open = tool.surface >= Level::Proxied && tool.deny_mcp.is_empty() && !proxy.supervisor_only.contains(name);
        let mut worker = match (cli_open || mcp_open, proxy.read_only.contains(name)) {
            (false, _) => Access::None,
            (true, true) => Access::Read,
            (true, false) => Access::Write,
        };
        if worker == Access::None && tool.copy_via.is_some() {
            worker = Access::Copy;
        }
        tool.access = RoleAccess { supervisor: Access::Write, worker, verifier: Access::None, interactive: Access::Write };
    }

    Seed { tools, contradictions }
}

/// Add the seeded tools `.cas/tools.toml` lacks and leave everything else in
/// it as written, so a second run changes nothing.
pub fn init(project_root: &Path, home: Option<&Path>, user_proxy_config: Option<&Path>) -> Result<InitReport> {
    let cas_dir = project_root.join(".cas");
    let present = ToolsManifest::load(&cas_dir)?;
    let Seed { tools, contradictions } = seed(project_root, home, user_proxy_config);
    let (kept, fresh): (BTreeMap<_, _>, BTreeMap<_, _>) = tools.into_iter().partition(|(name, _)| present.as_ref().is_some_and(|manifest| manifest.tools.contains_key(name)));
    let added: Vec<String> = fresh.keys().cloned().collect();
    if !fresh.is_empty() {
        let path = cas_dir.join(MANIFEST_FILE);
        let mut text = if present.is_some() {
            let mut existing = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            if !existing.ends_with('\n') {
                existing.push('\n');
            }
            existing.push('\n');
            existing
        } else {
            HEADER.to_string()
        };
        text.push_str(&toml::to_string(&ToolsManifest { tools: fresh }).context("rendering tools.toml")?);
        toml::from_str::<ToolsManifest>(&text).with_context(|| format!("{} cannot take new tables; add the missing tools by hand", path.display()))?;
        std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(InitReport { added, kept: kept.len(), contradictions })
}

/// The user-level proxy config path, when the proxy is built in.
fn user_proxy_config() -> Option<PathBuf> {
    #[cfg(feature = "mcp-proxy")]
    {
        cmcp_core::config::Scope::User.config_path().ok()
    }
    #[cfg(not(feature = "mcp-proxy"))]
    {
        None
    }
}

pub fn execute(cmd: &ToolsCommands, cas_root: &Path) -> Result<()> {
    match cmd {
        ToolsCommands::Init => {
            let project_root = cas_root.parent().context("the Cassy store has no project directory")?;
            let report = init(project_root, dirs::home_dir().as_deref(), user_proxy_config().as_deref())?;
            let file = format!(".cas/{MANIFEST_FILE}");
            if report.added.is_empty() {
                println!("{file} already lists all {} tools the sources describe.", report.kept);
            } else {
                println!("Added {} to {file} ({} already listed, left as written).", report.added.join(", "), report.kept);
            }
            if report.contradictions.is_empty() {
                println!("No contradictions between the tool sources.");
            } else {
                println!("{} contradiction(s):", report.contradictions.len());
                for contradiction in &report.contradictions {
                    println!("{}: {}", contradiction.source, contradiction.detail);
                }
            }
            Ok(())
        }
    }
}
