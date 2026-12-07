### Fixed — Hooks

- **Plan mode is refused in a Cassy project** — Was: the generated PreToolUse matchers never selected `EnterPlanMode`, so the H-52 refusal only fired when the handler was called directly, and `TodoWrite` reached it only because `Write` matches it as a substring. Now: the default and factory matchers name `TodoWrite` and `EnterPlanMode`, saved default configs missing them converge to the same matcher, and the tracked `.claude/settings.json` carries both.
