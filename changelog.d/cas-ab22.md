### Fixed — Quality gates

- **Production batch QA scopes rendered work by `qa.user_facing_paths`** — Was: a production candidate counted every non-test, non-API path (backend `cas-cli/src/**`, `scripts/**`, rebuilt `hub-web/dist/**`) as rendered, so a backend-only release demanded an exact-candidate browser receipt. Now: only paths matching `qa.user_facing_paths` count, and a `!glob` entry excludes a generated bundle directory (`hub-web/**`, `!hub-web/dist/**`; the last matching entry wins). A project's UI under `src/**` still needs the walked candidate.
