//! The per-role tool card at session start.
//!
//! One short block per role, built from the shared tool contract, that names
//! the real tools the reader can call and omits every line it cannot back.

use std::path::Path;

use cas_types::tool_contract::{SUPERVISOR_TOOLS, WORKER_TEST_RULE, WORKER_TOOLS};

use crate::db_branch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CardRole {
    Supervisor,
    Worker,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CardFacts {
    pub(crate) claude: bool,
    pub(crate) exa: bool,
    pub(crate) neon_project: Option<String>,
}

/// The one source of the card's facts; `.cas/tools.toml` replaces this body.
fn card_facts(cas_root: &Path) -> CardFacts {
    CardFacts {
        claude: crate::harness_policy::own_harness_from_env() == cas_mux::SupervisorCli::Claude,
        exa: std::env::var_os("PATH").is_some_and(|path| {
            std::env::split_paths(&path).any(|dir| dir.join("exa-search").is_file())
        }),
        neon_project: cas_root
            .parent()
            .and_then(|root| db_branch::project_binding(root).ok())
            .map(|binding| binding.project_id),
    }
}

pub(crate) fn render(role: CardRole, prefix: &str, facts: &CardFacts) -> String {
    let (label, tools) = match role {
        CardRole::Supervisor => ("supervisor", SUPERVISOR_TOOLS),
        CardRole::Worker => ("worker", WORKER_TOOLS),
    };
    let mut lines = vec![
        format!("Your tools ({label}):"),
        format!("- Cassy `{prefix}<tool>`: {}.", tools.join(", ")),
    ];
    if facts.claude {
        lines.push(
            "- Shell: `Bash`, capital B; search file contents with rg in it. Loaded schemas stay loaded: don't re-run ToolSearch."
                .to_string(),
        );
    }
    lines.push(match role {
        CardRole::Supervisor => {
            "- Tests: workers never build or run tests locally; they push and lane CI proves the change."
                .to_string()
        }
        CardRole::Worker => format!("- Tests: {WORKER_TEST_RULE}"),
    });
    if facts.exa {
        lines.push("- Web: `exa-search \"query\"` in the shell.".to_string());
    }
    if let Some(project) = &facts.neon_project {
        lines.push(match role {
            CardRole::Supervisor => format!(
                "- DB: Neon {project}; workers get copies via `{prefix}factory action=db_branch_create`."
            ),
            CardRole::Worker => format!(
                "- DB: Neon {project}. Ask the supervisor for a branch copy (it lands in {}). Production is read-only: `task action=start` prints the login.",
                db_branch::ENV_FILE
            ),
        });
    }
    lines.join("\n")
}

/// The card for this session's role and harness; none for any other role.
pub(crate) fn session_start_card(role: Option<&str>, cas_root: &Path) -> Option<String> {
    let role = match role {
        Some("supervisor") => CardRole::Supervisor,
        Some("worker") => CardRole::Worker,
        _ => return None,
    };
    Some(render(
        role,
        crate::harness_policy::own_tool_prefix(),
        &card_facts(cas_root),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::FactoryConfig;

    const TOOL_CARD_MAX_CHARS: usize = 600;

    #[test]
    fn each_role_card_names_its_tools_and_nothing_it_cannot_call() {
        let denied = FactoryConfig::default().worker_denied_clis;
        let full = CardFacts {
            claude: true,
            exa: true,
            neon_project: Some("representative-project-12345678".to_string()),
        };
        for prefix in ["mcp__cas__", "mcp__cs__", "cas__", "cas_"] {
            for facts in [&full, &CardFacts::default()] {
                let worker = render(CardRole::Worker, prefix, facts);
                let supervisor = render(CardRole::Supervisor, prefix, facts);
                assert_ne!(worker, supervisor);
                for (card, tools) in [(&worker, WORKER_TOOLS), (&supervisor, SUPERVISOR_TOOLS)] {
                    assert!(card.chars().count() <= TOOL_CARD_MAX_CHARS, "{card}");
                    let listed = card
                        .lines()
                        .find(|line| line.starts_with("- Cassy"))
                        .and_then(|line| line.rsplit_once(": "))
                        .map(|(_, list)| {
                            list.trim_end_matches('.').split(", ").collect::<Vec<_>>()
                        });
                    assert_eq!(listed.as_deref(), Some(tools), "{card}");
                }
                for supervisor_only in &SUPERVISOR_TOOLS[WORKER_TOOLS.len()..] {
                    assert!(!worker.contains(*supervisor_only), "{worker}");
                }
                assert!(!worker.contains("db_branch_create"), "{worker}");
                for cli in &denied {
                    assert!(!worker.contains(cli.as_str()), "{worker}");
                    assert!(!supervisor.contains(cli.as_str()), "{supervisor}");
                }
            }
        }
    }
}
