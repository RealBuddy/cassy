# QA evidence by surface

## API surfaces

`qa.api_paths` selects non-rendered API/server code; keep rendered components
out of these globs. The required artifacts are `LEDGER.md` (the transcript itself)
and `contracts.diff`; record `request:`, `status:` and `body:` for each cell.
Redact entire auth/cookie values; record sandbox reset and verified zero smoke
rows inline. API-only evidence needs no screenshots, trace or `bundle.json`;
mixed rendered changes still require the web bundle below.

## Playwright evidence bundle

Rendered web/hub cells use the latest stable locked Playwright and matching browser binaries under the project's supported Node runtime. [cas-playwright-tests](../../cas-playwright-tests/SKILL.md) owns authoring and configuration; this reference owns evidence packaging.

## Before/after pairs

Consumers render only `pairs[]` entries, Before first, from the JPG copies, one
pair per change. The [release-notes rubric](../../cas-release-notes/references/RUBRIC-template.md)
and the [report contract](../../cas-html-reports/references/technical-contract.md)
add the per-surface limits.

## Config

Use the journey/evidence project in [the canonical authoring configuration](../../cas-playwright-tests/references/configuration.md). Keep its full reports and successful trace/video/ARIA capture; set outputDir to this bundle's test-results directory. This reference adds evidence packaging, not another runner configuration.

For an authenticated run, sign in through a setup project with `trace: 'off'` that
saves `storageState`, and give the evidence project `dependencies: ['setup']`, that
`storageState`, and the canonical journey trace settings. Evaluate arguments and network headers
can still carry credentials, so scrub the runner's zip before listing it. The scrub
replaces cookie, authorization and token values with `[REDACTED]` and leaves
`test.trace` intact:

`QA_TRACE_SECRETS` holds extra literal values to remove, one per line; never pass
them as arguments. A failed scrub writes nothing. Delete the raw `test-results`
trace and the storage state after scrubbing: neither may be listed in the bundle.
Use `redactQaText(error, secrets)` at logging boundaries. A library-only diagnostic
harness may still use `saveQaTrace(context, path, { secrets })` and
`closeQaContext(context)`, but its trace is not close evidence.

## Worked example

Task `cas-1234` says: “User filters tasks and sees no matches.” The spec walks
ledger cells M01 and M02. Set `visualChange` to the same value as the bundle's
`visual_change`: only visual changes record chapters and media-mode captures.
Use current stable recording options. Start evidence at 10 fps when frame-rate control is needed; measure before raising it. Firefox/WebKit capture at most 25 fps. Action captions use showActions({ style: { title: 'font-size: 16px' } }); follow the project's type tokens.
The worked example below is self-contained for other projects. Its chapter
helper uses constructed stylesheets under `style-src 'self'`; adapt the caption
styles to the target project's DESIGN.md.

<!-- cas-src:begin -->
Cassy source only: import the helper instead, adjusting the spec's relative path:

```ts
// Commander-only; not a dependency of the generic example below.
import { showRecordingChapter } from '../hub-web/e2e/journeys/receipt-directory.mjs';
```
<!-- cas-src:end -->

```ts
// tests/qa-evidence.spec.ts
import { test, expect, type Page } from '@playwright/test';
import { randomUUID } from 'node:crypto';
import { writeFile } from 'node:fs/promises';

async function showRecordingChapter(page: Page, title: string, { duration = 1000 } = {}) {
  const id = `qa-chapter-${randomUUID()}`;
  await page.evaluate(({ id, title }) => {
    const host = document.createElement('div');
    host.id = id;
    host.setAttribute('aria-hidden', 'true');
    const root = host.attachShadow({ mode: 'open' });
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(`
      :host { position: fixed; inset: 0; display: grid; place-items: center;
        z-index: 2147483647; pointer-events: none; }
      span { max-width: calc(100vw - 2em); padding: 1em; overflow-wrap: anywhere;
        background: Canvas; color: CanvasText; font: inherit; }
    `);
    root.adoptedStyleSheets = [sheet];
    const caption = document.createElement('span');
    caption.textContent = title;
    root.append(caption);
    document.body.append(host);
  }, { id, title });
  try {
    // Node time also works when the page clock is paused.
    await new Promise(resolve => setTimeout(resolve, duration));
  } finally {
    if (!page.isClosed()) await page.evaluate(id => document.getElementById(id)?.remove(), id);
  }
}

const QA = process.env.QA_ARTIFACTS!;
const visualChange = true; // match bundle.json visual_change for this delivery

test('cas-1234 demo: filter to no matches', async ({ page }) => {
  if (visualChange) {
    await page.screencast.start({ path: `${QA}/receipt.webm`, size: page.viewportSize()! });
    await page.screencast.showActions({ position: 'top-right' });
  }
  await page.goto('/');

  if (visualChange) {
    await showRecordingChapter(page, 'M01 submit a task filter — expect matching rows update', {
      duration: 1000,
    });
  }
  await page.getByRole('searchbox', { name: 'Filter' }).fill('fix');
  await page.getByRole('button', { name: 'Apply' }).click();
  await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(1); // fixture has one matching task
  await page.screenshot({ path: `${QA}/M01.png` });

  if (visualChange) {
    await showRecordingChapter(page, 'M02 query with no matches — expect the empty result state', {
      duration: 1000,
    });
  }
  await page.getByRole('searchbox', { name: 'Filter' }).fill('zzz');
  await page.getByRole('button', { name: 'Apply' }).click();
  await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(0);
  await expect(page.getByRole('main')).toMatchAriaSnapshot(`
    - heading [level=1]
    - status
    - list
  `);
  await page.screenshot({ path: `${QA}/M02.png` });

  await writeFile(`${QA}/final.aria.yml`, await page.ariaSnapshot());
  await writeFile(`${QA}/final.aria.json`,
    JSON.stringify(await page.getByRole('main').ariaSnapshotJSON(), null, 2));

  if (visualChange) {
    // Visual change only. emulateMedia keeps omitted features: reset, then prove.
    for (const [name, query, media] of [
      ['forced-colors', '(forced-colors: active)', { forcedColors: 'active' }],
      ['reduced-motion', '(prefers-reduced-motion: reduce)', { reducedMotion: 'reduce' }],
      ['contrast-more', '(prefers-contrast: more)', { contrast: 'more' }],
    ] as const) {
      await page.emulateMedia({ forcedColors: null, reducedMotion: null, contrast: null, ...media });
      expect(await page.evaluate((q) => matchMedia(q).matches, query)).toBe(true);
      await expect(page.getByRole('main').getByRole('listitem')).toHaveCount(0);
      await page.screenshot({ path: `${QA}/a11y-${name}.png` });
    }
    await page.screencast.stop();
  }
});
```

## Supervisor review

1. Drill into a doubtful step:
   - `npx playwright trace action <N>` shows its log and source line.
   - `npx playwright trace snapshot <N> --phase after` prints the aria tree at that moment.
   - Run `npx playwright trace close` when done.
2. For `visual_change: true`, watch `receipt.webm`: every chapter names a
   ledger cell and the action captions show the interaction. For either kind
   of change, skim the four polish renders and `visual-qa/visual-qa.md`.

`cas-playwright-debug` owns diagnosis when a step fails.

Keep `trace.screenshots: false`: `true` shrinks the screencast to 800×450 inside
its frame. The per-action PNGs from `snapshots.screen` sit in the zip under
`screenshots/call@<n>-after.png`; `trace screenshot <N>` reads only the
filmstrip and reports “No screenshot found”.
