## Core Concepts

**One tool contract (cas-b538).** Cassy states its tool instructions once, in
`cas_types::tool_contract`: the per-role tool lists (workers: task, memory,
search, coordination; supervisors add factory) and the worker test rule
("Workers never build or run tests locally. Commit and push: branch CI builds
once and runs the suite before merge; red CI comes back to you"). The CLAUDE.md
block, MCP server instructions, launch contract, assignment brief and the H-03
refusal render from it; H-03 refuses every worker cargo build or test.
`cas integrate doctor` reports where a project's CLAUDE.md, AGENTS.md or
factory deny lists contradict it.
