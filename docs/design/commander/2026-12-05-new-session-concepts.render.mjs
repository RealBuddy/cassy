#!/usr/bin/env node
// Renders 2026-12-05-new-session-concepts.html: one dataset, three sheet renderers
// (Plan rows, Steps, Side by side), eight moments each. No dependencies, no script
// in the output. Run from anywhere: node docs/design/commander/2026-12-05-new-session-concepts.render.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../..");
const read = (path) => readFileSync(join(root, path));
const tokens = read("hub-web/public/cassy-tokens.css").toString();
const face = (family, weights, file) => `@font-face{font-family:${family};font-style:normal;font-weight:${weights};font-display:swap;src:url("data:font/woff2;base64,${read(`hub-web/src/fonts/${file}`).toString("base64")}") format("woff2")}`;
const brand = `data:image/svg+xml;base64,${read("hub-web/public/favicon.svg").toString("base64")}`;
const capture = (scheme) => `data:image/png;base64,${readFileSync(join(here, `2026-12-05-new-session/today/today-form-empty-phone-${scheme}.png`)).toString("base64")}`;
const esc = (text) => String(text).replace(/&/g, "&amp;").replace(/</g, "&lt;");

// Marks copied from hub-web/src/provider-mark.ts.
const ray = (angle, length) => {
  const r = (angle * Math.PI) / 180;
  return `<path d="M12 12L${(12 + Math.cos(r) * length).toFixed(2)} ${(12 + Math.sin(r) * length).toFixed(2)}"/>`;
};
const MARKS = {
  claude: `<g stroke="#D97757" stroke-width="2.3" stroke-linecap="round">${[0, 30, 60, 90, 120, 150, 180, 210, 240, 270, 300, 330].map((angle, index) => ray(angle - 90, index % 2 ? 7.4 : 10)).join("")}</g>`,
  codex: `<g fill="none" stroke="currentColor" stroke-width="1.6">${[0, 60, 120, 180, 240, 300].map((angle) => `<rect x="9" y="2.6" width="6" height="12.4" rx="3" transform="rotate(${angle} 12 12)"/>`).join("")}</g>`,
  grok: `<g fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M17.6 6.9A8 8 0 1 0 18.9 15"/><path d="M4.5 20.5L20.5 3.5"/></g>`,
};
const mark = (cli) => `<svg class="pm" viewBox="0 0 24 24" aria-hidden="true" focusable="false">${MARKS[cli]}</svg>`;

// ---------------------------------------------------------------- dataset
const MACHINE = "soundwave";
const PROJECTS = ["pulse-card", "gabber-studio", "closure-club", "homeschool-whisper"];
const ACCOUNTS = [
  { name: "support@gabber.studio", tag: "Recommended", line: "77% of 5 h left · 62% of the week left" },
  { name: "daniel@petrastella.io", tag: "Default", line: "36% of 5 h left · 9% of the week left, under the floor" },
  { name: "ops@petrastella.io", line: "96% of 5 h left · 88% of the week left" },
  { name: "billing@petrastella.io", out: true },
];
const base = { project: "pulse-card", account: ACCOUNTS[0].name, accounts: "ready", workers: 3, route: "gateway", gateway: true, step: 3 };
const SCENARIOS = [
  { key: "open", label: "Just opened", note: "Nothing is chosen. The supervisor is the machine's default, with the account it recommends and no workers.", project: null, workers: 0, open: "project", step: 1 },
  { key: "ready", label: "Ready to start", note: "pulse-card is chosen and the operator asked for three workers." },
  { key: "loading", label: "Accounts still loading", note: "The project was picked before soundwave answered with its accounts.", accounts: "loading", workers: 0, step: 2 },
  { key: "signedout", label: "An account is signed out", note: "billing@petrastella.io is signed out on soundwave. It is listed and cannot be picked until it signs in.", workers: 0, open: "supervisor", step: 2 },
  { key: "gateway", label: "Gateway not running", note: "The home gateway is not running on soundwave, so workers go direct. Start still works.", gateway: false, route: "direct" },
  { key: "refaccount", label: "Refused: the account", note: "Start was pressed and soundwave answered that support@gabber.studio is signed out now.", refusal: "account", step: 2 },
  { key: "refmachine", label: "Refused: the machine", note: "Start was pressed and soundwave could not start the session. Nothing was started.", refusal: "machine" },
  { key: "starting", label: "Starting", note: "Start was pressed twelve seconds ago. The sheet can be closed.", starting: true },
].map((scenario) => ({ ...base, ...scenario }));

// ---------------------------------------------------------------- shared pieces
const btn = (label, cls = "") => `<span class="btn${cls ? ` ${cls}` : ""}">${esc(label)}</span>`;
const radio = (on) => `<i class="rd${on ? " on" : ""}" aria-hidden="true"></i>`;
const acts = (...buttons) => `<p class="acts">${buttons.join("")}</p>`;
const note = (text, ...buttons) => `<div class="note"><p>${text}</p>${acts(...buttons)}</div>`;
const ACCOUNT_REFUSED = `<b>support@gabber.studio is signed out on ${MACHINE}.</b> Sign it in, or use another account.`;
const refusedButtons = () => [btn("Sign in to support@gabber.studio"), btn("Use ops@petrastella.io")];
const signedOut = (s, account) => Boolean(account.out) || (s.refusal === "account" && account.name === s.account);
const workersWord = (count) => count ? `${count} ${count === 1 ? "worker" : "workers"}` : "No workers";

function head(s) {
  const machine = s.refusal === "machine"
    ? `<div class="mline warn"><p><i class="mdot" role="img" aria-label="needs attention"></i><span><b>${MACHINE}</b> could not start the session. Nothing was started.</span></p>${acts(btn(`Check ${MACHINE}`))}</div>`
    : `<p class="mline"><i class="mdot on" role="img" aria-label="online"></i><b>${MACHINE}</b>${s.starting ? "" : `<span class="lnk">Change</span>`}</p>`;
  return `<header class="ns-head"><strong class="ns-title">New session</strong><span class="ns-x" role="img" aria-label="Close">×</span></header>${machine}`;
}

const projectRows = (s) => PROJECTS.filter((name) => !s.starting || name === s.project).map((name) => `<div class="opt${name === s.project && !s.starting ? " on" : ""}">${s.starting ? "" : radio(name === s.project)}<span class="opt-t"><span class="opt-n">${name}</span><span class="opt-m mono">~/Petrastella/${name}</span></span></div>`).join("");
const projectChooser = (s) => s.starting ? `<div class="opts">${projectRows(s)}</div>`
  : `<p class="search" role="img" aria-label="Filter field"><svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M10.5 10.5L14 14" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>Filter projects</p>
<div class="opts" role="group" aria-label="Projects">${projectRows(s)}</div>
<p class="aside"><span><b>cassy</b> is already running.</span>${btn("Open cassy", "quiet")}</p>
<p class="aside"><span>Not in the list?</span>${btn("Browse folders", "quiet")}</p>`;

const cliChoice = (s) => s.starting ? "" : `<div class="seg" role="group" aria-label="Supervisor">${[["claude", "Claude"], ["codex", "Codex"], ["grok", "Grok"]].map(([id, label]) => `<span class="seg-o${id === "claude" ? " on" : ""}">${mark(id)}${label}</span>`).join("")}</div>`;
function accountRows(s) {
  if (s.accounts === "loading") return `<div class="opts" role="img" aria-label="Three placeholder rows">${`<div class="opt sk"><i></i><i></i></div>`.repeat(3)}</div><p class="aside"><span>Finding accounts on ${MACHINE}. Starting now uses its default account.</span></p>`;
  return `<div class="opts" role="group" aria-label="Accounts">${ACCOUNTS.filter((account) => !s.starting || account.name === s.account).map((account) => {
    if (signedOut(s, account)) return `<div class="opt out"><span class="opt-t"><span class="opt-n">${account.name}</span><span class="opt-m">Signed out on ${MACHINE}</span></span>${btn("Sign in", "quiet")}</div>`;
    const on = account.name === s.account && s.refusal !== "account" && !s.starting;
    return `<div class="opt${on ? " on" : ""}">${s.starting ? "" : radio(on)}<span class="opt-t"><span class="opt-n">${s.starting ? "Claude · " : ""}${account.name}${account.tag && !s.starting ? `<span class="tag">${account.tag}</span>` : ""}</span><span class="opt-m">${account.line}</span></span></div>`;
  }).join("")}</div>`;
}
const stepper = (count) => `<span class="stepper" role="group" aria-label="Workers: ${count}"><span class="st-b${count ? "" : " off"}" aria-hidden="true">−</span><span class="st-n">${count}</span><span class="st-b" aria-hidden="true">+</span></span>`;
/** The route as one sentence with its one action; shown only when there are workers to route. */
function routeLine(s) {
  if (!s.workers) return `<span>The supervisor works alone.</span>`;
  if (!s.gateway) return `<span>Direct. The home gateway is not running on ${MACHINE}.</span>${s.starting ? "" : btn("Start the gateway", "quiet")}`;
  return s.route === "gateway" ? `<span>Through the home gateway.</span>${s.starting ? "" : `<span class="lnk">Use direct</span>`}` : `<span>Direct.</span>${s.starting ? "" : `<span class="lnk">Use the home gateway</span>`}`;
}
/** The route as two options, for the concepts that keep it as a visible choice. */
function routeOptions(s) {
  const gateway = s.gateway
    ? `<div class="opt${s.route === "gateway" ? " on" : ""}">${radio(s.route === "gateway")}<span class="opt-t"><span class="opt-n">Home gateway</span><span class="opt-m">Claude workers go through it. The rest stay direct.</span></span></div>`
    : `<div class="opt out"><span class="opt-t"><span class="opt-n">Home gateway</span><span class="opt-m">Not running</span></span>${btn("Start the gateway", "quiet")}</div>`;
  return `<div class="opts" role="group" aria-label="Workers' model traffic">${gateway}<div class="opt${s.route === "direct" ? " on" : ""}">${radio(s.route === "direct")}<span class="opt-t"><span class="opt-n">Direct</span><span class="opt-m">Every worker uses its own account.</span></span></div></div>`;
}
function foot(s, buttons = [btn("Cancel"), btn("Start", "primary")]) {
  if (s.starting) return `<footer class="ns-foot going"><p class="prog"><span>Starting <b>${s.project}</b> on ${MACHINE}</span><span class="secs">12 s</span></p><p class="sub">You can close this. It keeps starting and shows up in your conversations.</p>${acts(btn("Close"))}</footer>`;
  return `<footer class="ns-foot">${acts(...buttons)}</footer>`;
}
const sheet = (concept, s, body, cls = "") => `<article class="ns ${concept.key}${cls ? ` ${cls}` : ""}" aria-label="${concept.name}: ${s.label}">${body}</article>`;

// ---------------------------------------------------------------- A: Plan rows
function planRows(s, concept, cls) {
  const row = (key, label, value, meta, control, extra = "") => `<section class="pr${s.open === key ? " open" : ""}"><div class="pr-h${value ? "" : " bare"}"><div class="pr-t"><span class="k">${label}</span>${value ? `<span class="v">${value}</span>` : ""}${meta ? `<span class="m">${meta}</span>` : ""}</div>${s.starting ? "" : control}</div>${extra}</section>`;
  const change = `<span class="lnk">Change</span>`;
  const project = s.open === "project"
    ? row("project", "Project", "", "", "", projectChooser(s))
    : row("project", "Project", s.project, `<span class="mono">~/Petrastella/${s.project}</span>`, change);
  const account = ACCOUNTS.find((item) => item.name === s.account);
  const supervisor = s.accounts === "loading" ? row("supervisor", "Supervisor", `${mark("claude")}Claude`, `Finding accounts on ${MACHINE}. Starting now uses its default account.`, change)
    : s.refusal === "account" ? row("supervisor", "Supervisor", `${mark("claude")}Claude`, "", change, note(ACCOUNT_REFUSED, ...refusedButtons()))
    : s.open === "supervisor" ? row("supervisor", "Supervisor", `${mark("claude")}Claude · ${s.account}`, "", `<span class="lnk">Done</span>`, cliChoice(s) + accountRows(s))
    : row("supervisor", "Supervisor", `${mark("claude")}Claude · ${s.account}`, account.line, change);
  const workers = row("workers", "Workers", workersWord(s.workers), "", stepper(s.workers), `<p class="route pr-route">${routeLine(s)}</p>`);
  return sheet(concept, s, `${head(s)}<div class="plan">${project}${supervisor}${workers}</div>${foot(s)}`, cls);
}

// ---------------------------------------------------------------- B: Steps
function steps(s, concept) {
  const answers = [s.project ?? "", "Claude", workersWord(s.workers)];
  const rail = `<ol class="rail">${["Project", "Supervisor", "Workers"].map((label, index) => {
    const number = index + 1;
    const current = number === s.step && !s.starting;
    // Start was pressed before a refusal, so every other step already holds an answer. While starting, the
    // summary below carries the answers and the rail only shows that all three are done.
    const done = !current && (s.starting || number < s.step || Boolean(s.refusal));
    const warn = number === 2 && s.refusal === "account";
    return `<li class="${done ? "done" : ""}${warn ? " warn" : ""}"${current ? ` aria-current="step"` : ""}><span class="n">${number}</span><span class="rail-t"><span class="k">${label}</span>${done && !s.starting ? `<span class="a">${answers[index]}</span>` : ""}</span></li>`;
  }).join("")}</ol>`;
  const body = s.starting ? `<dl class="recap"><div><dt>Project</dt><dd>${s.project}</dd></div><div><dt>Supervisor</dt><dd>Claude · ${s.account}</dd></div><div><dt>Workers</dt><dd>${s.workers}, through the home gateway</dd></div></dl>`
    : s.step === 1 ? `<p class="q">Which project?</p>${projectChooser(s)}`
    : s.step === 2 ? `<p class="q">Who supervises it?</p>${cliChoice(s)}${s.refusal === "account" ? note(ACCOUNT_REFUSED, ...refusedButtons()) : ""}${accountRows(s)}`
    : `<p class="q">How many workers?</p><p class="count-row"><span>${workersWord(s.workers)}</span>${stepper(s.workers)}</p>${s.workers ? `<p class="k sub-k">Their model traffic</p>${routeOptions(s)}` : ""}`;
  const buttons = s.step === 1 ? [btn("Cancel"), btn("Next", "primary")] : s.step === 2 && !s.refusal ? [btn("Back"), btn("Next", "primary")] : [btn("Back"), btn("Start", "primary")];
  return sheet(concept, s, `${head(s)}${rail}<div class="step">${body}</div>${foot(s, buttons)}`);
}

// ---------------------------------------------------------------- C: Side by side
function side(s, concept) {
  const account = s.refusal === "account" ? note(ACCOUNT_REFUSED, ...refusedButtons()) : "";
  return sheet(concept, s, `${head(s)}<div class="sbs"><div class="col"><p class="k">Project</p>${projectChooser(s)}</div>
<div class="col"><p class="k">Supervisor</p>${cliChoice(s)}${account}${accountRows(s)}<p class="k sub-k">Workers</p><p class="count-row"><span>${workersWord(s.workers)}</span>${s.starting ? "" : stepper(s.workers)}</p><p class="route">${routeLine(s)}</p></div></div>${foot(s)}`);
}

// ---------------------------------------------------------------- page
const CONCEPTS = [
  { key: "plan", name: "Plan rows", eyebrow: "Concept A · Plan rows", title: "The sheet is the plan", render: planRows, pick: true,
    lede: "Three rows state the session: the project, who supervises it, and how many workers. Each row is one line with a Change button that opens it in place, one at a time. The supervisor, its account and the worker count arrive filled in, so the usual path is to pick a project and press Start. A refusal turns its own row amber and brings its button.", presses: 2 },
  { key: "steps", name: "Steps", eyebrow: "Concept B · Steps", title: "One question per screen", render: steps,
    lede: "The same three decisions, asked one at a time: project, supervisor and account, then workers. A rail at the top holds the answers so far. The last step's button is Start. A refusal returns to the step it belongs to. It is the natural phone pattern and costs two extra presses of Next on every start.", presses: 4 },
  { key: "side", name: "Side by side", eyebrow: "Concept C · Side by side", title: "Today's layout, repaired", render: side,
    lede: "The structure the sheet has today, with its faults removed: projects on the left, a settings column on the right in the order it is read, and one Start. Everything is visible at once on a desktop. On a phone the two columns become one long column, which is where today's sheet is weakest.", presses: 2 },
];

// Measured headless from this page at 390x844 (the phone form of each sheet); re-measure after a CSS change.
// `first` is px from the top of the sheet to the first project row in "Just opened"; `open` and `ready` are
// the sheet heights in those two moments.
const MEASURED = { plan: { first: 191, open: 758, ready: 466 }, steps: { first: 254, open: 637, ready: 548 }, side: { first: 191, open: 1021, ready: 1042 } };
const TODAY_FIRST = 465;
const COMPARE = [
  ["Presses on the usual path, from open to started", "2: a project, then Start", "4: a project, Next, Next, Start", "2: a project, then Start"],
  ["Where the first project sits on a phone (today: 465 px down)", "{plan.first} px", "{steps.first} px", "{side.first} px"],
  ["Sheet length on a phone, just opened (today: 1,776 px, more than two screens)", "{plan.open} px", "{steps.open} px", "{side.open} px"],
  ["Sheet length on a phone, ready to start", "{plan.ready} px", "{steps.ready} px", "{side.ready} px"],
  ["How often the plan is stated (today: 3 times)", "Once: the rows are the plan", "Once, in the rail, a word per step", "Once: the chosen rows"],
  ["Where a refused account shows (today: a different sheet)", "On the Supervisor row, with its two buttons", "Back on step 2, marked in the rail", "Above the account list"],
  ["Where a machine problem shows", "The machine line", "The machine line", "The machine line"],
  ["Changing the account", "Change opens the row in place", "Back to step 2", "Always on screen"],
  ["Same layout on phone and desktop", "Yes", "Yes", "No: two columns become one long one"],
  ["What Commander has to build", "Rows that open one at a time", "Step state, a rail, Back and Next", "A restyle of today's form"],
  ["Weakest point", "The account list is one press away", "Two extra presses on every start, and the whole plan is never on one screen", "The longest sheet on a phone, and a fourth of it is settings most starts never touch"],
];

function page() {
  const fill = (text) => text.replace(/\{(\w+)\.(\w+)\}/g, (_, concept, value) => MEASURED[concept][value].toLocaleString("en-US"));
  const opened = SCENARIOS[0];
  const pct = (px) => `${((px / 844) * 100).toFixed(2)}%`;
  const sections = CONCEPTS.map((concept, index) => `<section class="sec${concept.pick ? " pick" : ""}" id="${concept.key}" aria-labelledby="${concept.key}-h">
<p class="eyebrow">${String(index + 1).padStart(2, "0")} / 04 · ${concept.eyebrow}</p><h2 id="${concept.key}-h">${concept.title}${concept.pick ? ` <span class="picktag">The pick</span>` : ""}</h2><p class="lede">${concept.lede}</p>
<p class="facts"><span class="eyebrow">On a phone</span><span><b>${MEASURED[concept.key].first} px</b> to the first project</span><span><b>${MEASURED[concept.key].open.toLocaleString("en-US")} px</b> long when it opens</span><span><b>${concept.presses}</b> presses to start</span></p>
<div class="multiples m-${concept.key}">${SCENARIOS.map((scenario, n) => `<figure class="panel" data-concept="${concept.key}" data-scenario="${scenario.key}"><figcaption><span class="num">${n + 1}</span> ${scenario.label}<small>${esc(scenario.note)}</small></figcaption>${concept.render(scenario, concept)}</figure>`).join("")}</div></section>`).join("\n");
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Commander New session: three concepts</title>
<style>
${face("Inter", "100 900", "Inter-latin-wght.woff2")}
${face('"JetBrains Mono"', "100 800", "JetBrainsMono-latin-wght.woff2")}
${tokens}
${CSS}
</style>
</head>
<body>
<main class="page">
<header class="hero">
<p class="lockup"><img src="${brand}" alt="" width="24" height="24"><span class="wordmark">Cassy</span><span class="eyebrow">Commander · New session · three concepts · Dec 5, 2026</span></p>
<h1>A new session is one choice and two defaults. Make the sheet <em>the plan, not a form</em>.</h1>
<div class="pair">
<figure class="shot was"><figcaption><span class="eyebrow">Was · today</span></figcaption>
<div class="phone-wrap"><i class="bar" style="height:${pct(TODAY_FIRST)}"></i><div class="phone"><picture><source media="(prefers-color-scheme: dark)" srcset="${capture("dark")}"><img src="${capture("light")}" width="390" height="844" alt="Today's New session sheet on a phone, just opened. A machine picker, a three-part summary, the Project label, two tabs and a filter come before the first project."></picture></div></div>
<p class="count"><b>${TODAY_FIRST} px</b> before the first project</p></figure>
<figure class="shot now"><figcaption><span class="eyebrow verdict">Now · Plan rows</span></figcaption>
<div class="phone-wrap"><i class="bar" style="height:${pct(MEASURED.plan.first)}"></i><div class="phone"><div class="zoom">${planRows(opened, CONCEPTS[0], "full")}</div></div></div>
<p class="count"><b>${MEASURED.plan.first} px</b> before the first project</p></figure>
<aside class="hero-note"><p class="eyebrow">Same phone, same moment</p><p>The sheet has just opened on a 390 by 844 screen. The bar beside each phone runs from the top to the first project in the list. Today that row is a running project; the first one that can be chosen is another 100 px down.</p><p>Today the form restates the plan three times and runs 1,776 px, more than two screens. A refusal swaps it for a smaller sheet that tells the operator to run a command.</p><p>In Plan rows the project is the only question. The rest is filled in, and a problem shows on the row it belongs to, with a button. Three of those buttons need the hub to do something new; <a href="#compare">the comparison</a> says which.</p><p class="prov">Today is a headless capture of the production sheet at <span class="mono">ecfc0f1e77</span> with fixture data. <a href="2026-12-05-new-session-critique.md">The critique</a> · <a href="2026-12-05-new-session-states.md">every state</a></p></aside>
</div>
</header>
${sections}
<section class="sec" id="compare" aria-labelledby="compare-h">
<p class="eyebrow">04 / 04 · Comparison</p><h2 id="compare-h">Plan rows is the pick</h2>
<p class="lede">Most starts change nothing but the project. Plan rows is the only concept built on that: it shows the plan first and opens a choice only when asked, and it is the same sheet on a phone and a desktop. All three already share the rules that fix what reads as unprofessional today: no command text, never more than one violet button on a sheet, a refusal stays on the form beside the choice it belongs to, workers are a stepper, and the plan is stated once.</p>
<table class="ledger"><thead><tr><th scope="col">Question</th><th scope="col" class="pickcol">A · Plan rows</th><th scope="col">B · Steps</th><th scope="col">C · Side by side</th></tr></thead>
<tbody>${COMPARE.map(([question, a, b, c]) => `<tr><th scope="row">${fill(question)}</th><td data-label="A · Plan rows" class="pickcol">${fill(a)}</td><td data-label="B · Steps">${fill(b)}</td><td data-label="C · Side by side">${fill(c)}</td></tr>`).join("")}</tbody></table>
<p class="lede after">The buttons that replace commands need the hub to do three things it does not do today: start an account's sign-in and hand back the link, start its home gateway, and run its own health check. Until then each button can open the place where that is done. Next step: build Plan rows on the existing sheet's data, then add those three.</p>
<p class="folio"><span>Cassy · Commander New session</span><span>source tree <span class="mono">ecfc0f1e77</span></span><span><a href="2026-12-05-new-session-critique.md">critique</a> · <a href="2026-12-05-new-session-states.md">state inventory</a> · <a href="2026-12-05-new-session-comparison.md">comparison</a></span></p>
</section>
</main>
</body>
</html>
`;
}

const CSS = `
*{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg-root);color:var(--ink);font:var(--weight-regular) 16px/1.5 var(--font-ui)}
body::before{content:"";position:fixed;inset:0;z-index:-1;background:var(--look-aurora);background-size:cover;pointer-events:none}
p,h1,h2,figure,ol,dl,dd{margin:0}
ol{padding:0;list-style:none}
a{color:var(--color-action)}
.mono{font-family:var(--font-mono);font-variant-numeric:tabular-nums}
.eyebrow{font:var(--weight-semibold) 12px/1.4 var(--font-mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-mid)}
.eyebrow.verdict{color:var(--color-verdict)}
.page{max-width:1152px;margin:0 auto;padding:16px;display:flex;flex-direction:column;gap:16px}
.hero{background:var(--look-glass);color:var(--ink);-webkit-backdrop-filter:var(--look-blur);backdrop-filter:var(--look-blur);border-radius:var(--glass-radius);box-shadow:var(--look-shadow-float),inset 0 0 0 1px var(--look-glass-edge);padding:20px 32px 20px}
.lockup{display:flex;align-items:center;gap:8px}
.lockup img{border-radius:6px}
.wordmark{font:var(--weight-medium) 21px/1 var(--font-display)}
.lockup .eyebrow{margin-left:auto;text-align:right}
h1{font:var(--weight-regular) clamp(26px,3.3vw,40px)/1.14 var(--font-display);letter-spacing:-.015em;margin:12px 0 14px;max-width:38ch}
h1 em{color:var(--color-verdict)}
.pair{--s:.6;display:grid;grid-template-columns:auto auto minmax(0,1fr);gap:8px 32px;align-items:start}
.shot figcaption{display:flex;margin:0 0 6px 14px}
.phone-wrap{position:relative;padding-left:14px}
.bar{position:absolute;left:0;top:0;width:6px;border-radius:var(--radius-pill);background:var(--ink-mid)}
.now .bar{background:var(--color-verdict)}
.phone{width:calc(390px*var(--s));height:calc(844px*var(--s));overflow:clip;border-radius:12px;background:var(--bg-raised);box-shadow:0 0 0 1px var(--line-strong)}
.phone img{display:block;width:100%;height:100%;border-radius:12px}
.zoom{zoom:var(--s);width:390px;height:844px;text-rendering:geometricPrecision}
.count{margin:6px 0 0 14px;font-size:13px;line-height:1.2;color:var(--ink-mid)}
.count b{margin-right:2px;color:var(--ink);font:var(--weight-regular) 26px/1.1 var(--font-display);letter-spacing:-.01em}
.now .count b{color:var(--color-verdict)}
.hero-note{display:flex;flex-direction:column;gap:10px;font-size:14px;line-height:1.45;border-left:1px solid var(--line-subtle);padding-left:24px;max-width:44ch}
.hero-note .prov{font-size:12px;color:var(--ink-mid)}
.sec{background:var(--bg-panel);color:var(--ink);border-radius:var(--glass-radius);box-shadow:var(--lift);padding:24px}
.sec.pick{box-shadow:var(--lift),inset 0 3px 0 var(--color-verdict)}
.sec h2{font:var(--weight-semibold) 22px/1.25 var(--font-ui);letter-spacing:-.01em;margin:4px 0 6px}
.lede{max-width:72ch;margin-bottom:12px}
.picktag{display:inline-block;margin-left:8px;padding:2px 10px;border-radius:var(--radius-pill);background:var(--bg-active);box-shadow:inset 0 0 0 1px var(--color-verdict);color:var(--color-verdict);font:var(--weight-semibold) 12px/1.5 var(--font-mono);letter-spacing:.08em;text-transform:uppercase;vertical-align:middle}
.facts{display:flex;flex-wrap:wrap;align-items:baseline;gap:4px 28px;margin-bottom:22px;font-size:13px;color:var(--ink-mid)}
.facts b{margin-right:4px;color:var(--ink);font:var(--weight-regular) 24px/1.1 var(--font-display);letter-spacing:-.01em}
.pick .facts b{color:var(--color-verdict)}
#compare .lede{margin-bottom:20px}
.lede.after{margin:20px 0 0}
.multiples{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:28px 24px;align-items:start}
.m-side{grid-template-columns:minmax(0,1fr)}
.panel{display:flex;flex-direction:column;gap:8px;min-width:0}
.panel figcaption{font:var(--weight-semibold) 13px/1.4 var(--font-ui);color:var(--ink)}
.panel figcaption .num{font-family:var(--font-mono);color:var(--ink-mid);margin-right:4px}
.panel figcaption small{display:block;font:var(--weight-regular) 12px/1.4 var(--font-ui);color:var(--ink-mid);min-height:34px}
.m-side .panel figcaption small{min-height:0}

.ns{container:ns/inline-size;display:flex;flex-direction:column;width:100%;max-width:520px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-sheet);background:var(--bg-raised);color:var(--ink);box-shadow:var(--lift);font:var(--weight-regular) var(--fs-base)/var(--line-ui) var(--font-ui);text-align:left}
.ns.side{max-width:880px}
.ns.steps{min-height:548px}
.ns.full{max-width:none;height:100%;border:0;border-radius:0;box-shadow:none}
.ns-head{display:flex;align-items:center;justify-content:space-between;padding:14px 12px 0 20px}
.ns-title{font:var(--weight-medium) var(--fs-lg)/1.2 var(--font-display)}
.ns-x{display:inline-flex;align-items:center;justify-content:center;width:40px;height:40px;border-radius:var(--radius-pill);color:var(--ink);font-size:22px;line-height:1}
.mline{display:flex;flex-wrap:wrap;align-items:center;gap:0 8px;margin:0 8px;padding:0 12px 10px;border-bottom:var(--line-width) solid var(--line-subtle);color:var(--ink-mid);font-size:var(--fs-meta)}
.mline b{color:var(--ink);font-weight:var(--weight-semibold)}
.mline .lnk{margin-left:auto}
.mline.warn{display:block;margin:0 12px 4px;padding:10px 12px;border:calc(var(--line-width)*2) solid var(--state-warn);border-radius:var(--radius-control);color:var(--ink)}
.mline.warn p{display:flex;align-items:flex-start;gap:8px}
.mline.warn .mdot{margin-top:.45em;background:var(--state-warn)}
.mdot{flex:none;width:8px;height:8px;border-radius:var(--radius-pill);background:var(--state-ok)}
.lnk{color:var(--color-action);font:var(--weight-medium) var(--fs-meta)/1.4 var(--font-ui);white-space:nowrap}
.k{display:block;color:var(--ink-mid);font:var(--weight-semibold) var(--fs-xs)/1.4 var(--font-ui);letter-spacing:var(--tracking-label);text-transform:uppercase}
.btn{display:inline-flex;align-items:center;justify-content:center;min-height:var(--button-height);padding:0 16px;border:var(--line-width) solid var(--line-strong);border-radius:var(--radius-pill);background:var(--bg-panel);color:var(--ink);font:var(--weight-medium) var(--fs-base)/1.2 var(--font-ui);text-align:center}
.btn.quiet{min-height:var(--pill-action-height);padding:0 12px;font-size:var(--fs-meta);white-space:nowrap}
/* The violet gradient and its white label are glass.css:425, Commander's one primary. */
.btn.primary{min-width:7rem;border-color:var(--color-transparent);background:var(--accent) var(--look-send);color:#FFFFFF;box-shadow:var(--look-send-glow)}
.acts{display:flex;flex-wrap:wrap;gap:8px}
.note{margin:0 12px 10px;padding:10px 12px;border:calc(var(--line-width)*2) solid var(--state-warn);border-radius:var(--radius-control);color:var(--ink);font-size:var(--fs-meta)}
.note b{font-weight:var(--weight-semibold)}
.note .acts,.mline .acts{margin-top:8px}
.note .btn,.mline .btn{min-height:var(--pill-action-height);padding:0 12px;font-size:var(--fs-meta)}
.note .acts:empty{display:none}

.search{display:flex;align-items:center;gap:8px;min-height:40px;margin:0 12px 6px;padding:0 12px;border:var(--line-width) solid var(--line-strong);border-radius:var(--radius-control);background:var(--bg-panel);color:var(--ink-mid);font-size:var(--fs-base)}
.search svg{flex:none;width:16px;height:16px}
.opts{display:flex;flex-direction:column;gap:2px;margin:0 12px}
.opt{display:flex;align-items:center;gap:12px;min-height:44px;padding:6px 8px;border-radius:var(--radius-control)}
.opt.on{background:var(--bg-active);box-shadow:inset 0 0 0 var(--line-width) var(--color-action)}
.opt-t{display:flex;flex-direction:column;flex:1;min-width:0}
.opt-n{display:flex;flex-wrap:wrap;align-items:center;gap:2px 8px;color:var(--ink);font-weight:var(--weight-medium);overflow-wrap:anywhere}
.opt-m{color:var(--ink-mid);font-size:var(--fs-xs);line-height:1.4;overflow-wrap:anywhere}
.opt.out .opt-n{color:var(--ink-mid);font-weight:var(--weight-regular)}
.opt.out{padding-left:38px}
.opt.sk{flex-direction:column;align-items:flex-start;justify-content:center;gap:6px;padding-left:38px}
.opt.sk i{display:block;width:52%;height:10px;border-radius:var(--radius-pill);background:var(--bg-active)}
.opt.sk i+i{width:34%;height:8px}
.rd{flex:none;width:18px;height:18px;border:var(--line-width) solid var(--ink-mid);border-radius:var(--radius-pill);background:var(--bg-panel)}
.rd.on{border:5px solid var(--color-action)}
.tag{padding:1px 8px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-pill);color:var(--ink-mid);font:var(--weight-medium) var(--fs-xs)/1.4 var(--font-ui)}
.aside{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:4px 12px;min-height:40px;margin:0 12px;padding:4px 8px;color:var(--ink-mid);font-size:var(--fs-meta)}
.aside b{color:var(--ink);font-weight:var(--weight-medium)}
.seg{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:2px;margin:0 12px 8px;padding:2px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-control);background:var(--bg-panel)}
.seg-o{display:flex;align-items:center;justify-content:center;gap:6px;min-height:36px;border-radius:calc(var(--radius-control) - 3px);color:var(--ink-mid);font-weight:var(--weight-medium)}
.seg-o.on{background:var(--bg-active);box-shadow:inset 0 0 0 var(--line-width) var(--color-action);color:var(--ink)}
.pm{flex:none;width:16px;height:16px}
.stepper{flex:none;display:inline-flex;align-items:center;border:var(--line-width) solid var(--line-strong);border-radius:var(--radius-pill);background:var(--bg-panel)}
.st-b{display:inline-flex;align-items:center;justify-content:center;width:40px;height:38px;color:var(--ink);font-size:18px;line-height:1}
.st-b.off{color:var(--ink-mid)}
.st-n{min-width:24px;text-align:center;font:var(--weight-semibold) var(--fs-md)/1 var(--font-mono);font-variant-numeric:tabular-nums}
.route{display:flex;flex-wrap:wrap;align-items:center;gap:4px 10px;color:var(--ink-mid);font-size:var(--fs-meta)}
.ns-foot{margin-top:auto;padding:12px 20px 16px;border-top:var(--line-width) solid var(--line-subtle)}
.ns-foot .acts{justify-content:flex-end}
.ns-foot.going{border-top:var(--rule-hero) solid var(--color-action)}
.prog{display:flex;align-items:baseline;justify-content:space-between;gap:12px;font-size:var(--fs-md)}
.prog b{font-weight:var(--weight-semibold)}
.prog .secs{color:var(--ink-mid);font-size:var(--fs-meta);font-variant-numeric:tabular-nums;white-space:nowrap}
.sub{margin:2px 0 12px;color:var(--ink-mid);font-size:var(--fs-meta)}

.plan{display:flex;flex-direction:column;padding:0 0 8px}
.pr{margin:0 8px;border-bottom:var(--line-width) solid var(--line-subtle)}
.pr:last-child{border-bottom:0}
.pr-h{display:flex;align-items:center;gap:12px;min-height:64px;padding:10px 12px}
.pr-t{display:flex;flex-direction:column;flex:1;min-width:0;gap:1px}
.pr .v{display:flex;flex-wrap:wrap;align-items:center;gap:2px 6px;color:var(--ink);font:var(--weight-semibold) var(--fs-md)/1.35 var(--font-ui);overflow-wrap:anywhere}
.pr-h.bare{min-height:0;padding-bottom:8px}
.pr .m{color:var(--ink-mid);font-size:var(--fs-meta);overflow-wrap:anywhere}
.pr .m .mono{font-size:var(--fs-xs)}
.pr.open{padding-bottom:10px}
.pr .search,.pr .opts,.pr .aside,.pr .seg,.pr .note{margin-inline:4px}
.pr .note{margin-bottom:12px}
.pr-route{margin:-6px 12px 12px}

.rail{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:4px;margin:10px 20px 0}
.rail li{display:flex;align-items:flex-start;gap:8px;min-height:44px;padding-top:8px;border-top:var(--rule-hero) solid var(--line-subtle)}
.rail li.done{border-top-color:var(--ink-mid)}
.rail li[aria-current]{border-top-color:var(--color-action);box-shadow:inset 0 var(--rule-hero) 0 var(--color-action)}
.rail li.warn{border-top-color:var(--state-warn)}
.rail .n{flex:none;color:var(--ink-mid);font:var(--weight-semibold) var(--fs-xs)/1.4 var(--font-mono)}
.rail li[aria-current] .n,.rail li[aria-current] .k{color:var(--ink)}
.rail-t{display:flex;flex-direction:column;min-width:0}
.rail .a{color:var(--ink);font-size:var(--fs-meta);overflow-wrap:anywhere}
.step{display:flex;flex-direction:column;padding:8px 8px 12px}
.q{margin:4px 12px 10px;font:var(--weight-semibold) 17px/1.3 var(--font-ui)}
.count-row{display:flex;align-items:center;justify-content:space-between;gap:12px;min-height:48px;margin:0 12px 4px;padding:0 8px;font:var(--weight-semibold) var(--fs-md)/1.35 var(--font-ui)}
.sub-k{margin:12px 20px 6px}
.recap{display:flex;flex-direction:column;margin:8px 20px}
.recap div{display:grid;grid-template-columns:96px minmax(0,1fr);gap:12px;padding:10px 0;border-bottom:var(--line-width) solid var(--line-subtle)}
.recap dt{color:var(--ink-mid);font-size:var(--fs-meta)}
.recap dd{font-weight:var(--weight-medium);overflow-wrap:anywhere}

.sbs{display:grid;grid-template-columns:minmax(0,1fr);gap:16px;padding:12px 8px 16px}
.sbs .k{margin:0 20px 6px}
.sbs .sub-k{margin-top:14px}
.sbs .route{margin:0 20px}
.sbs .count-row{min-height:44px;margin-bottom:0}
@container ns (min-width:700px){
.sbs{grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:8px}
.sbs .col+.col{border-left:var(--line-width) solid var(--line-subtle);padding-left:8px}
}
@container ns (max-width:480px){
.opt{min-height:48px}
.search,.btn,.seg-o{min-height:44px}
.btn.quiet,.note .btn,.mline .btn{min-height:40px}
.st-b{width:44px;height:44px}
.ns-foot .acts .btn{flex:1}
.ns-foot .acts .btn.primary{flex:2}
.lnk{display:inline-flex;align-items:center;min-height:40px}
.rail{grid-template-columns:minmax(0,.9fr) minmax(0,1.25fr) minmax(0,.9fr);gap:8px}
.rail li{gap:5px}
.recap div{grid-template-columns:minmax(0,1fr);gap:0}
}

.ledger{width:100%;border-collapse:collapse;table-layout:fixed;font-size:14px;line-height:1.45}
.ledger thead th:first-child{width:28%}
.ledger th,.ledger td{padding:10px 12px;text-wrap:pretty;text-align:left;vertical-align:top;border-bottom:var(--line-width) solid var(--line-subtle)}
.ledger thead th{font:var(--weight-semibold) 12px/1.4 var(--font-mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-mid);border-bottom-color:var(--line-strong)}
.ledger tbody th{width:28%;font-weight:var(--weight-medium)}
.ledger tbody tr:last-child>*{border-bottom-color:var(--line-strong)}
.ledger .pickcol{background:var(--bg-active);box-shadow:inset 3px 0 0 var(--color-verdict)}
.ledger thead .pickcol{color:var(--color-verdict)}
.folio{display:flex;flex-wrap:wrap;justify-content:space-between;gap:4px 24px;margin-top:20px;font:var(--weight-regular) 12px/1.5 var(--font-mono);color:var(--ink-mid)}

@media (max-width:53rem){
.page{padding:8px;gap:8px}
.hero{padding:12px 12px 14px}
.lockup .eyebrow{display:none}
h1{margin:8px 0 10px;font-size:25px}
.pair{--s:.4;grid-template-columns:auto auto;justify-content:space-between;gap:10px 8px}
.hero-note{grid-column:1/-1;border-left:0;padding-left:0;border-top:1px solid var(--line-subtle);padding-top:10px;max-width:none}
.count{font-size:12px;margin-top:4px}
.sec{padding:16px 8px}
.sec>.eyebrow,.sec>h2,.sec>.lede,.sec>.facts,.sec>.folio,.panel figcaption{padding-inline:4px}
.multiples{grid-template-columns:minmax(0,1fr)}
.panel figcaption small{min-height:0}
.ledger thead{display:none}
.ledger,.ledger tbody,.ledger tr,.ledger th,.ledger td{display:block;width:auto}
.facts{gap:2px 18px;margin-bottom:16px}
.ledger tbody th{width:auto;border-bottom:0;padding:12px 4px 4px}
.ledger td{padding:4px 12px;border-bottom:0}
.ledger td::before{content:attr(data-label);display:block;font:var(--weight-semibold) 12px/1.4 var(--font-mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-mid)}
.ledger tr{padding-bottom:10px;border-bottom:var(--line-width) solid var(--line-subtle)}
}
@media print{
body{background:var(--bg-panel);font-size:10pt}
body::before{display:none}
.page{max-width:none;padding:0}
.hero{background:var(--bg-panel);-webkit-backdrop-filter:none;backdrop-filter:none;box-shadow:none}
.sec{box-shadow:none;border-radius:0;padding:12px 0;break-before:page}
.sec.pick{box-shadow:none;border-top:2px solid var(--color-verdict)}
.sec h2,.sec .eyebrow,.lede,.panel figcaption{break-after:avoid}
.panel,.ns,.ledger tr,.pair figure{break-inside:avoid}
.ns,.pickcol,.btn.primary{-webkit-print-color-adjust:exact;print-color-adjust:exact}
.ns{box-shadow:none}
}
`;

const out = join(here, "2026-12-05-new-session-concepts.html");
writeFileSync(out, page());
console.log(`wrote ${out}`);
