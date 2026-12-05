#!/usr/bin/env node
// Counts Commander's visual tokens and where they are used, for
// 2026-12-05-visual-language-inventory.md. Reads hub-web/src only; writes nothing
// but stdout. Run: node docs/design/commander/2026-12-05-visual-language-inventory.mjs [--json]
// The markdown output is the generated part of the inventory, below its "Generated" heading.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const src = join(here, "../../../hub-web/src");
const strip = (css) => css.replace(/\/\*[\s\S]*?\*\//g, (m) => m.replace(/[^\n]/g, " ")).replace(/url\("data:[^"]*"\)/g, 'url("")');
const cssFiles = readdirSync(src).filter((f) => f.endsWith(".css")).sort();
const css = Object.fromEntries(cssFiles.map((f) => [f, strip(readFileSync(join(src, f), "utf8"))]));
// The same text with every token definition blanked (some run over several lines), so a scan of
// rules never counts a value inside a definition.
const rules = Object.fromEntries(cssFiles.map((f) => [f, css[f].replace(/(?<![\w-])--[\w-]+\s*:[^;{}]*;/g, (m) => m.replace(/[^\n]/g, " "))]));
const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? walk(join(dir, e.name)) : [join(dir, e.name)]);
const ts = walk(src).filter((f) => f.endsWith(".ts") && !f.endsWith(".test.ts"));
const tsText = ts.map((f) => readFileSync(f, "utf8")).join("\n");

// The first block a selector opens, as "name: value" pairs.
const block = (text, selector) => {
  const at = text.indexOf(selector);
  if (at < 0) throw new Error(`no ${selector}`);
  const open = text.indexOf("{", at);
  let depth = 1, i = open + 1;
  for (; depth && i < text.length; i += 1) depth += text[i] === "{" ? 1 : text[i] === "}" ? -1 : 0;
  return Object.fromEntries([...text.slice(open + 1, i - 1).matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)].map((m) => [m[1], m[2].trim().replace(/\s+/g, " ")]));
};
const house = { light: block(css["tokens.css"], ":root {"), dark: block(css["tokens.css"], 'html[data-scheme="dark"] {') };
const glassShared = block(css["glass.css"], ":root, html[data-scheme] {");
const glass = { light: { ...glassShared, ...block(css["glass.css"], ':root, html[data-scheme="light"] {') }, dark: { ...glassShared, ...block(css["glass.css"], 'html[data-scheme="dark"] {') } };
const names = [...new Set([...Object.keys(house.light), ...Object.keys(glass.light), ...Object.keys(glass.dark)])];
const value = (scheme, name) => glass[scheme][name] ?? house[scheme][name];

const count = (text, name) => (text.match(new RegExp(`var\\(${name}[,)\\s]`, "g")) ?? []).length;
const uses = (name) => {
  const per = Object.fromEntries(cssFiles.map((f) => [f, count(css[f], name)]).filter(([, n]) => n));
  const inTs = count(tsText, name);
  if (inTs) per["*.ts"] = inTs;
  return per;
};
const total = (per) => Object.values(per).reduce((a, b) => a + b, 0);
const sites = (name) => cssFiles.flatMap((f) => [...css[f].matchAll(new RegExp(`var\\(${name}[,)\\s]`, "g"))].map((m) => `${f}:${css[f].slice(0, m.index).split("\n").length}`));
const kind = (name, light) => /^--(radius|glass-radius)/.test(name) ? "radius"
  : /^--(lift|shadow|look-shadow|look-send-glow|look-you-glow)/.test(name) ? "shadow"
  : /^--(look-(send|you|ask|aurora))/.test(name) ? "gradient"
  : /^--look-blur/.test(name) ? "blur"
  : /^--(bg-|panel$|sheet-bg|canvas|fold|sup-bg|look-glass|look-scrim|look-row-open|overlay-backdrop)/.test(name) ? "surface"
  : /^(#|rgba?\(|transparent|color-mix)/.test(light) || /^--pin-chip-hover$/.test(name) ? "colour"
  : "other";
const tokens = names.map((name) => ({ name, kind: kind(name, value("light", name)), light: value("light", name), dark: value("dark", name), glass: name in glass.light, house: name in house.light, uses: uses(name) }))
  .map((t) => ({ ...t, total: total(t.uses) }))
  .map((t) => ({ ...t, sites: t.total <= 3 ? sites(t.name) : [] }));

// Declarations in component rules (not token definitions), with their line.
const decls = (property) => cssFiles.flatMap((f) => rules[f].split("\n").flatMap((line, i) => [...line.matchAll(new RegExp(`(?<![\\w-])${property}\\s*:\\s*([^;}]+)`, "g"))].map((m) => ({ file: f, line: i + 1, value: m[1].trim() }))));
const tally = (rows, key = (r) => r.value) => Object.entries(rows.reduce((acc, r) => { (acc[key(r)] ??= []).push(`${r.file}:${r.line}`); return acc; }, {})).sort((a, b) => b[1].length - a[1].length);
const radii = decls("border(?:-(?:top|bottom|start|end)-(?:left|right|start|end))?-radius");
const radiusLiteral = radii.filter((r) => /\d(px|rem|em|%)/.test(r.value.replace(/var\([^)]*\)/g, "")));
const shadows = decls("box-shadow");
const shadowLiteral = shadows.filter((r) => !/^(none|var\(--[\w-]+\)(\s*,\s*var\(--[\w-]+\))*)$/.test(r.value) && !/^(inherit|unset)$/.test(r.value));
const literalColour = cssFiles.flatMap((f) => rules[f].split("\n").flatMap((line, i) => [...line.matchAll(/#[0-9a-fA-F]{3,8}\b|rgba?\([^)]*\)/g)].map((m) => ({ file: f, line: i + 1, value: m[0] }))));
// A left-edge rule is an accent bar unless it resets one, draws a 1px divider or is the forced-colours fallback.
const selectorAt = (text, at) => { const open = text.lastIndexOf("{", at); return text.slice(Math.max(text.lastIndexOf("}", open), text.lastIndexOf("{", open - 1), text.lastIndexOf(";", open)) + 1, open).trim().replace(/\s+/g, " "); };
const edgeKind = (value) => /transparent/.test(value) ? "reset" : /CanvasText/.test(value) ? "forced colours" : /var\(--line-width\) solid var\(--line-/.test(value) ? "divider" : "accent bar";
const leftEdge = cssFiles.flatMap((f) => [...rules[f].matchAll(/border-(?:left|inline-start)(?:-color|-width)?\s*:\s*([^;}]+)|box-shadow\s*:[^;}]*inset\s+(?:\d+px|var\([^)]*\))\s+0\s+0\s+(?:0\s+)?(?:var|#|rgb)[^;}]*/g)]
  .filter((m) => !/^(0|none)\b/.test((m[1] ?? "x").trim()))
  .map((m) => ({ file: f, line: rules[f].slice(0, m.index).split("\n").length, selector: selectorAt(rules[f], m.index), value: m[0].trim().replace(/\s+/g, " ").slice(0, 90), kind: edgeKind(m[0]) })));
const occurrences = (pattern, from = css) => Object.fromEntries(cssFiles.map((f) => [f, (from[f].match(pattern) ?? []).length]).filter(([, n]) => n));

const sameValue = (scheme) => Object.entries(tokens.filter((t) => t.kind === "colour" || t.kind === "surface").reduce((acc, t) => { (acc[t[scheme].toUpperCase()] ??= []).push(t.name); return acc; }, {})).filter(([, list]) => list.length > 1);
const out = {
  files: Object.fromEntries(cssFiles.map((f) => [f, css[f].split("\n").length])),
  tokens,
  counts: {
    tokens: tokens.length,
    byKind: Object.fromEntries(["colour", "surface", "radius", "shadow", "gradient", "blur", "other"].map((k) => [k, tokens.filter((t) => t.kind === k).length])),
    unused: tokens.filter((t) => t.total === 0).map((t) => t.name),
    usedOnce: tokens.filter((t) => t.total === 1).map((t) => t.name),
    glassOverrides: tokens.filter((t) => t.glass && t.house).length,
    glassOnly: tokens.filter((t) => t.glass && !t.house).length,
  },
  duplicates: { light: sameValue("light"), dark: sameValue("dark") },
  radii: { declarations: radii.length, literal: radiusLiteral.length, literalValues: tally(radiusLiteral) },
  shadows: { declarations: shadows.length, literal: shadowLiteral.length, literalValues: tally(shadowLiteral) },
  literalColour: { total: literalColour.length, byFile: tally(literalColour, (r) => r.file).map(([f, l]) => [f, l.length]), values: tally(literalColour) },
  leftEdge: { total: leftEdge.length, byFile: tally(leftEdge, (r) => r.file).map(([f, l]) => [f, l.length]), byKind: tally(leftEdge, (r) => r.kind).map(([k, l]) => [k, l.length]), rows: leftEdge },
  tells: {
    backdropFilter: occurrences(/(?<!-webkit-)backdrop-filter\s*:\s*(?!none)/g),
    gradients: occurrences(/(?:linear|radial|conic)-gradient\(/g),
    gradientsInRules: occurrences(/(?:linear|radial|conic)-gradient\(/g, rules),
    pill: occurrences(/var\(--radius-pill\)|border-radius\s*:\s*(?:999px|50%)/g),
    serif: occurrences(/var\(--font-display\)/g),
  },
};

if (process.argv.includes("--json")) { console.log(JSON.stringify(out, null, 1)); process.exit(0); }
const where = (per) => Object.entries(per).map(([f, n]) => `${f.replace(".css", "")} ${n}`).join(", ") || "none";
const cell = (v) => String(v).replace(/\|/g, "\\|");
const table = (k) => [`| Token | Light | Dark | Set by | Uses | Where |`, `| --- | --- | --- | --- | --- | --- |`, ...tokens.filter((t) => t.kind === k).sort((a, b) => b.total - a.total).map((t) => `| \`${t.name}\` | ${cell(t.light.length > 46 ? `${t.light.slice(0, 43)}…` : t.light)} | ${t.dark === t.light ? "same" : cell(t.dark.length > 46 ? `${t.dark.slice(0, 43)}…` : t.dark)} | ${t.glass && t.house ? "Glass over house" : t.glass ? "Glass" : "house"} | ${t.total} | ${t.sites.length === t.total && t.total ? t.sites.join(", ") : where(t.uses)} |`)].join("\n");
const TELL_NAMES = { backdropFilter: "`backdrop-filter` declarations", gradients: "Gradient calls, token definitions included", gradientsInRules: "Gradient calls written in rules", pill: "Pill and circle sites (`--radius-pill`, `999px`, `50%`)", serif: "Uses of the serif `--font-display`" };
const lines = (list, n = 6) => list.length > n ? `${list.slice(0, n).join(", ")} and ${list.length - n} more` : list.join(", ");
console.log(`<!-- Generated by 2026-12-05-visual-language-inventory.mjs. Edit the script, not this block. -->\n`);
console.log(`### Counts\n\n${Object.entries(out.counts.byKind).map(([k, n]) => `${k} ${n}`).join(", ")} · ${out.counts.tokens} tokens · ${out.counts.glassOverrides} house tokens re-coloured by Glass · ${out.counts.glassOnly} Glass-only · unused: ${out.counts.unused.length} · used once: ${out.counts.usedOnce.length}\n\nUses are \`var(--name)\` references in \`hub-web/src\` style sheets and non-test TypeScript, counted per file. A token used three times or fewer lists each site as file:line.\n`);
for (const k of ["colour", "surface", "radius", "shadow", "gradient", "blur"]) console.log(`### ${k[0].toUpperCase()}${k.slice(1)} tokens\n\n${table(k)}\n`);
console.log(`### Unused\n\n${out.counts.unused.map((n) => `\`${n}\``).join(", ")}\n\n### Used once\n\n${out.counts.usedOnce.map((n) => `\`${n}\``).join(", ")}\n`);
for (const scheme of ["light", "dark"]) console.log(`### Same value, several names (${scheme})\n\n| Value | Names |\n| --- | --- |\n${out.duplicates[scheme].map(([v, list]) => `| ${cell(v)} | ${list.map((n) => `\`${n}\``).join(", ")} |`).join("\n")}\n`);
console.log(`### Literal radii (${out.radii.literal} of ${out.radii.declarations} declarations)\n\n| Value | Count | Where |\n| --- | --- | --- |\n${out.radii.literalValues.map(([v, l]) => `| \`${cell(v)}\` | ${l.length} | ${lines(l)} |`).join("\n")}\n`);
console.log(`### Literal shadows (${out.shadows.literal} of ${out.shadows.declarations} declarations)\n\n| Value | Count | Where |\n| --- | --- | --- |\n${out.shadows.literalValues.map(([v, l]) => `| \`${cell(v.length > 70 ? `${v.slice(0, 67)}…` : v)}\` | ${l.length} | ${lines(l, 4)} |`).join("\n")}\n`);
console.log(`### Literal colours in rules (${out.literalColour.total})\n\n${out.literalColour.byFile.map(([f, n]) => `${f} ${n}`).join(", ")}\n\n| Value | Count | Where |\n| --- | --- | --- |\n${out.literalColour.values.map(([v, l]) => `| \`${cell(v)}\` | ${l.length} | ${lines(l, 4)} |`).join("\n")}\n`);
console.log(`### Left-edge rules (${out.leftEdge.total})\n\n${out.leftEdge.byKind.map(([k, n]) => `${k} ${n}`).join(", ")} · ${out.leftEdge.byFile.map(([f, n]) => `${f} ${n}`).join(", ")}\n\n| Where | Selector | Rule | Kind |\n| --- | --- | --- | --- |\n${out.leftEdge.rows.map((r) => `| ${r.file}:${r.line} | \`${cell(r.selector.length > 60 ? `${r.selector.slice(0, 57)}…` : r.selector)}\` | \`${cell(r.value)}\` | ${r.kind} |`).join("\n")}\n`);
console.log(`### Template tells\n\n| Tell | Count | Where |\n| --- | --- | --- |\n${Object.entries(out.tells).map(([k, per]) => `| ${TELL_NAMES[k]} | ${total(per)} | ${where(per)} |`).join("\n")}\n`);
