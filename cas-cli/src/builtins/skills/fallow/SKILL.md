---
name: fallow
description: Use when analyzing a JavaScript or TypeScript codebase for unused code, duplicates, circular dependencies, complexity, boundaries, feature flags, or runtime coverage.
license: MIT
metadata:
  managed_by: cas
  author: Bart Waardenburg
  version: 1.0.0
  homepage: https://docs.fallow.tools
  upstream: https://github.com/fallow-rs/fallow-skills
---

# Fallow: codebase intelligence for JavaScript and TypeScript

## Procedure

1. Run the smallest relevant analysis with
   `--format json --quiet 2>/dev/null; echo "exit=$?"`, then parse the JSON
   before deciding what to change. Exit 0 or 1 is a finished analysis (1 means
   findings). Any other exit code, empty stdout, or `"error": true` in the JSON
   is a failure: stop and investigate, never report it as a clean result.
2. Review findings against imports, entry points, and runtime evidence. Use
   `fix --dry-run` before `fix --yes`; keep a human in the loop for deletions.
3. Report the command, finding counts, remaining uncertainties, and any
   suppression or follow-up needed. The analysis is complete when its JSON was
   parsed and the result is summarized.

## When NOT to Use

- Runtime error analysis or debugging
- Type checking (use `tsc` for that)
- Linting style or formatting issues (use ESLint, Biome, Prettier)
- Security vulnerability scanning
- Bundle size analysis
- Projects that are not JavaScript or TypeScript

## Prerequisites

Fallow must be installed. If not available, install it:

```bash
npm install -g fallow          # prebuilt binaries (fastest)
# or
npx fallow dead-code --format json --quiet 2>/dev/null; echo "exit=$?" # run without installing
# or
cargo install fallow-cli        # build from source
```

## Agent Rules

1. **Always use `--format json --quiet 2>/dev/null`** for machine-readable output. The `2>/dev/null` discards stderr so progress messages and threshold warnings don't corrupt the JSON on stdout. Never use `2>&1`
2. **Preserve and read the exit status:** end every fallow command with `; echo "exit=$?"`, never `|| true`. The echo keeps a findings exit (1) from cancelling parallel Bash commands while still printing the code. `|| true` forces status 0, so a missing binary or a failed `npx` looks like a clean pass. Exit 0 and 1 are finished analyses; anything else, or `"error": true` in the JSON, is a failure
3. **Always `--dry-run` before `fix`**, then `fix --yes` to apply
4. **All output paths are relative** to the project root
5. **Never run `fallow watch`**. It is interactive and never exits
6. **Never run `fallow setup-hooks` or `fallow agent install`**. They write their own skill, hooks and `AGENTS.md` block into the project, which collide with Cassy-managed files

## References

- [CLI Reference](references/cli-reference.md): how to read the live command, flag, exit-code and MCP-tool reference from the installed binary
- [Gotchas](references/gotchas.md): common pitfalls, edge cases, and correct usage patterns
- [Patterns](references/patterns.md): workflow recipes for CI, monorepos, migration, and incremental adoption

## Common Workflows

### Audit a project for all dead code

Parse the JSON output. It contains arrays for each issue type (`unused_files`, `unused_exports`, `unused_types`, `unused_dependencies`, etc.) plus `total_issues` and `elapsed_ms` metadata. Each issue object includes an `actions` array with structured fix suggestions (action type, `auto_fixable` flag, description, and optional suppression comment). For dependency findings, a non-empty `used_in_workspaces` array means the package is imported elsewhere in the monorepo; treat it as a workspace placement issue and do not auto-remove it.

## Instructions

If `$ARGUMENTS` is provided, use it as the `--root` path or pass it as the target for the appropriate fallow command.
