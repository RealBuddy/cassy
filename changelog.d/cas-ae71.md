### Fixed — CI

- **Test-shape accepts caller payloads a JavaScript test asserts back** — Was: `expect(detail(0).textContent).toContain("cached source")` was refused as wording even when the test had just passed that exact string to a controller it built. Now: the literal passes when an earlier statement in the same `it`/`test` callback hands it, as an object property, to `controller.method(..)` on that callback's one `new` local. Queries, imports, aliases, factories, wrapped or nested calls, sibling tests and unsupplied wording are still refused. (GH #1679)
