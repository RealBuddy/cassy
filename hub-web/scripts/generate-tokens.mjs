#!/usr/bin/env node
// Mapping contract: docs/design/hub-web/token-map.md. No runtime dependencies.
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const { values } = parseArgs({ options: {
  // The house file: type, space, motion and chart strokes.
  source: { type: "string", default: here("../../docs/design/design-tokens.json") },
  // Commander's own file: Strata colourways, status colours, radii and the one shadow.
  strata: { type: "string", default: here("../design-tokens.json") },
  output: { type: "string", default: here("../src/tokens.css") },
  check: { type: "boolean", default: false },
} });

try {
  const lookup = (document) => (path) => {
    const value = path.split(".").reduce((node, key) => node?.[key], document);
    if (value === undefined || value === null) throw new Error(`Missing required token path: ${path}`);
    return value;
  };
  const house = lookup(JSON.parse(readFileSync(values.source, "utf8")));
  const strata = lookup(JSON.parse(readFileSync(values.strata, "utf8")));
  const token = (path) => house(`${path}.$value`);
  const type = (step, field) => house(`typography.scale.${step}.$value.${field}`);
  const family = (role) => token(`typography.family.${role}`).map((name) => name.includes(" ") ? `"${name}"` : name).join(", ");

  // Strata roles. A colourway is a neutral family and an accent family, each in
  // light and dark; the status roles are shared, so amber means needs you in
  // every colourway. The first colourway in the file is the default.
  const SCHEMES = ["light", "dark"];
  const NEUTRAL = ["canvas", "mark", "surface", "sunken", "line", "edge", "ink", "ink2", "off"];
  const ACCENT = ["action", "on-action", "link", "select", "you", "on-you"];
  const STATUS = ["needs", "on-needs", "needs-ink", "needs-mark", "ok", "danger", "idle"];
  const colourways = Object.keys(strata("colourway")).filter((key) => !key.startsWith("$"));
  const rolePath = (key, scheme, role) => (STATUS.includes(role) ? `status.${scheme}.${role}` : `colourway.${key}.${scheme}.${role}`);
  const hex = (path) => {
    const value = strata(`${path}.$value`);
    if (!/^#[0-9A-Fa-f]{6}$/.test(value)) throw new Error(`Not a six-digit hex colour: ${path}.$value`);
    return value;
  };

  // Per-machine accent set. Index N is the class `machine-accent-N` chosen by
  // hub-web/src/machine-accent.ts (FNV-1a → jump consistent hash over the first
  // three, then a stored assignment), so a new accent is APPENDED here and
  // MACHINE_ACCENT_COUNT bumped; never reorder or every paired machine changes
  // colour. A machine's accent colours its avatar only; surfaces stay neutral.
  const machineAccents = [
    { name: "indigo", light: "#2E3A9F", dark: "#A9B3FF" },
    { name: "green", light: "#226845", dark: "#5FC492" },
    { name: "violet", light: "#5B3E8C", dark: "#C0A3F0" },
    // Appended for fleets of four and five machines (cas-50a7): the first
    // three stay each machine's preferred accent; these are only handed out
    // once all three are in use, so no existing fleet changes colour.
    { name: "teal", light: "#1C6570", dark: "#5EC6CC" },
    { name: "rose", light: "#9A2F6B", dark: "#F29CC8" },
  ];
  // Warning and danger washes: the status colour at this share over whatever is beneath.
  const TINT = { light: { warn: 10, crit: 6 }, dark: { warn: 14, crit: 14 } };

  // WCAG AA, measured before anything is written: a colourway whose pairs fall
  // under 4.5:1 (text) or 3:1 (marks and edges) never reaches tokens.css.
  const luminance = (value) => [1, 3, 5].map((at) => parseInt(value.slice(at, at + 2), 16) / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
    .reduce((sum, c, index) => sum + c * [0.2126, 0.7152, 0.0722][index], 0);
  const ratio = (a, b) => { const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x); return (hi + 0.05) / (lo + 0.05); };
  const mix = (top, base, percent) => `#${[1, 3, 5].map((at) => Math.round((parseInt(top.slice(at, at + 2), 16) * percent + parseInt(base.slice(at, at + 2), 16) * (100 - percent)) / 100).toString(16).padStart(2, "0")).join("")}`;
  const TEXT = 4.5, MARK = 3;
  const FIELDS = ["canvas", "mark", "surface", "sunken"];
  const PAIRS = [
    ["ink", [...FIELDS, "select"], TEXT], ["ink2", [...FIELDS, "select"], TEXT], ["link", [...FIELDS, "select"], TEXT],
    ["needs-ink", [...FIELDS, "select"], TEXT], ["ok", [...FIELDS, "select"], TEXT], ["danger", [...FIELDS, "select"], TEXT],
    ["on-action", ["action"], TEXT], ["on-you", ["you"], TEXT], ["on-needs", ["needs"], TEXT],
    ["edge", ["canvas", "surface", "sunken"], MARK], ["action", ["canvas", "surface", "select"], MARK],
    ["needs-mark", ["canvas", "mark", "surface"], MARK], ["off", ["canvas", "mark", "surface"], MARK], ["idle", FIELDS, MARK],
  ];
  const failures = [];
  for (const key of colourways) for (const scheme of SCHEMES) {
    const at = (role) => rolePath(key, scheme, role);
    const measure = (fgName, fg, bgName, bg, floor) => {
      const measured = ratio(fg, bg);
      if (measured < floor) failures.push(`${fgName} on ${bgName}: ${measured.toFixed(2)}:1 is under ${floor}:1`);
    };
    for (const [fg, backgrounds, floor] of PAIRS) for (const bg of backgrounds) measure(at(fg), hex(at(fg)), at(bg), hex(at(bg)), floor);
    for (const accent of machineAccents) measure(at("on-action"), hex(at("on-action")), `machine accent ${accent.name} (${scheme})`, accent[scheme], TEXT);
    for (const [role, percent] of [["needs-ink", TINT[scheme].warn], ["danger", TINT[scheme].crit]]) {
      for (const field of FIELDS) measure(at(role), hex(at(role)), `its ${percent}% wash over ${at(field)}`, mix(hex(at(role)), hex(at(field)), percent), TEXT);
    }
  }
  if (failures.length) throw new Error(`Contrast under WCAG AA:\n${failures.join("\n")}`);

  const roleVars = (key) => Object.fromEntries(SCHEMES.flatMap((scheme) => [...NEUTRAL, ...ACCENT].map((role) => [`--${scheme}-${role}`, hex(rolePath(key, scheme, role))])));
  const statusVars = Object.fromEntries(SCHEMES.flatMap((scheme) => STATUS.map((role) => [`--${scheme}-${role}`, hex(rolePath("", scheme, role))])));

  const common = {
    "--color-transparent": "transparent",
    "--overlay-backdrop": strata("elevation.scrim.$value"),
    // Washes sit over whatever is beneath; more contrast and reduced transparency make them opaque (below).
    "--tint-base": "transparent",
    "--font-ui": family("body"),
    "--font-mono": family("mono"),
    "--font-display": family("display"),
    "--fs-xs": type("eyebrow", "fontSize"),
    "--fs-meta": "13px",
    "--fs-base": type("caption", "fontSize"),
    "--fs-terminal": "13px",
    "--fs-md": type("ledger", "fontSize"),
    "--fs-lg": type("lede", "fontSize"),
    "--fs-verdict": `clamp(24px, 3vw, ${type("title", "fontSize")})`,
    "--weight-regular": type("caption", "fontWeight"),
    "--weight-medium": type("hero-number", "fontWeight"),
    "--weight-semibold": type("heading", "fontWeight"),
    "--tracking-label": type("eyebrow", "letterSpacing"),
    "--line-ui": (parseFloat(type("caption", "lineHeight")) / parseFloat(type("caption", "fontSize"))).toFixed(2),
    "--line-terminal": "1.35",
    "--root-font-size": "16px",
    ...Object.fromEntries([1, 2, 3, 4, 6, 8, 12, 16].map((step) => [`--space-${step}`, token(`space.${step}`)])),
    // Four radii (DESIGN.md "Shapes"): round means press, so only a button is a pill.
    "--radius-container": strata("radius.container.$value"),
    "--radius-control": strata("radius.control.$value"),
    "--radius-tag": strata("radius.tag.$value"),
    "--radius-pill": strata("radius.button.$value"),
    "--line-width": token("chart.hairline"),
    "--state-rule-width": "2px",
    "--focus-ring-width": "2px",
    // The one shadow (DESIGN.md "Elevation & Depth"): overlays only.
    "--shadow-overlay": strata("elevation.overlay.$value"),
    "--rule-verdict": token("chart.mark-decisive"),
    "--rule-hero": "3px",
    "--machine-rail-width": "48px",
    // The list's 374px content plus the 8px it stands in from the window edge.
    "--conversation-rail-width": "382px",
    "--worker-collapsed-width": "240px",
    "--toolbar-height": "72px",
    "--button-height": "40px",
    "--button-compact-height": "28px",
    "--dialog-width": "520px",
    "--terminal-state-width": "360px",
    "--pair-detail-label-width": "140px",
    "--mobile-pane-min-width": "260px",
    "--mobile-attention-label-width": "200px",
    "--rail-item-min": "44px",
    // Cards, pills and avatars (DESIGN.md "Components").
    "--card-padding": "12px",
    "--card-gap": "8px",
    "--pill-status-height": "24px",
    "--pill-action-height": "32px",
    "--avatar-size": "42px",
    "--avatar-mark": "24px",
    "--avatar-lane-size": "32px",
    "--avatar-lane-mark": "18px",
    "--status-dot": "10px",
    "--browser-notice-height": "32px",
    // Layout viewport height; the visualViewport fallback overrides it inline while a phone keyboard is up (cas-edc9).
    "--keyboard-viewport-height": "100dvh",
    // The thread's room above its first line for the outage banner; main.ts sets it on the pane grid while the banner shows (cas-d043 G14).
    "--outage-banner-space": "0px",
    "--attention-payload-max-height": "180px",
    "--attention-motion-duration": token("motion.reveal"),
    "--motion-easing": `cubic-bezier(${token("motion.easing").join(", ")})`,
    "--connection-log-max-height": "60dvh",
  };
  // Product tokens name a Strata role of their scheme, so a colourway changes
  // 30 values and every surface follows. Every text pairing these produce is in
  // PAIRS above: text roles are measured on all four fields and on select.
  function colours(scheme) {
    const role = (name) => `var(--${scheme}-${name})`;
    return {
      "--bg-root": role("canvas"), "--bg-band": role("mark"), "--bg-panel": role("surface"), "--bg-raised": role("sunken"),
      "--bg-hover": role("mark"), "--bg-active": role("select"),
      "--line-subtle": role("line"), "--line-strong": role("edge"),
      "--text-hi": role("ink"), "--text-mid": role("ink2"),
      // Session status dots (operator ruling 2026-11-01): --state-ok is active,
      // --state-idle is its muted step for a live idle session, and --state-off
      // is the neutral for a disconnected one. Dots, never text: 3:1.
      "--state-ok": role("ok"), "--state-warn": role("needs-ink"), "--state-crit": role("danger"),
      "--state-idle": role("idle"), "--state-off": role("off"), "--color-series-neutral": role("off"),
      "--tint-warn": `color-mix(in srgb, ${role("needs-ink")} ${TINT[scheme].warn}%, var(--tint-base))`,
      "--tint-crit": `color-mix(in srgb, ${role("danger")} ${TINT[scheme].crit}%, var(--tint-base))`,
      "--color-verdict": role("link"), "--color-action": role("action"), "--color-focus": role("action"),
    };
  }
  // The conversation surface. These names are the shared contract its
  // components consume and never redefine.
  //   --canvas              the thread itself: open to the page's bands
  //   --sup-*               the supervisor's bubble; --you-bubble-* the operator's
  //   --you-bg/-fg          the one filled action (Send, primary buttons)
  //   --ask-*               an open question: a flat amber card, body and tray alike
  //   --tray-chip-*, --pin-chip-*  its answer chips, in the thread and pinned
  //   --crit-tint/-fg/-edge an in-thread blocker: a surface card with a danger edge
  //   --crit-bg/-fg         a filled danger control
  function thread(scheme) {
    const role = (name) => `var(--${scheme}-${name})`;
    return {
      "--bg-terminal": "var(--dark-sunken)",
      "--canvas": "transparent", "--panel": role("surface"), "--sheet-bg": role("surface"), "--fold": role("line"),
      "--ink": role("ink"), "--ink-mid": role("ink2"), "--ink-soft": role("ink2"),
      // Unscoped default: the colourway's accent, so a surface outside any
      // machine still resolves; avatars carry machine-accent-N.
      "--accent": role("action"), "--accent-fg": role("on-action"), "--accent-soft": role("select"),
      "--you-bg": role("action"), "--you-fg": role("on-action"),
      "--you-bubble-bg": role("you"), "--you-bubble-fg": role("on-you"),
      "--sup-bg": role("surface"), "--sup-fg": role("ink"),
      "--ask-bg": role("needs"), "--ask-fg": role("on-needs"), "--ask-deep": role("needs"),
      "--ask-tint": role("needs"), "--ask-tint-fg": role("on-needs"), "--ask-tint-deep": role("needs"), "--ask-edge": "transparent",
      "--tray-chip-bg": role("surface"), "--tray-chip-fg": role("ink"), "--tray-chip-line": "transparent",
      "--pin-chip-bg": role("surface"), "--pin-chip-fg": role("ink"), "--pin-chip-hover": "var(--bg-hover)", "--tray-focus": role("on-needs"),
      "--warn-text": role("needs-ink"),
      "--crit-bg": role("danger"), "--crit-fg": role(scheme === "light" ? "surface" : "sunken"),
      "--crit-tint": role("surface"), "--crit-tint-fg": role("ink"), "--crit-edge": role("danger"),
    };
  }
  const declarations = (props) => Object.entries(props).map(([name, value]) => `  ${name}: ${value};`).join("\n");
  const block = (selector, props, scheme = "light dark") => `${selector} {\n  color-scheme: ${scheme};\n${declarations(props)}\n}\n`;
  const plain = (selector, props) => `${selector} {\n${declarations(props)}\n}\n`;
  const indent = (text) => text.trimEnd().split("\n").map((line) => `  ${line}`).join("\n");
  const light = { ...common, ...colours("light"), ...thread("light") };
  const dark = { ...common, ...colours("dark"), ...thread("dark") };
  const accentBlocks = machineAccents.map((set, index) => `/* ${index}: ${set.name} */\n`
    + plain(`.machine-accent-${index}`, { "--accent": set.light })
    + "@media (prefers-color-scheme: dark) {\n" + indent(plain(`.machine-accent-${index}`, { "--accent": set.dark })) + "\n}\n"
    + plain(`html[data-scheme="light"] .machine-accent-${index}`, { "--accent": set.light })
    + plain(`html[data-scheme="dark"] .machine-accent-${index}`, { "--accent": set.dark })).join("\n");
  const output = "/* Generated by hub-web/scripts/generate-tokens.mjs. Do not edit.\n * Source: hub-web/design-tokens.json (Strata colour, radius, elevation) + docs/design/design-tokens.json (type, space, motion).\n */\n\n"
    + `/* Colourways: the default (${colourways[0]}) and each html[data-colourway] name both schemes' roles; status roles are shared. */\n`
    + plain("html", { ...statusVars, ...roleVars(colourways[0]) })
    + colourways.slice(1).map((key) => plain(`html[data-colourway="${key}"]`, roleVars(key))).join("") + "\n"
    + block(":root", light)
    + "\n@media (prefers-color-scheme: dark) {\n" + indent(block(":root", dark)) + "\n}\n\n"
    + block('html[data-scheme="light"]', light, "light") + "\n"
    + block('html[data-scheme="dark"]', dark, "dark") + "\n"
    + "/* A phone's list is the whole screen: the rail column loses the inset it stands in from the window edge. */\n"
    + "@media (max-width: 53rem), (max-height: 30rem) and (pointer: coarse) {\n" + indent(plain(":root, html:root[data-scheme]", { "--conversation-rail-width": "374px" })) + "\n}\n\n"
    + "/* Machine accents (hub-web/src/machine-accent.ts): append a set, never reorder. */\n"
    + accentBlocks + "\n"
    + "/* Dark wells: the dark roles of the colourway in use, in either scheme. */\n"
    // Dialog inputs are not wells: the pairing fields are --panel fields with a
    // --line-strong edge in both schemes (styles.css dialog input).
    + ".terminal-mount:not(.conversation-active), .transcript, .terminal-search input, .attention-payload pre,\n.connection-log pre {\n  color-scheme: dark;\n"
    + declarations(colours("dark")) + "\n}\n\n"
    + "/* More contrast: firmer secondary text and lines, and a plain page without bands.\n   html:root[data-scheme] outranks the scheme blocks above. */\n"
    + "@media (prefers-contrast: more) {\n" + indent(plain(":root, html:root[data-scheme]", {
      "--ink-mid": "color-mix(in srgb, var(--ink) 84%, var(--bg-panel))",
      "--text-mid": "color-mix(in srgb, var(--ink) 84%, var(--bg-panel))",
      "--line-subtle": "var(--line-strong)",
      "--bg-band": "var(--bg-root)",
    })) + "\n}\n"
    + "/* More contrast or reduced transparency: every surface is already opaque; the washes become opaque too. */\n"
    + "@media (prefers-contrast: more), (prefers-reduced-transparency: reduce) {\n" + indent(plain(":root, html:root[data-scheme]", { "--tint-base": "var(--bg-panel)" })) + "\n}\n";
  if (values.check) {
    if (readFileSync(values.output, "utf8") !== output) throw new Error("Generated tokens.css has drifted; run npm run tokens and commit the result.");
  } else {
    writeFileSync(values.output, output);
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
