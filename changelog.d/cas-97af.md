### Fixed — Factory

- **Capped Playwright runs find external installations** — When a checkout has no local Playwright executable, `worker-check` uses the Playwright executable on `PATH`. This lets specs use external modules exposed through `NODE_PATH`.
