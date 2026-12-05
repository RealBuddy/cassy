#!/usr/bin/env node
// Headless captures for the visual-language spike. Never opens a window.
//   today:    node 2026-12-05-visual-language.capture.mjs today http://127.0.0.1:47269 [fixture ...]
//             (serve the fixtures first: cd hub-web && npx vite fixtures --base / --port 47269 --host 127.0.0.1)
//   concepts: node 2026-12-05-visual-language.capture.mjs concepts
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const { chromium } = createRequire(join(here, "../../../hub-web/package.json"))("@playwright/test");
const VIEWPORTS = { desktop: { width: 1280, height: 800 }, phone: { width: 390, height: 844 } };
const SCHEMES = ["light", "dark"];
const [mode, origin, ...only] = process.argv.slice(2);
const out = join(here, "2026-12-05-visual-language", mode === "today" ? "today" : "concepts");
mkdirSync(out, { recursive: true });

// Each today capture: fixture, the viewports worth keeping, and an optional step before the shot.
const TODAY = [
  { fixture: "conversations-list", views: ["desktop", "phone"] },
  { fixture: "conversation-thread", views: ["desktop", "phone"] },
  { fixture: "conversation-ask", views: ["desktop", "phone"] },
  { fixture: "conversation-blocker", views: ["desktop"] },
  { fixture: "conversation-worker-timeline", views: ["desktop"] },
  { fixture: "launch-form", views: ["desktop", "phone"] },
  { fixture: "launch-error", views: ["desktop"] },
  { fixture: "pairing-step-1", views: ["desktop", "phone"] },
  { fixture: "fleet-ops-confirm", views: ["desktop"] },
  { fixture: "accounts", views: ["desktop"] },
];
// Concept captures: one element per shot, from the static concepts page.
const CONCEPTS = ["hero", "today", "a", "b", "c", "compare"];

const browser = await chromium.launch({ headless: true });
try {
  for (const scheme of SCHEMES) for (const [view, viewport] of Object.entries(VIEWPORTS)) {
    const context = await browser.newContext({ viewport, colorScheme: scheme, deviceScaleFactor: 1, reducedMotion: "reduce", hasTouch: view === "phone", isMobile: view === "phone" });
    const page = await context.newPage();
    if (mode === "today") {
      for (const shot of TODAY) {
        if (!shot.views.includes(view) || (only.length && !only.includes(shot.fixture))) continue;
        await page.goto(`${origin}/?fixture=${shot.fixture}`, { waitUntil: "networkidle" });
        await page.evaluate(() => document.fonts.ready);
        await page.waitForTimeout(250);
        await page.screenshot({ path: join(out, `today-${shot.fixture}-${view}-${scheme}.png`) });
      }
    } else {
      await page.goto(pathToFileURL(join(here, "2026-12-05-visual-language-concepts.html")).href, { waitUntil: "load" });
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: join(out, `fold-${view}-${scheme}.png`) });
      for (const id of CONCEPTS) {
        const target = page.locator(`#${id}`);
        if (await target.count()) await target.screenshot({ path: join(out, `${id}-${view}-${scheme}.png`) });
      }
    }
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(`captured ${mode} into ${out}`);
