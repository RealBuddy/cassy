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

/// The one targeted Rust test command shape a factory worker may run.
#[macro_export]
macro_rules! worker_test_command {
    () => {
        "cargo nextest run -p <crate> --lib -E 'test(<module::name>)'"
    };
}

/// The one Rust build check a factory worker may run.
#[macro_export]
macro_rules! worker_check_command {
    () => {
        "cargo check -p <crate> --lib"
    };
}

/// The worker test rule as a literal, so `concat!` callers embed the same
/// bytes as [`WORKER_TEST_RULE`]. It matches what the H-03 pre-tool hook
/// admits: the targeted nextest shape and the capped package check.
#[macro_export]
macro_rules! worker_test_rule {
    () => {
        concat!(
            "Workers run only the tests covering the lines they touched, before park. Rust: exactly `",
            $crate::worker_test_command!(),
            "` (`--test <harness>` instead of `--lib` for an integration test), and `",
            $crate::worker_check_command!(),
            "` (`--tests` when test files changed) as the only build; every other cargo build or test command is refused. ",
            "The full suite runs once on the landing tree: in the merge queue, else CI, else one supervisor run per epic."
        )
    };
}

/// The one targeted Rust test command shape a factory worker may run.
pub const WORKER_TEST_COMMAND: &str = worker_test_command!();
/// The one Rust build check a factory worker may run.
pub const WORKER_CHECK_COMMAND: &str = worker_check_command!();
/// The worker test rule, worded once for AGENTS.md, the assignment brief and
/// the H-03 refusal.
pub const WORKER_TEST_RULE: &str = worker_test_rule!();
