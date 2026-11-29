### Changed — Pre-merge review

- **Theoretical findings no longer block a merge** — Was: a verifier's blocking finding held the delivery even when nothing reproduced it, so a delivery could be returned for a new worker round over a hypothetical problem. Now: a blocking finding holds the merge only when it carries a reproduction and `reach` main or secondary. A rejected verdict whose blocking findings are all theoretical is recorded as approved, and Cassy files one follow-up task per theoretical finding, linked to the delivery as discovered-from work. The verifier instructions state the rule.
