### Fixed — Worker test stability

- **Use the test file’s runner for stability reruns** — G-61 now reads actual imports instead of fixture text. A `node:test` file that launches Playwright gets `node --test`; a Playwright spec still gets Playwright.
