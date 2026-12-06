# Detector scope and evidence

The scanner does not expand macros, resolve aliases/imports, parse JS template interpolation or prove production reachability. Its signal is deliberately a **candidate**. Hand review owns semantic distinctions and records false negatives as well as false positives. Superseded tests need the actual retiring commit; an automated skip flag cannot supply it.

## Browser smells and silent green

Treat every match below as a review candidate; sample 10 and retain the precision floor from the skill. A matcher name alone is not a defect.

| Candidate detector | Confirmed defect | Replacement / evidence |
| --- | --- | --- |
| CSS/Quasar class locators | Styling structure is the primary identity | Inspect role/label/test id; retain intentional machine selector contracts |
| Banned strictness fix: .first() | It suppresses strictness rather than testing specified order | Narrow a semantic container and prove the promised outcome |
| Banned readiness substitute: networkidle | It substitutes connection silence for user readiness | Web-first state assertion or the required response plus UI outcome |
| Banned completion substitute: waitForTimeout | A sleep substitutes for completion | Apply [Test hygiene](../../cas-writing-tests/SKILL.md#test-hygiene) item 4. |
| .catch(() => undefined) | It swallows a required action/assertion failure | Propagate the error; preserve intentional context-close cleanup separately |

The five confirmed patterns above are banned authoring fixes. Also inspect isVisible() branching, soft returns, copy/word-list assertions and retries used to mask failures. toHaveText on fixture data and accessible-name locator inputs remain valid.

Faith review pairs each title with its final assertion and independent expected value. Record title, assertion location, meaningful red control and the exact missing promise. Read-only audits report gaps; they never weaken assertions or auto-run the healer. A separately authorized scratch diagnosis may accept reviewed locator/wait fixes only, never assertion changes.
