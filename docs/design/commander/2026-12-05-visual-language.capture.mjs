#!/usr/bin/env node
// Headless captures for the visual-language spike. Never opens a window.
//   today:    node 2026-12-05-visual-language.capture.mjs today http://127.0.0.1:47269 [fixture ...]
//             (serve the fixtures first: cd hub-web && npx vite fixtures --base / --port 47269 --host 127.0.0.1)
//   concepts: node 2026-12-05-visual-language.capture.mjs concepts
//   census:   node 2026-12-05-visual-language.capture.mjs census http://127.0.0.1:47269
//             (no captures: prints what each of today's views draws, as a markdown table)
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

// What one view draws: every visible element that paints a fill, an outline or a shadow.
const drawn = () => {
  const seen = { painted: 0, radii: new Set(), blurred: 0, gradients: 0, shadows: new Set(), pills: 0, leftBars: 0, families: new Set() };
  for (const el of document.querySelectorAll("body *")) {
    const box = el.getBoundingClientRect();
    if (box.width < 4 || box.height < 4 || box.bottom < 0 || box.top > innerHeight || !el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const cs = getComputedStyle(el);
    if ([...el.childNodes].some((node) => node.nodeType === 3 && node.textContent.trim())) seen.families.add(cs.fontFamily.split(",")[0].replace(/["']/g, "").trim());
    const filled = cs.backgroundColor !== "rgba(0, 0, 0, 0)" || cs.backgroundImage !== "none";
    const edged = ["Top", "Right", "Bottom", "Left"].some((side) => parseFloat(cs[`border${side}Width`]) > 0 && cs[`border${side}Style`] !== "none" && !/, 0\)$|^transparent$/.test(cs[`border${side}Color`]));
    if (cs.backdropFilter && cs.backdropFilter !== "none") seen.blurred += 1;
    if (/gradient\(/.test(cs.backgroundImage)) seen.gradients += 1;
    if (!filled && !edged && cs.boxShadow === "none") continue;
    seen.painted += 1;
    const radius = parseFloat(cs.borderTopLeftRadius) || 0;
    if (radius >= Math.min(box.width, box.height) / 2) seen.pills += 1; else if (radius) seen.radii.add(radius);
    if (cs.boxShadow !== "none") seen.shadows.add(cs.boxShadow);
    const left = parseFloat(cs.borderLeftWidth);
    if (left >= 2 && left > parseFloat(cs.borderTopWidth) && left > parseFloat(cs.borderRightWidth)) seen.leftBars += 1;
  }
  return { ...seen, radii: [...seen.radii].sort((a, b) => a - b), shadows: seen.shadows.size, families: [...seen.families].sort() };
};

const browser = await chromium.launch({ headless: true });
if (mode === "census") {
  const context = await browser.newContext({ viewport: VIEWPORTS.desktop, colorScheme: "light", deviceScaleFactor: 1, reducedMotion: "reduce" });
  const page = await context.newPage();
  console.log("| View | Painted boxes | Radii, px | Pills and circles | Blurred | Gradients | Shadows | Wider left border | Type families |\n| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | --- |");
  for (const { fixture } of TODAY) {
    await page.goto(`${origin}/?fixture=${fixture}`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    const seen = await page.evaluate(drawn);
    console.log(`| ${fixture} | ${seen.painted} | ${seen.radii.join(", ")} | ${seen.pills} | ${seen.blurred} | ${seen.gradients} | ${seen.shadows} | ${seen.leftBars} | ${seen.families.join(", ")} |`);
  }
  await browser.close();
  process.exit(0);
}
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
