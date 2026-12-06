import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { checkTree, lintSource } from './lint-markup.mjs';

// One bad and one good twin per rule: the bad one is the defect the audit found, the good one its fix.
const RULES = [
  ['label-in-name', 'const a = `<button aria-label="Send this message again">Send again</button>`;', 'const a = `<button aria-label="Send again: this message">Send again</button>`;'],
  ['label-in-name', 'const b = document.createElement("button"); b.textContent = "Try again"; b.setAttribute("aria-label", "Try image again");', 'const b = document.createElement("button"); b.textContent = "Try again"; b.setAttribute("aria-label", "Try again: image");'],
  ['label-in-name', 'const a = `<button aria-label="‹ Conversations"><span>‹</span> Conversations</button>`;', 'const a = `<button><span aria-hidden="true">‹</span> Conversations</button>`;'],
  ['label-in-name', 'const close = document.createElement("button"); close.textContent = "Show less"; close.setAttribute("aria-label", `Show ${run.count} messages not confirmed as one notice`); close.setAttribute("aria-expanded", "true");', 'const close = document.createElement("button"); close.textContent = "Show less"; close.setAttribute("aria-expanded", "true");'],
  ['label-in-name', 'const a = `<button aria-label="Show ${count} messages">Show less</button>`;', 'const a = `<button aria-label="Show less: ${count} messages">Show less</button>`;'],
  ['label-in-name', 'const a = `<button aria-label="${name}">Show less</button>`;', 'const a = `<button aria-label="Show less ${name}">Show less</button>`;'],
  ['label-needs-role', 'const a = `<div aria-label="Hub status"></div>`;', 'const a = `<div role="group" aria-label="Hub status"></div>`;'],
  ['title-only', 'const a = `<button title="Switch between Commander and Explorer">Apps</button>`;', 'const a = `<button title="Switch between Commander and Explorer" aria-description="Switch between Commander and Explorer">Apps</button>`;'],
  ['region', 'const a = `<section aria-label="Gateway"><h4>Gateway</h4></section>`;', 'const a = `<section><h4>Gateway</h4></section>`;'],
  ['heading', 'const a = `<dialog><h3>Commands</h3></dialog>`;', 'const a = `<dialog><h2>Commands</h2></dialog>`;'],
  ['heading', 'const a = `<header><strong>Emoji</strong></header>`;', 'const a = `<header><h2>Emoji</h2></header>`;'],
  ['heading', 'const a = `<h1>Another page title</h1>`;', 'const a = `<h2>Another page title</h2>`;'],
  ['repeated-name', 'const rows = items.map(item => `<button data-task="${item.id}">Retry</button>`);', 'const rows = items.map(item => `<button data-task="${item.id}">Retry<span class="sr-only"> ${item.id}</span></button>`);'],
  ['state-in-name', 'const a = `<button aria-pressed="false">Muted on</button>`;', 'const a = `<button aria-pressed="false">Mute</button>`;'],
  ['state-in-name', 'function paint(mic, on) { mic.setAttribute("aria-pressed", String(on)); mic.setAttribute("aria-label", on ? "Stop" : "Start"); }', 'const NAME = "Voice input"; function paint(mic, on) { mic.setAttribute("aria-pressed", String(on)); mic.setAttribute("aria-label", NAME); }'],
  ['table-header', 'const a = `<table><tbody><tr><td>1</td></tr></tbody></table>`;', 'const a = `<table><thead class="sr-only">${head}</thead><tbody><tr><td>1</td></tr></tbody></table>`;'],
  ['alt-text', 'const i = document.createElement("img"); i.alt = file.name;', 'const i = document.createElement("img"); i.alt = "";'],
];

test('each rule fires on the audit defect and stays quiet on its fix', () => {
  for (const [rule, bad, good] of RULES) {
    assert.deepEqual(lintSource(bad).map(found => found.rule), [rule], `${rule} fires: ${bad}`);
    assert.deepEqual(lintSource(good), [], `${rule} accepts: ${good}`);
  }
});

test('an exception must match the violations it covers exactly', () => {
  const dir = mkdtempSync(join(tmpdir(), 'lint-markup-'));
  try {
    writeFileSync(join(dir, 'view.ts'), 'export const a = `<div aria-label="Hub status"></div>`;\n');
    const exception = (count) => [{ file: 'view.ts', rule: 'label-needs-role', count, reason: 'test' }];
    assert.equal(checkTree(dir, []).length, 1);
    assert.deepEqual(checkTree(dir, exception(1)), []);
    assert.equal(checkTree(dir, exception(2)).length, 1);
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
