//! The tool instructions every Cassy surface states the same way (cas-b538).
//!
//! The CLAUDE.md block, the MCP server instructions and the launch contracts
//! used to name different tool lists, and the worker test rule differed
//! between AGENTS.md, the assignment brief and the H-03 refusal. Each surface
//! now renders from these constants, and `cas integrate doctor` compares
//! project instruction files against them.

/// Cassy MCP tools a factory worker (and an interactive session) loads before
/// first use, in load order.
pub const WORKER_TOOLS: &[&str] = &["task", "memory", "search", "coordination"];

/// Cassy MCP tools a factory supervisor loads: the worker set plus `factory`.
pub const SUPERVISOR_TOOLS: &[&str] = &["task", "memory", "search", "coordination", "factory"];

/// The Claude Code `ToolSearch` query that loads `tools` under `prefix`.
pub fn toolsearch_query(prefix: &str, tools: &[&str]) -> String {
    let names: Vec<String> = tools.iter().map(|tool| format!("{prefix}{tool}")).collect();
    format!("select:{}", names.join(","))
}

/// The worker test rule as a literal, so `concat!` callers embed the same
/// bytes as [`WORKER_TEST_RULE`]. The H-03 pre-tool hook enforces it by
/// refusing every worker cargo build or test.
#[macro_export]
macro_rules! worker_test_rule {
    () => {
        "Workers never build or run tests locally. Commit and push: branch CI builds once and runs the suite before merge; red CI comes back to you."
    };
}

/// The worker test rule, worded once for AGENTS.md, the assignment brief and
/// the H-03 refusal.
pub const WORKER_TEST_RULE: &str = worker_test_rule!();
