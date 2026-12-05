#!/usr/bin/env node
// Renders 2026-12-05-visual-language-concepts.html and 2026-12-05-visual-language-contrast.md:
// four Commander surfaces as one piece of markup, drawn under three token sets (Paper, Blueprint,
// Strata). Every text and background pair is measured here and the run fails if one is under AA.
// The hero's two phones are images: today's capture and the pick's thread, shot headless by this
// script, and each is counted pixel by pixel for the strip under it. No script in the output.
// Run from anywhere: node docs/design/commander/2026-12-05-visual-language-concepts.render.mjs
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../..");
const { chromium } = createRequire(join(root, "hub-web/package.json"))("@playwright/test");
const face = (family, weights, file) => `@font-face{font-family:${family};font-style:normal;font-weight:${weights};font-display:swap;src:url("data:font/woff2;base64,${readFileSync(join(root, "hub-web/src/fonts", file)).toString("base64")}") format("woff2")}`;
const FONTS = `${face("Inter", "100 900", "Inter-latin-wght.woff2")}${face("'JetBrains Mono'", "100 800", "JetBrainsMono-latin-wght.woff2")}`;
const PICK = "c";
const SCHEMES = ["light", "dark"];

// ---------------------------------------------------------------- token sets
const ROLES = [
  ["canvas", "page background"],
  ["mark", "the background's pattern stroke or band; the worst case under text"],
  ["surface", "cards, sheets, dialogs, the header and the composer"],
  ["sunken", "wells: code, tags, quiet buttons, fields"],
  ["line", "hairlines; decorative, never the only sign of anything"],
  ["edge", "outlines of controls; 3:1"],
  ["ink", "text"],
  ["ink2", "secondary text"],
  ["action", "the one filled button, the focus ring, the chosen radio"],
  ["onAction", "the label on the filled button"],
  ["link", "text buttons and links"],
  ["select", "the chosen row"],
  ["you", "the operator's turn"],
  ["onYou", "text on the operator's turn"],
  ["needs", "the “needs you” fill"],
  ["onNeeds", "text on the “needs you” fill"],
  ["needsInk", "“needs you” set as text"],
  ["needsMark", "“needs you” as a dot or an outline; 3:1"],
  ["ok", "working, live"],
  ["danger", "blocked, not sent"],
  ["off", "idle and offline marks; 3:1"],
];
const set = (values) => Object.fromEntries(values.trim().split(/\s+/).map((hex, index) => [ROLES[index][0], hex]));
const CONCEPTS = [
  { key: "a", name: "Paper", eyebrow: "Concept A · Paper", title: "Ruled, not boxed",
    lede: "Flat warm paper with no shadow, blur or gradient. A card is a ruled section of the page and has no box. The accent is ink: the one filled button is black, links are underlined. A conversation is a transcript with speaker labels and no bubbles; your turns sit on a sunken band. “Needs you” is an amber highlighter over its label.",
    shape: [["Container", "0", "0"], ["Control", "4px", "4px"], ["Tag", "2px", "2px"], ["Button", "4px", "4px"]],
    rules: ["Surfaces separate by a 2px ink rule above and space below.", "Nothing is round: there are no pills and no circles but the state dots.", "Hue appears only as amber (needs you), green (working) and red (blocked, not sent).", "Overlays have an ink hairline and no shadow.", "Inter for reading; mono small capitals for labels and tags. No serif."],
    light: set("#F4F1EA #F4F1EA #FCFAF5 #EAE6DB #D8D2C4 #8A8372 #1C1B18 #5A554A #1C1B18 #FCFAF5 #1C1B18 #EAE6DB #EAE6DB #1C1B18 #F2B632 #1C1B18 #7A5200 #A86400 #1F6B45 #A8261C #7A7467"),
    dark: set("#171614 #171614 #1F1E1B #272521 #35322C #8E8878 #ECE7DC #ACA697 #ECE7DC #171614 #ECE7DC #272521 #272521 #ECE7DC #EDB548 #1A1405 #EDB548 #EDB548 #6CC495 #F0857A #9C978B") },
  { key: "b", name: "Blueprint", eyebrow: "Concept B · Blueprint", title: "Line-drawn on a field",
    lede: "The bold one. The page is a cobalt drafting sheet with an 8px grid; in light it is blue ink on vellum. Everything is a line drawing: square corners, 1px outlines, a double line round a sheet. A choice is marked by corner ticks, an offline machine by hatching, and each state has its own dot shape. Names, labels and buttons are uppercase mono. Amber is the complement of the field.",
    shape: [["Everything", "0", "0"]],
    rules: ["Surfaces separate by a 1px outline that clears 3:1.", "A selection is four corner ticks; a sheet has a double line; offline is hatched.", "State dots differ in shape: square working, hollow square idle, amber diamond needs you, red triangle blocked.", "One hue for the whole field. Amber is its complement.", "Mono uppercase for names, labels and buttons; Inter for sentences."],
    light: set("#F1EFE7 #E3E3E0 #FAF9F4 #E6E6E1 #B5C1DB #5F78AA #102F70 #44598A #123F9B #FFFFFF #123F9B #FAF9F4 #123F9B #FFFFFF #F6B52B #1B1300 #7A5000 #A86400 #1B6943 #A8261C #6A7892"),
    dark: set("#103A85 #1C4795 #0B2C68 #082254 #3A5FA6 #9DB6E6 #F4F7FD #C3D3F2 #F4F7FD #0B2C68 #F4F7FD #0B2C68 #F4F7FD #0B2C68 #FFB829 #1B1300 #FFC24A #FFB829 #86E6B4 #FFA79C #B4C3E0") },
  { key: "c", name: "Strata", eyebrow: "Concept C · Strata", title: "Depth by tone",
    lede: "Sandstone neutrals, the Petra in Petrastella, with the petrol teal of the brand mark as the only accent. The page is laid in soft horizontal bands. A surface is a lighter, opaque step with no border and no blur; only a sheet or a dialog casts a shadow. Shape has one rule: round means press, square means fact. A question is a flat amber card.",
    shape: [["Container", "16px", "16px"], ["Control", "10px", "10px"], ["Tag", "6px", "6px"], ["Button", "pill", "999px"]],
    rules: ["Surfaces separate by a step in tone; there are no borders except on a field.", "Round means press: only buttons are pills. Tags, counts and states are 6px.", "Hue is the teal accent on one button and on links, and amber on what needs you.", "One shadow, for overlays. No blur, no gradient, no glow.", "Inter throughout; weight carries hierarchy. No serif."],
    light: set("#EFE7DA #E6DCCB #FBF7F0 #E7DECF #D9CFBD #857964 #23201B #5A5245 #0B6B73 #FFFFFF #0A616A #D3E6E3 #D3E6E3 #23201B #F4B740 #2A1A05 #774C00 #A45F00 #256F37 #A53024 #786F60"),
    dark: set("#1B1815 #221E1A #28241F #151310 #3B352D #9A8F7D #F0EADF #B8AE9D #62CBC8 #06282A #62CBC8 #1F3A3A #1F3A3A #F0EADF #F4B740 #2A1A05 #F0BC57 #F4B740 #7CCB86 #F08C80 #A39A8B") },
];
const kebab = (role) => role.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
const vars = (palette) => ROLES.map(([role]) => `--c-${kebab(role)}:${palette[role]}`).join(";");

// ---------------------------------------------------------------- contrast
const luminance = (hex) => {
  const [r, g, b] = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a, b) => { const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x); return (hi + 0.05) / (lo + 0.05); };
const on = (fg, backgrounds, min, where) => backgrounds.map((bg) => ({ fg, bg, min, where }));
const PAIRS = [
  ...on("ink", ["canvas", "mark", "surface", "sunken", "select"], 4.5, "text"),
  ...on("ink2", ["canvas", "mark", "surface", "sunken", "select"], 4.5, "secondary text, labels, times"),
  ...on("link", ["surface", "canvas", "mark", "sunken"], 4.5, "Change, Sign in, Try again"),
  ...on("onAction", ["action"], 4.5, "Next, Send, Send code"),
  ...on("onYou", ["you"], 4.5, "the operator's turn"),
  ...on("onNeeds", ["needs"], 4.5, "the question, the needs-you tag"),
  ...on("needsInk", ["surface", "canvas", "mark"], 4.5, "“needs you” as a word"),
  ...on("ok", ["surface", "canvas", "mark", "sunken"], 4.5, "working, live"),
  ...on("danger", ["surface", "canvas", "mark", "sunken"], 4.5, "Blocked, Not sent"),
  ...on("edge", ["surface", "sunken", "canvas"], 3, "outline of a button or field"),
  ...on("action", ["surface", "canvas", "select"], 3, "focus ring, radio, current step"),
  ...on("needsMark", ["surface", "canvas", "mark"], 3, "amber dot, amber outline"),
  ...on("off", ["surface", "canvas", "mark"], 3, "idle and offline dots"),
];
const measured = CONCEPTS.map((concept) => PAIRS.map((pair) => ({ ...pair, light: ratio(concept.light[pair.fg], concept.light[pair.bg]), dark: ratio(concept.dark[pair.fg], concept.dark[pair.bg]) })));
const failures = measured.flatMap((rows, index) => rows.flatMap((row) => SCHEMES.filter((scheme) => row[scheme] < row.min).map((scheme) => `${CONCEPTS[index].name} ${scheme}: ${row.fg} on ${row.bg} is ${row[scheme].toFixed(2)}, needs ${row.min}`)));
if (failures.length) throw new Error(`contrast under AA:\n${failures.join("\n")}`);
const fmt = (value) => value.toFixed(2);
const lowest = (rows, scheme, min) => rows.filter((row) => row.min === min).reduce((worst, row) => (row[scheme] < worst[scheme] ? row : worst));

// ---------------------------------------------------------------- marks (copied from hub-web/src/provider-mark.ts and project-crown.ts)
const ray = (angle, length) => { const r = (angle * Math.PI) / 180; return `<path d="M12 12L${(12 + Math.cos(r) * length).toFixed(2)} ${(12 + Math.sin(r) * length).toFixed(2)}"/>`; };
const MARKS = {
  claude: `<g stroke="#D97757" stroke-width="2.3" stroke-linecap="round">${[0, 30, 60, 90, 120, 150, 180, 210, 240, 270, 300, 330].map((angle, index) => ray(angle - 90, index % 2 ? 7.4 : 10)).join("")}</g>`,
  codex: `<g fill="none" stroke="currentColor" stroke-width="1.6">${[0, 60, 120, 180, 240, 300].map((angle) => `<rect x="9" y="2.6" width="6" height="12.4" rx="3" transform="rotate(${angle} 12 12)"/>`).join("")}</g>`,
  grok: `<g fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M17.6 6.9A8 8 0 1 0 18.9 15"/><path d="M4.5 20.5L20.5 3.5"/></g>`,
};
const mark = (cli) => `<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false">${MARKS[cli]}</svg>`;
const CROWN = `<svg class="crown" viewBox="0 0 14 14" role="img" aria-label="Crown holder" focusable="false"><path fill="currentColor" stroke="currentColor" stroke-linejoin="round" d="M.5 3.5L4 7l3-5.5L10 7l3.5-3.5-1 7h-11z"/><path fill="currentColor" d="M1 12h12v2H1z"/></svg>`;

// ---------------------------------------------------------------- the four surfaces (one markup for every concept)
const st = (state, word) => `<span class="st ${state}"><i class="sd ${state}"></i><span class="w">${word}</span></span>`;
const brow = (cli, name, state, word, when, extra = "") => `<div class="brow"><span class="av">${mark(cli)}</span><span class="who"><span class="role">${name}</span>${extra}${st(state, word)}</span><span class="end">${when}</span></div>`;
const lane = (name, state, online = true) => `<div class="lane"><i class="sd ${online ? "working" : "offline"}" role="img" aria-label="${online ? "online" : "offline"}"></i><span class="lane-name">${name}</span><span>${state}</span></div>`;
const cards = () => `<div class="surf"><p class="cap">Project cards</p>
<article class="pc" aria-label="cassy"><header class="pc-head"><strong class="pc-name">cassy</strong><span class="pc-sum">train 3/5 · 8 workers · 11 blocked</span></header>
${lane("soundwave", `<span class="mono">4.75.0</span>`)}${brow("claude", "agile-hawk-33", "working", "working", `now<span class="unread" aria-label="2 unread">2</span>`, CROWN)}
${lane("prowl", `updating to <span class="mono">4.75.0</span> · 1 of 2`)}${brow("claude", "lively-crow-47", "working", "loaded 9:01 AM", "now")}${brow("codex", "fierce-pelican-9", "idle", "next", "12m")}</article>
<article class="pc" aria-label="pulse-card"><header class="pc-head"><strong class="pc-name">pulse-card</strong><span class="pc-sum">2 workers · 0 blocked</span></header>
${lane("soundwave", `<span class="mono">4.75.0</span>`)}${brow("claude", "watchful-hound-2", "needs", "needs you", "4m")}</article>
<article class="pc off" aria-label="accounting"><header class="pc-head"><strong class="pc-name">accounting</strong><span class="pc-sum">idle · no workers</span></header>
${lane("prowl", "offline since 9:02 AM · 1 last known", false)}${brow("claude", "calm-otter-12", "offline", "last known", "16m")}</article></div>`;

const account = (name, line, tag, chosen) => `<div class="opt${chosen ? " on" : ""}"><i class="radio${chosen ? " on" : ""}"></i><span class="opt-t"><span class="opt-n">${name}${tag ? `<span class="tag">${tag}</span>` : ""}</span><span class="opt-m">${line}</span></span></div>`;
const sheet = () => `<div class="surf"><p class="cap">New session, step 2</p>
<div class="sheet" role="group" aria-label="New session"><header class="sh-head"><strong class="sh-title">New session</strong><span class="sh-x" role="img" aria-label="Close">×</span></header>
<p class="mline"><i class="sd working" role="img" aria-label="online"></i><b>soundwave</b><span class="lnk">Change</span></p>
<ol class="steps"><li class="done"><span class="n">1</span><span class="k">Project</span><span class="a">pulse-card</span></li><li aria-current="step"><span class="n">2</span><span class="k">Supervisor</span></li><li><span class="n">3</span><span class="k">Workers</span></li></ol>
<div class="seg" role="group" aria-label="Supervisor"><span class="seg-o on">${mark("claude")}Claude</span><span class="seg-o">${mark("codex")}Codex</span><span class="seg-o">${mark("grok")}Grok</span></div>
<div class="opts" role="group" aria-label="Accounts">${account("support@gabber.studio", "77% of 5 h left · 62% of the week left", "Recommended", true)}${account("daniel@petrastella.io", "36% of 5 h left · 9% of the week left", "Default")}${account("ops@petrastella.io", "96% of 5 h left · 88% of the week left")}
<div class="opt out"><span class="opt-t"><span class="opt-n">billing@petrastella.io</span><span class="opt-m">Signed out on soundwave</span></span><span class="lnk">Sign in</span></div></div>
<footer class="foot"><span class="btn">Back</span><span class="btn fill">Next</span></footer></div></div>`;

const thread = (reply = true) => `<div class="surf"><p class="cap">Conversation</p>
<div class="thread" role="group" aria-label="Conversation with cas-src"><header class="th-head"><span class="av">${mark("claude")}</span><span class="th-t"><strong>cas-src</strong><span class="th-sub">Atlas · patient-pelican-9</span></span>${st("working", "Live")}</header>
<div class="th-body"><p class="time">9:55 AM</p>
<div class="msg you"><span class="spk">You</span><p>Did the tokens drift test move?</p></div>
<div class="msg"><span class="spk">Atlas</span><p>No — unchanged since 3.25.3. The gate's only new failure is one lint warning.</p></div>
<div class="msg blocker"><span class="spk">Atlas</span><span class="kind"><i class="sd danger"></i><span class="w">Blocked</span></span><p>The release gate went red. The train is held; nothing was tagged or pushed to main.</p><code class="ref"><span>attention.rs:212</span> <span>· needless_borrow</span></code></div>
<div class="ask"><span class="kind"><i class="sd needs"></i><span class="w">Needs you</span></span><p>Gate run 33512 failed on that one warning. Fix it in-train — one worker, about ten minutes — or ship 3.26.0 with it allowlisted?</p><div class="answers"><span class="btn">Fix in-train</span><span class="btn">Ship with allowlist</span></div></div>
<p class="time">9:58 AM</p>
${reply ? `<div class="msg you"><span class="spk">You</span><p>Fix it in-train.</p></div><p class="fail">Not sent · <span class="lnk">Try again</span></p>` : ""}</div>
<footer class="composer"><span class="field">Message the cas-src supervisor</span><span class="btn fill">Send</span></footer></div></div>`;

const dialog = () => `<div class="surf"><p class="cap">Dialog</p>
<div class="scrim"><div class="dialog" role="group" aria-label="Pair a machine"><strong class="dg-title">Pair a machine</strong>
<p class="dg-p">We'll email a six-digit code. Enter it on the machine to pair it with this hub.</p>
<span class="lbl">Email</span><span class="input">daniel@petrastella.io<i class="caret"></i></span><p class="hint">The code works once and lasts ten minutes.</p>
<footer class="foot"><span class="btn">Cancel</span><span class="btn fill">Send code</span></footer></div></div></div>`;
const stage = (key) => `<div class="vl vl-${key}"><div class="col">${cards()}</div><div class="col">${thread()}</div><div class="col">${sheet()}${dialog()}</div></div>`;

// ---------------------------------------------------------------- surface CSS: structure first, then one block per concept
const dark = (css) => `@media screen and (prefers-color-scheme:dark){${css}}`;
const SURFACE_CSS = `
.vl{--mono:"JetBrains Mono",ui-monospace,monospace;--sans:Inter,ui-sans-serif,system-ui,sans-serif;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:28px 24px;align-items:start;padding:24px;background:var(--c-bg);color:var(--c-ink);font:400 15px/1.45 var(--sans);-webkit-font-smoothing:antialiased}
.vl *{box-sizing:border-box}.vl p{margin:0}.vl svg{display:block}
.vl .col{display:grid;gap:28px;min-width:0}.vl .surf{min-width:0}
.vl .cap{margin-bottom:10px;color:var(--c-ink2);font:var(--f-label);letter-spacing:var(--ls-label);text-transform:var(--tt-label)}
.vl .mono{font-family:var(--mono);font-size:.93em}
.vl .sd{flex:none;display:inline-block;width:8px;height:8px;border-radius:50%;background:var(--c-off)}
.vl .sd.working{background:var(--c-ok)}.vl .sd.needs{background:var(--c-needs-mark)}.vl .sd.danger{background:var(--c-danger)}
.vl .sd.idle,.vl .sd.offline{background:none;border:1.5px solid var(--c-off)}
.vl .st,.vl .kind{display:inline-flex;align-items:center;gap:6px;color:var(--c-ink2);font-size:13px}
.vl .st.needs{color:var(--c-needs-ink);font-weight:600}
.vl .btn{display:inline-flex;align-items:center;justify-content:center;min-height:40px;padding:0 16px;border:1px solid var(--c-edge);border-radius:var(--r-btn);background:var(--c-surface);color:var(--c-ink);font:var(--f-btn);letter-spacing:var(--ls-btn);text-transform:var(--tt-btn);text-align:center}
.vl .btn.fill{border-color:var(--c-action);background:var(--c-action);color:var(--c-on-action)}
.vl .lnk{color:var(--c-link);font-weight:600;text-decoration:var(--td-link);text-underline-offset:3px;white-space:nowrap}
.vl .pc{margin-bottom:12px;padding:14px 16px;border:1px solid var(--c-line);border-radius:var(--r-box);background:var(--c-surface);color:var(--c-ink)}
.vl .pc:last-child{margin-bottom:0}
.vl .pc-head{display:flex;flex-wrap:wrap;align-items:baseline;gap:2px 10px}
.vl .pc-name,.vl .th-t strong{font:var(--f-name);letter-spacing:var(--ls-name);text-transform:var(--tt-name)}
.vl .pc-sum,.vl .th-sub{color:var(--c-ink2);font-size:13px}
.vl .lane{display:flex;flex-wrap:wrap;align-items:center;gap:2px 8px;margin-top:10px;padding-top:8px;border-top:1px solid var(--c-line);color:var(--c-ink2);font-size:13px}
.vl .lane-name{color:var(--c-ink);font-weight:600}
.vl .brow{display:grid;grid-template-columns:22px minmax(0,1fr) auto;align-items:center;gap:10px;padding-top:8px}
.vl .av{width:22px;height:22px;color:var(--c-ink)}.vl .av svg{width:100%;height:100%}
.vl .who{display:flex;flex-wrap:wrap;align-items:center;gap:1px 8px;min-width:0}.vl .who .st{flex-basis:100%}
.vl .role{font-weight:600;overflow-wrap:anywhere}
.vl .crown{width:12px;height:12px;color:var(--c-ink2)}
.vl .end{display:flex;align-items:center;gap:8px;color:var(--c-ink2);font-size:13px}
.vl .unread{display:inline-flex;align-items:center;justify-content:center;min-width:20px;height:20px;padding:0 6px;border:1px solid var(--c-ink);border-radius:var(--r-tag);background:var(--c-ink);color:var(--c-surface);font:600 12px/1 var(--mono)}
.vl .sheet,.vl .dialog{padding:18px;border:1px solid var(--c-line);border-radius:var(--r-box);background:var(--c-surface);color:var(--c-ink);box-shadow:var(--sh-overlay)}
.vl .sh-head{display:flex;align-items:center;justify-content:space-between;gap:12px}
.vl .sh-title,.vl .dg-title{display:block;font:var(--f-title);letter-spacing:var(--ls-title);text-transform:var(--tt-title)}
.vl .sh-x{color:var(--c-ink2);font-size:22px;line-height:1}
.vl .mline{display:flex;align-items:center;gap:8px;margin-top:6px;color:var(--c-ink2);font-size:13px}.vl .mline b{color:var(--c-ink)}
.vl .steps{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;margin:14px 0;padding:0;list-style:none}
.vl .steps li{display:grid;align-content:start;gap:1px;padding-top:8px;border-top:2px solid var(--c-line);color:var(--c-ink2);font-size:13px}
.vl .steps .done{border-top-color:var(--c-ink2)}
.vl .steps [aria-current]{padding-top:6px;border-top:4px solid var(--c-action);color:var(--c-ink);font-weight:600}
.vl .steps .n{font:600 11px/1.4 var(--mono)}.vl .steps .a{color:var(--c-ink);overflow-wrap:anywhere}
.vl .seg{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:6px;margin-bottom:10px}
.vl .seg-o{display:flex;align-items:center;justify-content:center;gap:6px;min-height:40px;border:1px solid var(--c-edge);border-radius:var(--r-ctl);color:var(--c-ink);font:var(--f-btn);letter-spacing:var(--ls-btn);text-transform:var(--tt-btn)}
.vl .seg-o svg{width:16px;height:16px}
.vl .seg-o.on{border-color:var(--c-ink);background:var(--c-select);box-shadow:inset 0 0 0 1px var(--c-ink)}
.vl .opt{display:grid;grid-template-columns:16px minmax(0,1fr);align-items:center;gap:10px;padding:10px;border-top:1px solid var(--c-line)}
.vl .opt.on{background:var(--c-select)}
.vl .opt.out{grid-template-columns:minmax(0,1fr) auto;padding-left:36px}
.vl .radio{width:16px;height:16px;border:1.5px solid var(--c-edge);border-radius:50%}.vl .radio.on{border:5px solid var(--c-action)}
.vl .opt-t{display:grid;gap:1px;min-width:0}
.vl .opt-n{display:flex;flex-direction:column;align-items:flex-start;gap:2px 8px;font-weight:600;overflow-wrap:anywhere}
.vl .opt-m,.vl .hint{color:var(--c-ink2);font-size:13px}
.vl .tag{padding:1px 6px;border:var(--tag-bw,0) solid var(--c-edge);border-radius:var(--r-tag);background:var(--tag-bg,none);color:var(--c-ink2);font:var(--f-tag);letter-spacing:var(--ls-tag);text-transform:var(--tt-tag)}
.vl .foot{display:flex;justify-content:flex-end;gap:10px;margin-top:16px}
.vl .thread{border:1px solid var(--c-line);background:var(--c-bg)}
.vl .th-head{display:flex;align-items:center;gap:10px;padding:10px 14px;border-bottom:1px solid var(--c-line);background:var(--c-surface)}
.vl .th-head .av{width:28px;height:28px}.vl .th-t{display:grid;flex:1;min-width:0}
.vl .th-body{display:flex;flex-direction:column;align-items:flex-start;gap:10px;padding:14px}
.vl .time{color:var(--c-ink2);font:var(--f-meta)}
.vl .msg,.vl .ask{max-width:90%;padding:10px 14px;border:1px solid var(--c-line);border-radius:var(--r-msg);background:var(--c-surface);color:var(--c-ink)}
.vl .msg.you{align-self:flex-end;border-color:var(--c-you);background:var(--c-you);color:var(--c-on-you)}
.vl .spk{display:none}
.vl .kind{margin-bottom:4px;font-weight:600}
.vl .blocker .kind{color:var(--c-danger)}
.vl .ref{display:block;margin-top:8px;padding:6px 8px;border-radius:var(--r-tag);background:var(--c-sunken);color:var(--c-ink);font:13px/1.4 var(--mono);overflow-wrap:anywhere}.vl .ref span{white-space:nowrap}
.vl .answers{display:flex;flex-wrap:wrap;gap:8px;margin-top:10px}
.vl .fail{align-self:flex-end;color:var(--c-danger);font-size:13px;font-weight:600}
.vl .composer{display:flex;align-items:center;gap:8px;padding:10px 12px;border-top:1px solid var(--c-line);background:var(--c-surface)}
.vl .field,.vl .input{display:flex;align-items:center;min-width:0;min-height:42px;padding:0 12px;border:1px solid var(--c-edge);border-radius:var(--r-ctl);background:var(--c-field,var(--c-surface));color:var(--c-ink)}
.vl .field{flex:1;color:var(--c-ink2);font-size:14px;line-height:1.3}
.vl .input{outline:2px solid var(--c-action);outline-offset:1px;overflow-wrap:anywhere}
.vl .caret{flex:none;width:1.5px;height:18px;margin-left:1px;background:var(--c-ink)}
.vl .scrim{padding:22px 18px;background:linear-gradient(rgb(0 0 0/.18),rgb(0 0 0/.18)),var(--c-bg)}
.vl .dg-p{margin:6px 0 14px;color:var(--c-ink2)}
.vl .lbl{display:block;margin-bottom:5px;color:var(--c-ink2);font:var(--f-tag);letter-spacing:var(--ls-tag);text-transform:var(--tt-tag)}
.vl .hint{margin-top:7px}
@media (max-width:900px){.vl{grid-template-columns:minmax(0,1fr);padding:14px}}

/* A · Paper: ruled, not boxed */
.vl-a{${vars(CONCEPTS[0].light)};--c-bg:var(--c-canvas);--r-box:0;--r-ctl:4px;--r-tag:2px;--r-btn:4px;--r-msg:0;--sh-overlay:none;--td-link:underline;
--f-label:600 11px/1.4 var(--mono);--ls-label:.08em;--tt-label:uppercase;--f-tag:600 10.5px/1.5 var(--mono);--ls-tag:.06em;--tt-tag:uppercase;
--f-name:650 16px/1.3 var(--sans);--f-title:650 19px/1.25 var(--sans);--f-btn:600 14px/1.1 var(--sans);--f-meta:500 12px/1.4 var(--mono)}
.vl-a .pc{margin-bottom:18px;padding:10px 0 0;border:0;border-top:2px solid var(--c-ink);background:none}
.vl-a .st.needs .w,.vl-a .ask .kind .w{padding:0 5px;background:var(--c-needs);color:var(--c-on-needs)}
.vl-a .sheet,.vl-a .dialog{border-color:var(--c-ink)}
.vl-a .thread{border-color:var(--c-ink)}
.vl-a .th-head{border-bottom-color:var(--c-ink);background:none}
.vl-a .th-body{align-items:stretch;gap:14px}
.vl-a .msg,.vl-a .ask{max-width:none;padding:0;border:0;background:none}
.vl-a .spk{display:block;margin-bottom:2px;color:var(--c-ink2);font:var(--f-label);letter-spacing:var(--ls-label);text-transform:uppercase}
.vl-a .msg.you{align-self:stretch;margin:0 -14px;padding:10px 14px;background:var(--c-you);color:var(--c-on-you)}
.vl-a .ask{padding:10px 0;border-top:1px solid var(--c-ink);border-bottom:1px solid var(--c-ink)}
.vl-a .kind{font:var(--f-label);letter-spacing:var(--ls-label);text-transform:uppercase}
.vl-a .composer{border-top-color:var(--c-ink);background:none}

/* B · Blueprint: line-drawn on a field */
.vl-b{${vars(CONCEPTS[1].light)};--c-bg:linear-gradient(var(--c-mark) 1px,transparent 1px) 0 0/100% 8px,linear-gradient(90deg,var(--c-mark) 1px,transparent 1px) 0 0/8px 100%,var(--c-canvas);
--tick:linear-gradient(var(--c-ink),var(--c-ink));--ticks:var(--tick) 0 0/9px 2px,var(--tick) 0 0/2px 9px,var(--tick) 100% 0/9px 2px,var(--tick) 100% 0/2px 9px,var(--tick) 0 100%/9px 2px,var(--tick) 0 100%/2px 9px,var(--tick) 100% 100%/9px 2px,var(--tick) 100% 100%/2px 9px;
--r-box:0;--r-ctl:0;--r-tag:0;--r-btn:0;--r-msg:0;--sh-overlay:none;--td-link:underline;--tag-bw:1px;
--f-label:600 11px/1.4 var(--mono);--ls-label:.1em;--tt-label:uppercase;--f-tag:600 10.5px/1.5 var(--mono);--ls-tag:.06em;--tt-tag:uppercase;
--f-name:600 14px/1.35 var(--mono);--ls-name:.04em;--tt-name:uppercase;--f-title:600 15px/1.3 var(--mono);--ls-title:.1em;--tt-title:uppercase;--f-btn:600 12px/1.1 var(--mono);--ls-btn:.08em;--tt-btn:uppercase;--f-meta:500 12px/1.4 var(--mono)}
.vl-b .pc,.vl-b .thread,.vl-b .msg{border-color:var(--c-edge)}
.vl-b .pc.off{background:repeating-linear-gradient(135deg,transparent 0 7px,var(--c-mark) 7px 8px),var(--c-surface)}
.vl-b .sheet,.vl-b .dialog{border:3px double var(--c-ink)}
.vl-b .sd,.vl-b .radio{border-radius:0}.vl-b .sd.needs{transform:rotate(45deg)}.vl-b .sd.danger{width:10px;height:9px;clip-path:polygon(50% 0,100% 100%,0 100%)}
.vl-b .sd.offline{background:linear-gradient(135deg,transparent 44%,var(--c-off) 44% 56%,transparent 56%)}
.vl-b .st .w,.vl-b .kind .w,.vl-b .lnk,.vl-b .steps .k{font:600 11px/1.5 var(--mono);letter-spacing:.06em;text-transform:uppercase}
.vl-b .st.needs .w{padding:0 5px;border:1px solid var(--c-needs-mark)}
.vl-b .ask{border:2px solid var(--c-needs-mark)}
.vl-b .ask .kind .w{padding:0 5px;background:var(--c-needs);color:var(--c-on-needs)}
.vl-b .unread{background:none;color:var(--c-ink)}
.vl-b .seg-o.on,.vl-b .opt.on{border-color:var(--c-edge);background:var(--ticks),var(--c-select);background-repeat:no-repeat;box-shadow:none}
.vl-b .opt.on{border-color:var(--c-line)}
.vl-b .th-head,.vl-b .composer{border-color:var(--c-edge)}

/* C · Strata: depth by tone */
.vl-c{${vars(CONCEPTS[2].light)};--c-bg:linear-gradient(180deg,var(--c-canvas) 0 18%,var(--c-mark) 24% 43%,var(--c-canvas) 49% 69%,var(--c-mark) 75%);--c-field:var(--c-sunken);
--r-box:16px;--r-ctl:10px;--r-tag:6px;--r-btn:999px;--r-msg:16px;--sh-overlay:0 16px 40px rgb(20 16 10/.24);--td-link:none;--tag-bg:var(--c-sunken);
--f-label:600 12px/1.4 var(--sans);--f-tag:600 11.5px/1.5 var(--sans);--f-name:650 16px/1.3 var(--sans);--f-title:650 20px/1.25 var(--sans);--f-btn:600 14px/1.1 var(--sans);--f-meta:500 12px/1.4 var(--sans)}
.vl-c .pc,.vl-c .sheet,.vl-c .dialog,.vl-c .thread,.vl-c .msg,.vl-c .ask,.vl-c .th-head,.vl-c .composer,.vl-c .opt,.vl-c .btn,.vl-c .seg-o{border-color:transparent}
.vl-c .lane{margin:10px -16px 0;padding:6px 16px;border:0;background:var(--c-sunken)}
.vl-c .btn{background:var(--c-sunken)}.vl-c .btn.fill{background:var(--c-action)}
.vl-c .st.needs .w{padding:0 7px;border-radius:var(--r-tag);background:var(--c-needs);color:var(--c-on-needs)}
.vl-c .unread{border-color:transparent;background:var(--c-sunken);color:var(--c-ink)}
.vl-c .seg{gap:0;padding:3px;border-radius:13px;background:var(--c-sunken)}
.vl-c .seg-o.on{background:var(--c-surface);box-shadow:inset 0 0 0 1.5px var(--c-action)}
.vl-c .opt{border-radius:var(--r-ctl)}
.vl-c .ask{background:var(--c-needs);color:var(--c-on-needs)}
.vl-c .ask .kind{color:var(--c-on-needs)}.vl-c .ask .sd{background:var(--c-on-needs)}
.vl-c .ask .btn{background:var(--c-surface);color:var(--c-ink)}
${dark(CONCEPTS.map((concept) => `.vl-${concept.key}{${vars(concept.dark)}}`).join(""))}
@media print{.vl{print-color-adjust:exact;-webkit-print-color-adjust:exact}.vl .surf{break-inside:avoid}}`;

// ---------------------------------------------------------------- hero images and the pixel count
const FAMILIES = [["red", "red"], ["amber", "amber"], ["green", "green"], ["teal", "teal"], ["blue", "blue"], ["violet", "violet"], ["pink", "pink"]];
const CHROMA = 0.05;
const todayShot = (fixture, scheme) => readFileSync(join(here, `2026-12-05-visual-language/today/today-${fixture}-phone-${scheme}.png`));
const browser = await chromium.launch({ headless: true });
const images = {};
const census = {};
try {
  for (const scheme of SCHEMES) {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, colorScheme: scheme, deviceScaleFactor: 1, reducedMotion: "reduce" });
    const page = await context.newPage();
    await page.setContent(`<!doctype html><meta name="color-scheme" content="light dark"><style>${FONTS}html,body{margin:0}${SURFACE_CSS}
.vl{display:block;padding:0}.vl .cap{display:none}.vl .thread{display:flex;flex-direction:column;min-height:844px;border:0}.vl .th-body{flex:1}</style><div class="vl vl-${PICK}">${thread(false)}</div>`);
    await page.evaluate(() => document.fonts.ready);
    const pick = await page.screenshot({ clip: { x: 0, y: 0, width: 390, height: 844 } });
    const count = (png) => page.evaluate(async ([data, floor]) => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const canvas = new OffscreenCanvas(image.width, image.height);
      const draw = canvas.getContext("2d");
      draw.drawImage(image, 0, 0);
      const pixels = draw.getImageData(0, 0, image.width, image.height).data;
      const linear = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
      const bins = { neutral: 0, red: 0, amber: 0, green: 0, teal: 0, blue: 0, violet: 0, pink: 0 };
      for (let at = 0; at < pixels.length; at += 4) {
        const [r, g, b] = [linear(pixels[at]), linear(pixels[at + 1]), linear(pixels[at + 2])];
        const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b), m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b), s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
        const A = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, B = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
        if (Math.hypot(A, B) < floor) { bins.neutral += 1; continue; }
        const hue = (Math.atan2(B, A) * 180) / Math.PI + (B < 0 ? 360 : 0);
        bins[hue < 15 ? "pink" : hue < 45 ? "red" : hue < 110 ? "amber" : hue < 170 ? "green" : hue < 235 ? "teal" : hue < 275 ? "blue" : hue < 325 ? "violet" : "pink"] += 1;
      }
      const total = pixels.length / 4;
      return Object.fromEntries(Object.entries(bins).map(([name, value]) => [name, (value / total) * 100]));
    }, [png.toString("base64"), CHROMA]);
    const jpeg = async (png) => {
      await page.setContent(`<style>html,body{margin:0}img{display:block}</style><img src="data:image/png;base64,${png.toString("base64")}">`);
      return `data:image/jpeg;base64,${(await page.screenshot({ type: "jpeg", quality: 68, clip: { x: 0, y: 0, width: 390, height: 844 } })).toString("base64")}`;
    };
    const ask = todayShot("conversation-ask", scheme);
    census[scheme] = { today: await count(ask), pick: await count(pick) };
    images[scheme] = { today: await jpeg(ask), pick: await jpeg(pick) };
    for (const fixture of ["conversations-list", "launch-form", "pairing-step-1"]) images[scheme][fixture] = await jpeg(todayShot(fixture, scheme));
    await context.close();
  }
} finally {
  await browser.close();
}
const colour = (bins) => 100 - bins.neutral;
const pct = (value) => (value < 0.95 ? value.toFixed(1) : String(Math.round(value)));
const both = (make) => SCHEMES.map((scheme) => `<span class="in-${scheme}">${make(scheme)}</span>`).join("");
const picture = (name, alt) => `<picture><source media="(prefers-color-scheme: dark)" srcset="${images.dark[name]}"><img src="${images.light[name]}" width="390" height="844" alt="${alt}"></picture>`;
const strip = (bins) => `<span class="strip" aria-hidden="true">${[["neutral"], ...FAMILIES].filter(([name]) => bins[name] > 0.05).map(([name]) => `<i class="h-${name}" style="flex-grow:${bins[name].toFixed(2)}"></i>`).join("")}</span>`;
const phone = (which, label, alt) => `<div class="ph"><p class="ph-k">${label}</p>${picture(which, alt)}${both((scheme) => strip(census[scheme][which]))}
<p class="ph-n">${both((scheme) => { const bins = census[scheme][which]; return `<b class="num">${pct(colour(bins))}%</b> of the screen is colour; amber is <b class="num">${pct((bins.amber / colour(bins)) * 100)}%</b> of that`; })}</p></div>`;
const SCREENS = SCHEMES.flatMap((scheme) => [["today", scheme, `Today, ${scheme}`], ["pick", scheme, `The pick, ${scheme}`]]);
const censusRows = [["neutral", "neutral"], ...FAMILIES].map(([name, label]) => `<tr><th scope="row">${label[0].toUpperCase()}${label.slice(1)}</th>${SCREENS.map(([which, scheme]) => `<td class="r mono">${census[scheme][which][name].toFixed(1)}</td>`).join("")}</tr>`).join("");

// ---------------------------------------------------------------- page pieces
const TELLS = [
  ["A coloured bar down the left edge", "23 rules", "The state is a word with a dot beside it; a question is a whole amber card or tag."],
  ["Frosted glass over a wallpaper", "11 blurs", "Opaque surfaces. Text never sits on a picture."],
  ["Gradient buttons with a glow", "45 gradient calls", "One flat filled button per sheet, in one colour."],
  ["Everything is a pill", "98 sites", "Shape has a job: in Strata round means press and nothing else is round."],
  ["Eight corner radii in one thread", "64 literal radii", "At most four radii per concept, each with a named use."],
  ["A serif title on a form", "10 uses", "Sans or mono titles; weight carries hierarchy."],
  ["A red flood for a blocker", "1 card", "A “Blocked” label in red on a neutral card."],
  ["Brown standing in for amber", "light theme", "Amber is a fill with dark text; the darker step is only for thin marks."],
];
const tokenTable = (concept) => `<table class="ledger tokens"><caption>${concept.name}: every colour role, light and dark</caption><thead><tr><th scope="col">Role</th><th scope="col">Light</th><th scope="col">Dark</th><th scope="col">Used for</th></tr></thead><tbody>
${ROLES.map(([role, use]) => `<tr><th scope="row" class="mono">${kebab(role)}</th>${SCHEMES.map((scheme) => `<td class="mono"><i class="sw" style="background:${concept[scheme][role]}"></i>${concept[scheme][role]}</td>`).join("")}<td>${use}</td></tr>`).join("")}</tbody></table>`;
const shapeFigure = (concept) => `<div class="shapes" role="img" aria-label="${concept.name} shape scale: ${concept.shape.map(([name, label]) => `${name} ${label}`).join(", ")}">${concept.shape.map(([name, label, radius]) => `<span class="shape"><i style="border-radius:${radius === "999px" ? "999px" : `${radius} 0 0 0`}"></i><span>${name}</span><span class="mono">${label}</span></span>`).join("")}</div>`;
const contrastTable = (concept, rows) => `<table class="ledger contrast"><caption>${concept.name}: ${rows.length} pairs measured in each theme. Lowest text pair ${SCHEMES.map((scheme) => { const row = lowest(rows, scheme, 4.5); return `${fmt(row[scheme])}:1 in ${scheme} (${kebab(row.fg)} on ${kebab(row.bg)})`; }).join(", ")}.</caption>
<thead><tr><th scope="col">Pair</th><th scope="col" class="r">Needs</th><th scope="col" class="r">Light</th><th scope="col" class="r">Dark</th><th scope="col" class="aa">AA</th><th scope="col" class="where">Where</th></tr></thead><tbody>
${rows.map((row) => `<tr><th scope="row" class="mono">${kebab(row.fg)} on ${kebab(row.bg)}</th><td class="r mono">${row.min}</td><td class="r mono">${fmt(row.light)}</td><td class="r mono">${fmt(row.dark)}</td><td class="aa">pass</td><td class="where">${row.where}</td></tr>`).join("")}</tbody></table>`;
const section = (concept, index) => `<section id="${concept.key}" class="concept"><header class="c-head"><p class="eyebrow">${concept.eyebrow}${concept.key === PICK ? ` <span class="picktag">The pick</span>` : ""}</p><h2>${concept.title}</h2><p class="lede">${concept.lede}</p></header>
${stage(concept.key)}
<div class="c-spec"><div><h3>The rules</h3><ol class="rules">${concept.rules.map((rule) => `<li>${rule}</li>`).join("")}</ol><h3>Shape scale</h3>${shapeFigure(concept)}</div><div class="scroll">${tokenTable(concept)}</div></div>
<div class="scroll">${contrastTable(concept, measured[index])}</div></section>`;
const worst = (index, scheme) => fmt(lowest(measured[index], scheme, 4.5)[scheme]);
const COMPARE = [
  ["How one surface is told from the next", "A 2px ink rule and space", "A 1px outline at 3:1", "A step in tone"],
  ["Shape", "Square; 4px controls; nothing round", "Square everywhere; ticks, hatching, a double line", "Round means press; 16, 10 and 6px for the rest"],
  ["Where hue appears", "Amber, green and red, on states only", "One blue for everything, amber against it", "Teal on one button and links; amber on what needs you"],
  ["Background", "Flat paper", "Cobalt with an 8px drafting grid", "Soft sandstone bands"],
  ["Type", "Inter, mono small capitals for labels", "Mono uppercase names and buttons", "Inter throughout"],
  ["Dark theme", "Warm near-black; the same ink logic inverted", "The field itself: white on cobalt", "Dark sandstone; surfaces step lighter"],
  ["Lowest text contrast, light and dark", ...[0, 1, 2].map((index) => `<span class="mono">${worst(index, "light")}</span> and <span class="mono">${worst(index, "dark")}</span>`)],
  ["Style rules to edit, beyond new token values", `<span class="mono">184</span>, and the thread is rebuilt as a transcript`, `<span class="mono">184</span>, and four new patterns (ticks, hatch, double line, dot shapes)`, `<span class="mono">136</span>, and no new component`],
  ["Weakest point", "Reads as a document: a long thread has little rhythm, images and code have no frame, and the question is the least marked of the three", "Tiring over a day; images, provider marks and code fight a saturated field, and the solid buttons are louder than the amber outline", "The quietest of the three: tone alone is a small difference, so it leans on spacing being right"],
];
const short = (concept) => concept.eyebrow.replace("Concept ", "");
const compareStack = `<dl class="cmp-stack">${COMPARE.map(([question, ...cells]) => `<div><dt>${question}</dt>${cells.map((cell, index) => `<dd${CONCEPTS[index].key === PICK ? ` class="pick"` : ""}><b>${short(CONCEPTS[index])}</b><span>${cell}</span></dd>`).join("")}</div>`).join("")}</dl>`;
const compareTable = `<table class="ledger compare"><caption>The three languages against the same questions</caption><thead><tr><th scope="col">Question</th>${CONCEPTS.map((concept) => `<th scope="col"${concept.key === PICK ? ` class="pick"` : ""}>${concept.eyebrow.replace("Concept ", "")}${concept.key === PICK ? ` <span class="picktag">The pick</span>` : ""}</th>`).join("")}</tr></thead><tbody>
${COMPARE.map(([question, ...cells]) => `<tr><th scope="row">${question}</th>${cells.map((cell, index) => `<td${CONCEPTS[index].key === PICK ? ` class="pick"` : ""}>${cell}</td>`).join("")}</tr>`).join("")}</tbody></table>`;

const PAGE_CSS = `
:root{color-scheme:light dark;--bg:#F7F4EE;--surface:#FFFFFF;--surface-hero:#F1E7DD;--line:#DAD3C7;--line-strong:#8F8371;--ink:#1B1D24;--ink-muted:#5A5F6E;--verdict:#2E3A9F;--verdict-soft:#DDE1F7;
--hue-neutral:#B9B2A6;--hue-red:#C2413A;--hue-amber:#E8A32C;--hue-green:#4E9A51;--hue-teal:#2B9C9C;--hue-blue:#3F6FD8;--hue-violet:#7B4FE0;--hue-pink:#D4589B;
--display:"Iowan Old Style","Palatino Linotype",Palatino,"Book Antiqua",Georgia,"Times New Roman",serif;--body:Inter,ui-sans-serif,system-ui,sans-serif;--mono:"JetBrains Mono",ui-monospace,monospace}
${dark(`:root{--bg:#12141A;--surface:#191C24;--surface-hero:#241E1E;--line:#2B3040;--line-strong:#6B7390;--ink:#E9E6E0;--ink-muted:#A3A7B4;--verdict:#A9B3FF;--verdict-soft:rgba(169,179,255,.16);--hue-neutral:#4A4F5E}.in-light{display:none!important}`)}
@media not screen{.in-dark{display:none!important}}@media (prefers-color-scheme:light){.in-dark{display:none!important}}
*{box-sizing:border-box}html{-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg);color:var(--ink);font:400 17px/26px var(--body)}
main{max-width:1168px;margin:0 auto;padding:0 24px 96px}
.mono,.num{font-family:var(--mono);font-variant-numeric:tabular-nums}
.eyebrow{margin:0 0 12px;color:var(--ink-muted);font:600 12px/16px var(--mono);letter-spacing:.08em;text-transform:uppercase}
h2{margin:0 0 8px;font:600 27px/32px var(--body);letter-spacing:-.01em}
h3{margin:24px 0 8px;font:600 17px/26px var(--body)}h3:first-child{margin-top:0}
.lede{max-width:68ch;margin:0;color:var(--ink);font-size:17px}
.note{max-width:60ch;margin:16px 0 0;color:var(--ink-muted);font:400 14px/20px var(--body)}
.hero{margin:0 -24px;padding:28px 24px 20px;background:var(--surface-hero);color:var(--ink)}
.hero-grid{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:40px;align-items:center}
.verdict{max-width:22ch;margin:0;font:400 clamp(30px,3.9vw,48px)/1.1 var(--display);letter-spacing:-.015em}
.verdict em{color:var(--verdict);font-style:normal}
.pair{display:grid;grid-template-columns:repeat(2,236px);gap:20px;margin:0}
.ph{display:grid;gap:8px;align-content:start}
.ph-k{margin:0;color:var(--ink-muted);font:600 12px/16px var(--mono);letter-spacing:.08em;text-transform:uppercase}
.ph img,.shots img{display:block;width:100%;height:auto;border:1px solid var(--line-strong)}
.strip{display:flex;height:14px;border:1px solid var(--line-strong)}.strip i{flex:0 0 0;min-width:0}
.h-neutral{background:var(--hue-neutral)}.h-red{background:var(--hue-red)}.h-amber{background:var(--hue-amber)}.h-green{background:var(--hue-green)}.h-teal{background:var(--hue-teal)}.h-blue{background:var(--hue-blue)}.h-violet{background:var(--hue-violet)}.h-pink{background:var(--hue-pink)}
.ph-n{margin:0;color:var(--ink);font:400 14px/20px var(--body)}.ph-n .num{font-weight:600}
.vrule{height:3px;margin:20px 0 10px;border:0;background:var(--verdict)}
.prov{margin:0;color:var(--ink-muted);font:400 12px/18px var(--mono)}
section{margin-top:64px}section.hero{margin-top:0}
.today-grid{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1.15fr);gap:40px;align-items:start;margin-top:24px}
.tells{margin:0;padding:0;list-style:none;counter-reset:tell}
.tells li{display:grid;grid-template-columns:28px minmax(0,1fr);gap:0 8px;padding:10px 0;border-top:1px solid var(--line);counter-increment:tell;font:400 14px/20px var(--body)}
.tells li::before{content:counter(tell);color:var(--ink-muted);font:600 12px/20px var(--mono)}
.tells b{display:block;font-size:15px}.tells .n{color:var(--ink-muted);font-family:var(--mono);font-size:12px;font-weight:400}
.tells span{grid-column:2;color:var(--ink-muted)}
.shots{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px;margin:0}
.shots figcaption{grid-column:1/-1;color:var(--ink-muted);font:400 14px/20px var(--body)}
.scroll{overflow-x:auto;margin-top:24px}
.ledger{width:100%;border-collapse:collapse;font:400 14px/20px var(--body)}
.ledger caption{padding-bottom:8px;color:var(--ink);font:400 14px/20px var(--body);text-align:left}
.ledger th,.ledger td{padding:6px 12px 6px 0;border-top:1px solid var(--line);text-align:left;vertical-align:top}
.ledger thead th{border-top:0;color:var(--ink-muted);font:600 12px/16px var(--mono);letter-spacing:.08em;text-transform:uppercase}
.ledger tbody th{font-weight:400}.ledger tbody th.mono,.tokens td.mono,.nw{white-space:nowrap}.ledger .r{text-align:right}.contrast .where{width:99%}.contrast .aa{padding-left:12px}.census{max-width:680px}.census td,.census thead th{width:20%}
.ledger .mono{font-size:13px}
.sw{display:inline-block;width:14px;height:14px;margin-right:6px;border:1px solid var(--line-strong);vertical-align:-2px}
.concept .vl{margin-top:24px;border:1px solid var(--line-strong)}
.c-spec{display:grid;grid-template-columns:minmax(0,.8fr) minmax(0,1.2fr);gap:40px;margin-top:28px}.c-spec .scroll{margin-top:0}
.rules{margin:0;padding-left:20px;font:400 14px/20px var(--body)}.rules li{padding:3px 0}
.shapes{display:flex;flex-wrap:wrap;gap:16px}
.shape{display:grid;gap:2px;color:var(--ink-muted);font:400 12px/16px var(--body)}
.shape i{display:block;width:64px;height:40px;margin-bottom:4px;border:2px solid var(--ink)}
.picktag{display:inline-block;margin-left:6px;padding:1px 6px;border:1px solid var(--verdict);color:var(--verdict);font:600 11px/16px var(--mono);letter-spacing:.06em;text-transform:uppercase;white-space:nowrap}
.compare td,.compare th{width:25%}.compare .pick{background:var(--verdict-soft);color:var(--ink);padding-left:10px}
.compare thead th{vertical-align:baseline}.compare thead .pick{border-top:3px solid var(--verdict);color:var(--ink)}
.cmp-stack{display:none;margin:24px 0 0;font:400 14px/20px var(--body)}.cmp-stack>div{padding:10px 0;border-top:1px solid var(--line)}.cmp-stack dt{margin-bottom:6px;color:var(--ink-muted);font:600 12px/16px var(--mono);letter-spacing:.08em;text-transform:uppercase}
.cmp-stack dd{display:grid;grid-template-columns:96px minmax(0,1fr);gap:8px;margin:0;padding:3px 6px}.cmp-stack dd b{font-weight:600}.cmp-stack .pick{background:var(--verdict-soft)}
.takes{max-width:68ch;margin:16px 0 0;padding-left:20px;font-size:15px;line-height:24px}
@media (max-width:900px){body{font-size:16px}main{padding:0 16px 64px}.hero{margin:0 -16px;padding:16px 16px 14px}.hero-grid,.today-grid,.c-spec{grid-template-columns:minmax(0,1fr);gap:16px}
.verdict{font-size:25px}.hero-grid>div{display:contents}.verdict{order:1}.pair{order:2}.hero .note{order:3;margin:0}.pair{grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;max-width:340px}.ph{gap:5px}.ph-n{font-size:12px;line-height:16px}.vrule{margin:12px 0 8px}.eyebrow{margin-bottom:8px}
section{margin-top:48px}.ledger{min-width:560px}.census,.tokens{min-width:0}.tokens th,.tokens td{padding-right:8px}.tokens .mono{font-size:12px}.ledger caption{width:calc(100vw - 32px)}.hero .eyebrow{font-size:11px;letter-spacing:.06em}.contrast th,.contrast td{padding-right:8px;font-size:12px}.contrast .aa{padding-left:4px}.cmp-wide{display:none}.cmp-stack{display:block}h2{font-size:23px;line-height:28px}}
@media print{body{background:#fff}.hero{background:none}section{break-before:page}section.hero{break-before:auto}.scroll{overflow:visible}}`;

const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="color-scheme" content="light dark">
<title>Commander visual language: three concepts</title>
<style>${FONTS}${PAGE_CSS}${SURFACE_CSS}</style></head>
<body><main>
<section id="hero" class="hero"><p class="eyebrow">Commander · visual language · <span class="nw">December 5, 2026</span></p>
<div class="hero-grid"><div><h1 class="verdict">Today amber shares the screen with red, violet and teal. Quiet the rest and <em>amber is the only loud thing left</em>.</h1>
<p class="note">Both phones show the same moment: a blocker, then a question. Today the blocker is a red card, the question is an orange gradient, and the question is said again in an amber banner, all over a tinted wallpaper. In Strata the blocker is a word on a neutral card and the question is the one amber thing on the screen. Three languages follow; each is a complete token set, light and dark, on the same four surfaces.</p></div>
<figure class="pair">${phone("today", "Today · Glass", "Today's Commander on a phone: a red blocker card, an orange question card and an amber banner over a violet, teal and pink wallpaper, with a violet send button.")}${phone("pick", "The pick · Strata", "The same conversation in Strata: sandstone surfaces, a red Blocked label on a neutral card, and one flat amber card for the question.")}</figure></div>
<hr class="vrule"><p class="prov">Left: headless capture of production code at edf362f15b with fixture data. Right: this page's own markup under the Strata tokens; it draws the thread and not today's tabs and header buttons. Strips: every pixel of each 390×844 screen, counted as colour at OKLCH chroma ${CHROMA} or more.</p></section>

<section id="today"><p class="eyebrow">Today</p><h2>What today's look spends colour and shape on</h2>
<p class="lede">Glass was a fair pick in October and it is consistent with itself. Its trouble is that every one of its moves is the current default of a generated interface, and together they use up the two channels Commander needs for meaning: colour and shape. The full critique, with file and line for each, is in the markdown beside this page.</p>
<div class="today-grid"><ol class="tells">${TELLS.map(([tell, count, instead]) => `<li><b>${tell} <span class="n">${count}</span></b><span>${instead}</span></li>`).join("")}</ol>
<figure class="shots">${picture("conversations-list", "Today's conversation list on a phone: frosted rows, a row with an amber outline and left bar, pill counts.")}${picture("launch-form", "Today's New session sheet on a phone: a serif title, pill fields and two violet gradient buttons.")}${picture("pairing-step-1", "Today's Pair a machine dialog on a phone: a frosted sheet with a pill field and a gradient button.")}
<figcaption>The list, the New session sheet and the pairing dialog today, on a phone. The conversation is the left phone above.</figcaption></figure></div>
<div class="scroll"><table class="ledger census"><caption>The count behind the two strips: share of each screen's pixels, in percent. A pixel is colour when its OKLCH chroma is ${CHROMA} or more; a tinted grey is under that. Amber includes orange. The coloured fringe of anti-aliased text adds about one point, spread over red, blue and pink, to every column.</caption>
<thead><tr><th scope="col">Hue</th>${SCREENS.map(([, , label]) => `<th scope="col" class="r">${label}</th>`).join("")}</tr></thead><tbody>${censusRows}</tbody></table></div></section>

${CONCEPTS.map(section).join("\n")}

<section id="compare"><p class="eyebrow">Comparison</p><h2>Pick C · Strata, and what it takes from the others</h2>
<p class="lede">Strata is the only one of the three that is both quiet enough for a tool that is open all day and plainly Petrastella: sandstone is the house paper, and the teal is already in the brand mark. It is also the cheapest to reach from today, because it changes values and deletes effects and adds no new component. Paper is the rigorous runner-up and the better choice if Commander should read as a ledger. Blueprint is the identity statement, and it is the one to revisit for a marketing page or a launch screen, not for the working rail.</p>
<div class="scroll cmp-wide">${compareTable}</div>${compareStack}
<h3>What Strata should take from the others, and keep from today</h3>
<ul class="takes"><li>From Paper: a state is a word with a dot, never a bar or an outline; lists of facts are ruled and not boxed.</li><li>From Blueprint: state dots that differ in shape as well as colour, and hatching for a machine that is offline.</li><li>From today: the provider marks, the crown, the density of the rail, and amber as the one attention colour.</li></ul>
<p class="note">Limits: these are static drawings of four surfaces. Hover, focus order, motion and forced colours were not drawn. Contrast is computed from the token values; a browser's own text rendering was checked by the visual-QA run recorded in the brief.</p></section>
</main></body></html>
`;
writeFileSync(join(here, "2026-12-05-visual-language-concepts.html"), html);

// ---------------------------------------------------------------- contrast.md
const mdTable = (rows) => `| Foreground on background | Where | Needs | Light | Dark | AA |\n| --- | --- | ---: | ---: | ---: | --- |\n${rows.map((row) => `| \`${kebab(row.fg)}\` on \`${kebab(row.bg)}\` | ${row.where} | ${row.min} | ${fmt(row.light)} | ${fmt(row.dark)} | pass |`).join("\n")}`;
writeFileSync(join(here, "2026-12-05-visual-language-contrast.md"), `# Commander visual language: contrast, every pair, both themes

Generated by \`2026-12-05-visual-language-concepts.render.mjs\`; edit the script, not this file. Ratios are WCAG 2.x relative-luminance contrast, computed from the token values in the script. Text needs 4.5:1; a mark that carries meaning without text (a dot, a control's outline, a focus ring) needs 3:1. The script stops with an error if any pair is under its bar, so every row here passes.

\`mark\` is the colour of the background's own pattern (Blueprint's grid lines, Strata's darker band). It is checked as a background because text can sit on it. \`line\` is decorative and carries no meaning alone, so it is not a pair.

${CONCEPTS.map((concept, index) => `## ${concept.eyebrow}

${measured[index].length} pairs in each theme. Lowest text pair: ${SCHEMES.map((scheme) => { const row = lowest(measured[index], scheme, 4.5); return `${fmt(row[scheme])}:1 in ${scheme} (\`${kebab(row.fg)}\` on \`${kebab(row.bg)}\`)`; }).join("; ")}. Lowest mark: ${SCHEMES.map((scheme) => { const row = lowest(measured[index], scheme, 3); return `${fmt(row[scheme])}:1 in ${scheme} (\`${kebab(row.fg)}\` on \`${kebab(row.bg)}\`)`; }).join("; ")}.

${mdTable(measured[index])}

| Role | Light | Dark |
| --- | --- | --- |
${ROLES.map(([role]) => `| \`${kebab(role)}\` | ${concept.light[role]} | ${concept.dark[role]} |`).join("\n")}
`).join("\n")}`);
console.log(JSON.stringify({ census, lowest: CONCEPTS.map((concept, index) => [concept.name, worst(index, "light"), worst(index, "dark")]), bytes: html.length }, null, 1));
