# Rule references at close

When a task or its newest supervisor brief cites a stakeholder rule that has `paths`, declare the code and test sites written because of that rule in the brief or the worker's close reason, not in source comments. A process-rule citation, one without stakeholder attribution or without `paths` (branching, PR target, release policy), does not require a declaration. Keep unrelated changes outside the rule's scope.

A declaration is the field name followed by a JSON array on one line. Leading bullets and trailing prose are allowed. A malformed array refuses close and names its line. The title, description, design and acceptance criteria can quote the syntax without declaring sites.

```text
Rule-driven sites: [{"rule_id":"<rule-id>","path":"src/sms.rs","anchor":"fn send_sms() {}","scope":"Only SMS sends"},{"rule_id":"<rule-id>","path":"tests/sms.rs","anchor":"fn rejects_out_of_scope_send() {}","scope":"Only SMS sends"}]
```

Paths are repository-relative. An anchor is the exact trimmed source line and must be unique in that file at the delivered Git tip. The `scope` must be a nonempty JSON string and match the stored `stakeholder.scope` verbatim when present. For older briefs that list anchors without scope, repeat those entries with scope in the close reason.

Close checks that every cited stakeholder rule has a declaration and that every declared site names a stored rule and a valid anchor and scope. If close runs again without a new declaration, it reads the parked close reason. Routine progress notes and superseded spawn briefs do not add citations.

A task with `execution_note=no-code`, portable external proof and no task-attributed file changes can declare `Rule-driven sites: []` for its stakeholder rule citations.

The gate cannot infer why arbitrary code was written. Review checks the diff for omitted causal sites and whether the code correctly implements its rule.

## Find legacy source markers

```bash
cas rules refs <rule-id>
cas rules refs <rule-id> --json
```

The read-only command needs a Git checkout, not a Cassy login or initialized database. It works from a subdirectory and scans tracked working-tree text, including unstaged edits. It excludes untracked files, binary files, symlinks and submodules. Paths are repository-relative; line numbers start at one. JSON is one sorted array of `{rule_id, path, line, scope}` objects, with complete values. Human rows fit 80 columns; `--full` or `--json` preserves long values. A malformed marker for the requested id fails with its path and line. Other rule ids do not affect the query.

Scanning recognizes legacy `cas-rule:` comments, not task declarations. These markers are not required or checked at close.

## Cleanup when a rule changes

These rule changes list the rule's cited sites for review:

- `rule action=delete` retires the rule.
- `rule action=update` adds a `superseded` or `superseded-by:<rule-id>` tag.
- `rule action=update stakeholder=""` clears its attribution.
- `rule action=update stakeholder_scope=...` changes its scope; only markers recording a different scope are listed.
- Daemon maintenance finds that a stakeholder rule's `review_after` has passed. Unattributed rules are skipped because their review date is only a default hint.

Cassy scans the project's tracked working tree with the same scanner as `cas rules refs`. It files one chore for the checkout, titled `Review <n> <rule-id> citation(s) in <repo>`, listing each `path:line` and recorded scope. Its `external_ref` is `rule-cleanup:<rule-id>:<change>`, where `<change>` is the rule history version or the expired review date. A retry or a repeated sweep therefore returns the same chore. Nothing is filed when no site needs review or the project is not a Git checkout. The rule tool's reply names the chore, or the listing error; the stored rule change stands either way.

Cassy never edits or deletes a cited site. The chore's owner removes each marker together with the code written for it, or re-scopes it. Only the project checkout holding the rule store is scanned. For a global rule cited in other repositories, run `cas rules refs <rule-id>` in each one.
