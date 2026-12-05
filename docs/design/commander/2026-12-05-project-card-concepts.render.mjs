#!/usr/bin/env node
// Renders 2026-12-05-project-card-concepts.html: one dataset, four card renderers
// (today, Ledger, Lanes, Briefing), six scenarios each. No dependencies, no script
// in the output. Run from anywhere: node docs/design/commander/2026-12-05-project-card-concepts.render.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../..");
const read = (path) => readFileSync(join(root, path));
const tokens = read("hub-web/public/cassy-tokens.css").toString();
const face = (family, weights, file) => `@font-face{font-family:${family};font-style:normal;font-weight:${weights};font-display:swap;src:url("data:font/woff2;base64,${read(`hub-web/src/fonts/${file}`).toString("base64")}") format("woff2")}`;
const brand = `data:image/svg+xml;base64,${read("hub-web/public/favicon.svg").toString("base64")}`;
const esc = (text) => String(text).replace(/&/g, "&amp;").replace(/</g, "&lt;");

// Marks copied from hub-web/src/provider-mark.ts and hub-web/src/project-crown.ts.
const ray = (angle, length) => {
  const r = (angle * Math.PI) / 180;
  return `<path d="M12 12L${(12 + Math.cos(r) * length).toFixed(2)} ${(12 + Math.sin(r) * length).toFixed(2)}"/>`;
};
const MARKS = {
  claude: `<g stroke="#D97757" stroke-width="2.3" stroke-linecap="round">${[0, 30, 60, 90, 120, 150, 180, 210, 240, 270, 300, 330].map((angle, index) => ray(angle - 90, index % 2 ? 7.4 : 10)).join("")}</g>`,
  codex: `<g fill="none" stroke="currentColor" stroke-width="1.6">${[0, 60, 120, 180, 240, 300].map((angle) => `<rect x="9" y="2.6" width="6" height="12.4" rx="3" transform="rotate(${angle} 12 12)"/>`).join("")}</g>`,
};
const mark = (harness) => `<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false">${MARKS[harness]}</svg>`;
const CROWN = `<svg class="crown" viewBox="0 0 14 14" role="img" aria-label="Crown holder" focusable="false"><path fill="currentColor" stroke="currentColor" stroke-linejoin="round" d="M.5 3.5L4 7l3-5.5L10 7l3.5-3.5-1 7h-11z"/><path fill="currentColor" d="M1 12h12v2H1z"/></svg>`;
const STATE = { working: "Working", idle: "Idle", needs: "Needs you", offline: "Offline" };

// ---------------------------------------------------------------- dataset
const sup = (name, machine, harness, rest = {}) => ({ name, machine, harness, state: "working", build: "current", v: "4.75.0", loaded: "9:02 AM", when: "now", workers: 0, unread: 0, ...rest });
const hawk = (rest) => sup("agile-hawk-33", "soundwave", "claude", { crown: true, workers: 5, unread: 2, ...rest });
const crow = (rest) => sup("lively-crow-47", "prowl", "claude", { workers: 3, loaded: "9:01 AM", ...rest });
const pelican = (rest) => sup("fierce-pelican-9", "prowl", "codex", { state: "idle", when: "12m", loaded: "9:04 AM", ...rest });
const hound = (rest) => sup("watchful-hound-2", "soundwave", "claude", { workers: 2, ...rest });
const soundwave = (rest) => ({ name: "soundwave", online: true, v: "4.75.0", ...rest });
const prowl = (rest) => ({ name: "prowl", online: true, v: "4.75.0", ...rest });
const cassy = (rest) => ({ name: "cassy", train: { merged: 3, total: 5, active: 1 }, workers: 8, blocked: 2, machines: [soundwave(), prowl()], sups: [hawk(), crow(), pelican()], say: "Working. Nothing needs you.", ...rest });
const pulse = (rest) => ({ name: "pulse-card", workers: 2, blocked: 0, machines: [soundwave()], sups: [hound()], say: "Working. Nothing needs you.", ...rest });

const SCENARIOS = [
  { key: "normal", label: "Normal", note: "A train is running on cassy; pulse-card has one question for the operator.",
    cards: [cassy(), pulse({ needs: true, sups: [hound({ state: "needs", when: "4m", ask: 1 })], say: "<b>watchful-hound-2 needs you:</b> “Ship the pricing copy as drafted?”" })] },
  { key: "update", label: "Mid-update, 9:03 AM", note: "4.75.0 was installed at 8:59 AM. lively-crow reloaded at 9:01, agile-hawk is reloading, fierce-pelican is next. prowl's hub has not restarted.",
    fleet: { to: "4.75.0", since: "8:59 AM", machines: "soundwave 1 of 2 loaded · prowl 1 of 2 loaded", hub: "prowl" },
    cards: [cassy({ blocked: 11, updating: { to: "4.75.0", since: "8:59 AM", done: 1, total: 3 },
      machines: [soundwave({ updating: "4.75.0" }), prowl({ updating: "4.75.0", hub: "4.74.2" })],
      sups: [hawk({ build: "loading" }), crow(), pelican({ build: "next", v: "4.74.2" })] }),
    pulse({ machines: [soundwave({ updating: "4.75.0" })] })] },
  { key: "crown", label: "Crown handoff", note: "The crown holder has not renewed for 12 minutes; the crown lasts 15.",
    cards: [cassy({ sups: [hawk({ state: "idle", when: "12m", unread: 0, passes: "passes in 3 min" }), crow(), pelican()],
      say: "<b>agile-hawk-33 has gone quiet.</b> The crown passes in 3 min.", act: { text: "agile-hawk-33 has been quiet for 12 min.", label: "Pass crown…" } })] },
  { key: "offline", label: "Machine offline", note: "prowl stopped answering at 9:02 AM. Its rows are the last known state, and its workers leave the count.",
    cards: [cassy({ workers: 5, machines: [soundwave(), prowl({ online: false, since: "9:02 AM" })],
      sups: [hawk(), crow({ state: "offline", when: "4m" }), pelican({ state: "offline", when: "16m" })],
      say: "<b>prowl is offline</b> since 9:02 AM. Two supervisors are shown as last known; soundwave is still working." })] },
  { key: "blocked", label: "Many blocked", note: "Eleven tasks wait on other tasks. None of them waits on the operator.",
    cards: [cassy({ train: { merged: 1, total: 5, active: 2 }, workers: 14, blocked: 11,
      sups: [hawk({ workers: 6, unread: 0 }), crow({ workers: 5 }), pelican({ state: "working", when: "now", workers: 3 })],
      say: "Working. <b>11 tasks</b> wait on other tasks; none waits on you." })] },
  { key: "idle", label: "Idle", note: "No train and no workers; the one supervisor is parked on standby.",
    cards: [{ name: "accounting", quiet: true, workers: 0, blocked: 0, machines: [soundwave()],
      sups: [sup("calm-otter-12", "soundwave", "claude", { state: "idle", when: "2h", standby: true })],
      say: "Idle. calm-otter-12 is on standby with its workers stopped.", act: { text: "Workers stopped; resume to bring them back.", label: "Resume" } }] },
];

// ---------------------------------------------------------------- shared pieces
const bar = (train) => `<span class="bar" role="img" aria-label="train ${train.merged} of ${train.total} merged"><i class="merged" style="width:${(train.merged / train.total) * 100}%"></i><i class="active" style="width:${(train.active / train.total) * 100}%"></i></span>`;
const workersText = (count) => count ? `${count} ${count === 1 ? "worker" : "workers"}` : "no workers";
const avatar = (s, size = "") => `<span class="av ${size}">${mark(s.harness)}<i class="sd ${s.state}" title="${STATE[s.state]}"></i></span>`;
const marks = (s) => `${s.unread ? `<span class="unread" aria-label="${s.unread} unread">${s.unread}</span>` : ""}${s.ask ? `<i class="flag" role="img" aria-label="Waiting for you"></i>` : ""}`;
const when = (s) => `<span class="when${s.ask ? " hot" : ""}">${s.when}</span>`;
const mdot = (m) => `<i class="mdot ${m.online ? "on" : "off"}" role="img" aria-label="${m.online ? "online" : "offline"}"></i>`;
const action = (card) => card.act ? `<p class="pc-act"><span>${esc(card.act.text)}</span><span class="btn">${esc(card.act.label)}</span></p>` : "";
const shell = (card, body, cls = "") => `<article class="pc ${cls}${card.quiet ? " quiet" : ""}${card.needs && cls !== "today" ? " warn" : ""}" aria-label="${card.name}">${body}</article>`;

// ---------------------------------------------------------------- today
function today(card) {
  const chips = card.machines.map((m) => `<span class="chip">${mdot(m)}${m.name}${m.hub ? `<span class="mver"><span class="mono">Hub ${m.hub} · installed ${m.v}</span> Run cas hub restart</span>` : ""}</span>`).join("");
  const facts = [card.train ? `train ${card.train.merged}/${card.train.total}` : card.quiet ? "idle" : "", workersText(card.workers)].filter(Boolean).join(" · ");
  const pill = (s) => s.state === "offline" ? "" : s.build === "loading" ? `<span class="pill amber">Build unverified</span>` : s.build === "next" ? `<span class="pill amber">Restart needed · ${s.v}</span>` : `<span class="pill">${s.v}</span>`;
  const rows = card.sups.map((s) => `<div class="row">${avatar(s)}<span class="who"><span class="role">${s.name}</span>${s.crown ? CROWN : ""}<span class="mach">· ${s.machine}</span>${s.passes ? `<span class="mach">· ${s.passes}</span>` : ""}${s.standby ? `<span class="pill plain">Standby</span>` : ""}${pill(s)}</span>${card.act?.label.startsWith("Pass") && !s.crown ? `<span class="txtbtn">Bestow</span>` : ""}${when(s)}<span class="marks">${marks(s)}</span>${s.state === "offline" ? `<span class="note">Last known</span>` : ""}</div>${s.standby ? `<p class="pc-act"><span></span><span class="btn">Resume</span></p>` : ""}`).join("");
  return shell(card, `<header class="pc-head"><strong class="pc-name">${card.name}</strong><span class="pc-chips">${chips}</span></header>
<p class="pc-sum">${card.train ? bar(card.train) : ""}<span>${facts} · <span class="${card.blocked ? "blocked-red" : ""}">${card.blocked} blocked</span></span></p>${rows}`, "today");
}

// ---------------------------------------------------------------- A: Ledger
function ledger(card) {
  const build = (s) => s.state === "offline" ? [s.v, "last known"] : s.build === "loading" ? [card.updating.to, "loading"] : s.build === "next" ? [s.v, "next"] : [s.v, s.loaded];
  const rows = card.sups.map((s) => {
    const [version, word] = build(s);
    const machine = card.machines.find((m) => m.name === s.machine);
    return `<div class="lg lg-r"><div class="lg-who"><span class="imark">${mark(s.harness)}</span><span class="l1"><span class="role">${s.name}</span>${s.crown ? CROWN : ""}</span><span class="l2">${s.machine}${s.passes ? `<br><span class="nb">${s.passes}</span>` : ""}</span></div>
<div><span class="l1 st ${s.state}"><i class="dot"></i>${s.standby ? "Standby" : STATE[s.state]}</span><span class="l2">${s.state === "offline" ? machine.since : workersText(s.workers)}</span></div>
<div><span class="l1 mono">${version}</span><span class="l2">${word}</span></div>
<div class="end">${when(s)}<span class="marks">${marks(s)}</span></div></div>`;
  }).join("");
  const current = card.sups.filter((s) => s.build === "current").length;
  const machines = card.machines.map((m) => `<span class="chip">${mdot(m)}${m.name}${m.online ? "" : " offline"}</span>`).join("");
  const caption = card.updating ? `<p class="pc-cap">Updating to ${card.updating.to} since ${card.updating.since}. Supervisors reload one at a time; nothing to do yet.${card.machines.filter((m) => m.hub).map((m) => ` ${m.name}'s hub is still on <span class="mono">${m.hub}</span>: run <span class="mono">cas hub restart</span> there after the last reload.`).join("")}</p>` : "";
  return shell(card, `<header class="pc-head"><strong class="pc-name">${card.name}</strong><span class="pc-facts">${card.train ? `${bar(card.train)}<span>train ${card.train.merged}/${card.train.total}</span>` : `<span>${card.quiet ? "idle" : "no train"}</span>`}<span class="${card.blocked ? "blocked" : ""}">${card.blocked} blocked</span></span></header>
<div class="lg lg-h"><div>Supervisor</div><div>State</div><div>Build</div><div class="end">Last</div></div>${rows}
<div class="lg lg-r lg-sum"><div><span class="l2 chips">${machines}</span></div><div><span class="l2">${workersText(card.workers)}</span></div><div><span class="l2">${current} of ${card.sups.length}</span><span class="l2">on <span class="mono">${card.updating?.to ?? card.sups[0].v}</span></span></div><div></div></div>${caption}${action(card)}`);
}

// ---------------------------------------------------------------- B: Lanes
function laneState(m, rows) {
  if (!m.online) return `offline since ${m.since} · ${rows.length} last known`;
  if (m.updating) return `updating to <span class="mono">${m.updating}</span>${rows.length > 1 ? ` · ${rows.filter((s) => s.build === "current").length} of ${rows.length}` : ""}`;
  return `<span class="mono">${m.v}</span>`;
}
const hubNote = (m) => m.hub ? `<span class="lane-note">hub still on <span class="mono">${m.hub}</span> · run <span class="mono">cas hub restart</span></span>` : "";
function lanes(card) {
  const single = card.machines.length === 1;
  const word = (s, m) => s.standby ? "standby" : s.ask ? `<span class="warnword">needs you</span>` : s.passes ? s.passes : !m.updating || s.state === "offline" ? "" : s.build === "loading" ? "loading" : s.build === "next" ? "next" : `loaded ${s.loaded}`;
  const body = card.machines.map((m) => {
    const rows = card.sups.filter((s) => s.machine === m.name);
    return `${single ? "" : `<div class="lane${m.online ? "" : " off"}">${mdot(m)}<span class="lane-name">${m.name}</span><span class="lane-state">${laneState(m, rows)}</span>${hubNote(m)}</div>`}${rows.map((s) => `<div class="brow${m.online ? "" : " off"}">${avatar(s, "sm")}<span class="who"><span class="role">${s.name}</span>${s.crown ? CROWN : ""}${word(s, m) ? `<span class="word">${word(s, m)}</span>` : ""}</span>${when(s)}<span class="marks">${marks(s)}</span></div>`).join("")}`;
  }).join("");
  const only = card.machines[0];
  return shell(card, `<header class="pc-head"><strong class="pc-name">${card.name}</strong>${single ? `<span class="pc-facts">${mdot(only)}<span>${only.name}</span><span>${laneState(only, card.sups)}</span></span>` : ""}</header>
<p class="pc-sum">${card.train ? bar(card.train) : ""}<span>${[card.train ? `train ${card.train.merged}/${card.train.total}` : card.quiet ? "idle" : "", workersText(card.workers)].filter(Boolean).join(" · ")} · <span class="${card.blocked ? "blocked" : ""}">${card.blocked} blocked</span></span></p>${body}${action(card)}`);
}

// ---------------------------------------------------------------- C: Briefing
function briefing(card) {
  const chips = card.machines.map((m) => `<span class="chip">${mdot(m)}${m.name}</span>`).join("");
  const sups = card.sups.map((s) => `<div class="sup${s.state === "offline" ? " off" : ""}"><span class="l1"><span class="imark">${mark(s.harness)}<i class="sd ${s.state}" title="${STATE[s.state]}"></i></span><span class="role">${s.name}</span>${s.crown ? CROWN : ""}</span><span class="l2 l2m"><span>${s.machine} · ${s.state === "offline" ? "last known" : s.build === "loading" ? "loading" : s.standby ? "standby" : s.when}</span><span class="marks">${marks(s)}</span></span></div>`).join("");
  const facts = [card.train ? `train ${card.train.merged}/${card.train.total}` : "", workersText(card.workers), `${card.blocked} blocked`].filter(Boolean).join(" · ");
  return shell(card, `<header class="pc-head"><strong class="pc-name">${card.name}</strong><span class="pc-chips">${chips}</span></header>
<p class="say">${card.say}</p><p class="pc-sum">${card.train ? bar(card.train) : ""}<span>${facts}</span></p><div class="sups">${sups}</div>${card.act ? `<p class="pc-act"><span class="btn">${esc(card.act.label)}</span></p>` : ""}`);
}
const fleetLine = (fleet) => `<p class="fleet"><b>Cassy <span class="mono">${fleet.to}</span> is installing</b> · since ${fleet.since}<br>${fleet.machines}<br>after the last reload, run <span class="mono">cas hub restart</span> on ${fleet.hub}</p>`;

// ---------------------------------------------------------------- page
const CONCEPTS = [
  { key: "today", eyebrow: "Today", title: "Each fact decides for itself", render: today,
    lede: "Rebuilt from the code at <span class=\"mono\">46f8f1f3ae</span>, not captured from a live hub. Every pill, chip and count has its own rule, so one install lights several of them at once. Bestow is drawn only in the crown panel; End session and Reload are left out." },
  { key: "ledger", eyebrow: "Concept A · Ledger", title: "Every fact has a seat", render: ledger,
    lede: "A ruled grid with four fixed columns: supervisor, state, build and when it loaded, last activity. Nothing appears or disappears; a value changes where it already sits. The foot row sums the card, and one caption line is the only thing an update adds." },
  { key: "lanes", eyebrow: "Concept B · Lanes · the pick", title: "State lives on the machine", render: lanes, pick: true,
    lede: "Supervisors are grouped under the machine they run on, and the machine line carries what is true of the machine: its build, an update in progress, an outage. Rows lose the machine name and the version pill. A one-machine project folds the lane into the card head." },
  { key: "briefing", eyebrow: "Concept C · Briefing", title: "The card says one sentence", render: briefing,
    lede: "Each card leads with the one sentence that matters most right now, chosen in a fixed order: needs you, machine offline, crown passing, reload overdue, working, idle. An update is stated once above all the cards and never on a card." },
];

// Card heights in px at 347px wide, measured headless at 1280x800 from this page. Re-measure after a CSS change.
const HEIGHTS = { today: { normal: 219, update: 295 }, ledger: { normal: 250, update: 330 }, lanes: { normal: 237, update: 256 }, briefing: { normal: 201, update: 201 } };
const COMPARE = [
  ["Where an update is stated", "The build column of each row, plus one caption on the card", "The machine line, once per machine", "One line above all the cards"],
  ["Amber and red marks on cassy at 9:03 AM (today: 3 amber, 1 red)", "0", "0", "0"],
  ["Height of the cassy card at 347px wide, normal (today: {today.normal}px)", "{ledger.normal}px", "{lanes.normal}px", "{briefing.normal}px"],
  ["Height of the same card mid-update (today: {today.update}px)", "{ledger.update}px", "{lanes.update}px", "{briefing.update}px"],
  ["Machine offline", "Each of its rows says Offline and when", "One machine line says it; its rows turn quiet", "The sentence says it"],
  ["Which supervisor is behind after an update", "Readable in the build column at any time", "A quiet word on the row during the update; the machine line after", "Not shown per supervisor until a reload is overdue"],
  ["Crown about to pass", "Countdown under the holder; one action at the card foot", "Countdown beside the holder; one action at the card foot", "The sentence, with one action"],
  ["New wording to write and keep true", "Column heads and one caption", "Six machine-line phrases", "A sentence for every combination of states"],
  ["New fact needed from the hub", "When the binary was installed", "When the binary was installed", "When the binary was installed"],
  ["Weakest point", "Tightest at rail width and the tallest card", "One extra line per machine on a two-machine project", "Hides which machine a problem is on until the sentence names it"],
];

function page() {
  const fill = (text) => text.replace(/\{(\w+)\.(\w+)\}/g, (_, concept, scenario) => HEIGHTS[concept][scenario]);
  const update = SCENARIOS[1].cards[0];
  const sections = CONCEPTS.map((concept, index) => `<section class="sec${concept.pick ? " pick" : ""}" id="${concept.key}" aria-labelledby="${concept.key}-h">
<p class="eyebrow">${String(index + 1).padStart(2, "0")} / 05 · ${concept.eyebrow}</p><h2 id="${concept.key}-h">${concept.title}</h2><p class="lede">${concept.lede}</p>
<div class="multiples">${SCENARIOS.map((scenario, n) => `<figure class="panel" data-concept="${concept.key}" data-scenario="${scenario.key}"><figcaption><span class="num">${n + 1}</span> ${scenario.label}<small>${esc(scenario.note)}</small></figcaption>${concept.key === "briefing" && scenario.fleet ? fleetLine(scenario.fleet) : ""}${scenario.cards.map(concept.render).join("")}</figure>`).join("")}</div></section>`).join("\n");
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Commander project cards: three concepts</title>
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
<p class="lockup"><img src="${brand}" alt="" width="24" height="24"><span class="wordmark">Cassy</span><span class="eyebrow">Commander · project cards · three concepts · Dec 5, 2026</span></p>
<h1>An update is one event per machine. Say it <em>once, on the machine</em>.</h1>
<div class="pair">
<figure class="was"><figcaption><span class="eyebrow">Was · today, 9:03 AM</span></figcaption>${today(update)}<p class="count">3 amber outlines and 1 red count.</p></figure>
<figure class="now"><figcaption><span class="eyebrow verdict">Now · Lanes, 9:03 AM</span></figcaption>${lanes(update)}<p class="count">Stated once on each machine line. No amber, no red.</p></figure>
<aside class="hero-note"><p class="eyebrow">Same card, same minute</p><p>4.75.0 was installed at 8:59 AM. Supervisors reload one at a time, so for about eight minutes some run the old build. That is expected.</p><p>Today each supervisor and each machine raises its own warning. Lanes states the update once per machine, and the blocked count loses its red because blocked tasks never wait on you.</p><p class="prov">Today's card is rebuilt from the code, not captured. <a href="2026-12-05-project-card-states.md">All 59 states</a></p></aside>
</div>
</header>
${sections}
<section class="sec" id="compare" aria-labelledby="compare-h">
<p class="eyebrow">05 / 05 · Comparison</p><h2 id="compare-h">Lanes is the pick</h2>
<p class="lede">An install, an outage and a hub restart are all facts about a machine. Lanes is the only concept that gives the machine a place to say them, so they are said once. From Briefing it should take the single fleet line for an update that spans projects. All three already share two rules: a blocked count is weight and never red, and a supervisor that is reloading is never called unverified.</p>
<table class="ledger"><thead><tr><th scope="col">Question</th><th scope="col">A · Ledger</th><th scope="col" class="pickcol">B · Lanes</th><th scope="col">C · Briefing</th></tr></thead>
<tbody>${COMPARE.map(([question, a, b, c]) => `<tr><th scope="row">${fill(question)}</th><td data-label="A · Ledger">${fill(a)}</td><td data-label="B · Lanes" class="pickcol">${fill(b)}</td><td data-label="C · Briefing">${fill(c)}</td></tr>`).join("")}</tbody></table>
<p class="lede after">Next step: publish the install time from the hub, then build Lanes behind the existing card. Until the hub sends that time, the update window can start at the first reload Commander sees, which misses the first minute or two.</p>
<p class="folio"><span>Cassy · Commander project cards</span><span>source tree <span class="mono">46f8f1f3ae</span></span><span><a href="2026-12-05-project-card-states.md">state inventory</a> · <a href="2026-12-05-project-card-comparison.md">comparison</a></span></p>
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
p,h1,h2,figure{margin:0}
a{color:var(--color-action)}
.mono{font-family:var(--font-mono);font-variant-numeric:tabular-nums}
.eyebrow{font:var(--weight-semibold) 12px/1.4 var(--font-mono);letter-spacing:.08em;text-transform:uppercase;color:var(--ink-mid)}
.eyebrow.verdict{color:var(--color-verdict)}
.page{max-width:1152px;margin:0 auto;padding:16px;display:flex;flex-direction:column;gap:16px}
.hero{background:var(--look-glass);color:var(--ink);-webkit-backdrop-filter:var(--look-blur);backdrop-filter:var(--look-blur);border-radius:var(--glass-radius);box-shadow:var(--look-shadow-float),inset 0 0 0 1px var(--look-glass-edge);padding:20px 32px 24px}
.lockup{display:flex;align-items:center;gap:8px}
.lockup img{border-radius:6px}
.wordmark{font:var(--weight-medium) 21px/1 var(--font-display)}
.lockup .eyebrow{margin-left:auto;text-align:right}
h1{font:var(--weight-regular) clamp(26px,3.3vw,40px)/1.14 var(--font-display);letter-spacing:-.015em;margin:14px 0 16px;max-width:26ch}
h1 em{color:var(--color-verdict)}
.pair{display:grid;grid-template-columns:374px 374px minmax(0,1fr);gap:8px 24px;align-items:start}
.pair figcaption{display:flex;margin-bottom:6px}
.count{margin-top:6px;font-size:13px;color:var(--ink-mid)}
.now .count{color:var(--ink)}
.hero-note{display:flex;flex-direction:column;gap:10px;font-size:14px;line-height:1.45;border-left:1px solid var(--line-subtle);padding-left:24px}
.hero-note .prov{font-size:12px;color:var(--ink-mid)}
.sec{background:var(--bg-panel);color:var(--ink);border-radius:var(--glass-radius);box-shadow:var(--lift);padding:24px}
.sec.pick{box-shadow:var(--lift),inset 0 3px 0 var(--color-verdict)}
.sec h2{font:var(--weight-semibold) 22px/1.25 var(--font-ui);letter-spacing:-.01em;margin:4px 0 6px}
.lede{max-width:68ch;margin-bottom:20px}
.lede.after{margin:20px 0 0}
.multiples{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:24px 16px;align-items:start}
.panel{display:flex;flex-direction:column;gap:8px;min-width:0}
.panel figcaption{font:var(--weight-semibold) 13px/1.4 var(--font-ui);color:var(--ink)}
.panel figcaption .num{font-family:var(--font-mono);color:var(--ink-mid);margin-right:4px}
.panel figcaption small{display:block;font:var(--weight-regular) 12px/1.4 var(--font-ui);color:var(--ink-mid);min-height:50px}
.fleet{font-size:12px;line-height:1.5;color:var(--ink-mid)}
.fleet b{color:var(--ink);font-weight:var(--weight-medium)}

.pc{display:flex;flex-direction:column;min-width:0;padding:4px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-surface);background:var(--bg-raised);color:var(--ink);font:var(--weight-regular) var(--fs-meta)/1.35 var(--font-ui);text-align:left}
.pc.warn{border-color:var(--state-warn)}
.pc-head{display:flex;flex-wrap:wrap;align-items:center;gap:0 8px;min-height:32px;padding:4px 8px}
.pc-name{font:var(--weight-semibold) var(--fs-md)/var(--line-ui) var(--font-ui)}
.pc.quiet .pc-name{color:var(--ink-mid)}
.pc-chips,.pc-facts{margin-left:auto;display:flex;flex-wrap:wrap;align-items:center;justify-content:flex-end;gap:0 8px;min-width:0;color:var(--ink-mid);font-size:var(--fs-xs)}
.chips{display:flex;flex-wrap:wrap;gap:0 8px}
.chip{display:inline-flex;flex-wrap:wrap;align-items:center;gap:4px;min-height:28px;min-width:0;color:var(--ink-mid);font-size:var(--fs-xs)}
.lg-sum .chip{min-height:0}
.mdot{flex:none;width:8px;height:8px;border:var(--line-width) solid currentColor;border-radius:var(--radius-pill)}
.mdot.on{background:var(--state-ok);border-color:var(--state-ok)}
.mdot.off{background:var(--color-transparent);border-color:var(--ink-mid)}
.mver{padding:0 4px;border:var(--line-width) solid var(--state-warn);border-radius:var(--radius-control);color:var(--warn-text)}
.pc-sum{display:flex;align-items:center;gap:8px;padding:0 8px 4px;color:var(--ink-mid);font-size:var(--fs-xs);line-height:var(--line-ui)}
.bar{flex:0 0 64px;display:flex;height:4px;overflow:hidden;border-radius:var(--radius-pill);background:var(--bg-active);box-shadow:inset 0 0 0 var(--line-width) var(--line-subtle)}
.bar .merged{background:var(--color-action)}
.bar .active{background:repeating-linear-gradient(135deg,var(--color-action) 0 2px,transparent 0 4px)}
.blocked-red{color:var(--state-crit);font-weight:var(--weight-semibold)}
.blocked{color:var(--ink);font-weight:var(--weight-medium)}
.row,.brow{display:grid;grid-template-columns:auto minmax(0,1fr) auto auto auto;column-gap:8px;row-gap:2px;align-items:center;min-height:36px;padding:4px 8px}
.row{border-top:var(--line-width) solid var(--line-subtle)}
.pc-sum+.row{border-top:0}
.av{position:relative;flex:none;display:inline-flex;align-items:center;justify-content:center;width:42px;height:42px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-pill);background:var(--bg-panel);color:var(--ink)}
.av svg{width:24px;height:24px}
.av.sm{width:32px;height:32px}
.av.sm svg{width:18px;height:18px}
.sd{position:absolute;right:-1px;bottom:-1px;width:10px;height:10px;border:2px solid var(--bg-raised);border-radius:var(--radius-pill);background:var(--state-idle)}
.sd.working{background:var(--state-ok)}
.sd.needs{background:var(--state-warn)}
.sd.offline{background:var(--state-off)}
.who{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 4px;min-width:0}
.role{color:var(--ink);font-weight:var(--weight-medium);white-space:nowrap}
.crown{position:relative;top:1px;flex:none;width:14px;height:14px;color:var(--color-verdict)}
.mach,.word{color:var(--ink-mid);font-size:var(--fs-xs)}
.word{margin-left:4px}
.warnword{color:var(--warn-text);font-weight:var(--weight-medium)}
.pill{margin-left:4px;padding:0 4px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-control);color:var(--ink-mid);font:var(--weight-regular) var(--fs-xs)/var(--line-ui) var(--font-mono)}
.pill.plain{font-family:var(--font-ui)}
.pill.amber{color:var(--warn-text);border-color:var(--state-warn)}
.when{font:var(--weight-regular) var(--fs-xs)/1.35 var(--font-mono);color:var(--ink-mid);white-space:nowrap}
.when.hot{color:var(--warn-text);font-weight:var(--weight-semibold)}
.marks{display:inline-flex;align-items:center;gap:4px}
.marks:empty{display:none}
.unread{min-width:21px;padding:2px 7px;border-radius:var(--radius-pill);text-align:center;background:var(--accent);color:var(--accent-fg);font:var(--weight-semibold) var(--fs-xs)/1.4 var(--font-ui)}
.flag{width:10px;height:10px;border-radius:var(--radius-pill);background:var(--warn-text)}
.note{grid-column:2/-1;color:var(--ink-mid);font-size:var(--fs-xs)}
.txtbtn{color:var(--ink-mid);font-size:var(--fs-xs)}
.pc-act{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:4px 8px;padding:4px 8px;color:var(--ink-mid);font-size:var(--fs-xs)}
.btn{display:inline-flex;align-items:center;min-height:var(--pill-action-height);padding:0 12px;border:var(--line-width) solid var(--line-strong);border-radius:var(--radius-pill);background:var(--bg-panel);color:var(--ink);font:var(--weight-medium) var(--fs-meta)/1 var(--font-ui)}

.lg{display:grid;grid-template-columns:minmax(0,1fr) 82px 62px 30px;column-gap:6px;margin:0 6px}
.lg>.lg-who{display:grid;grid-template-columns:16px minmax(0,1fr);column-gap:4px;align-content:center;align-items:center}
.lg-who .imark{grid-row:1/span 2}
.lg>div{display:flex;flex-direction:column;justify-content:center;min-width:0}
.lg>.end{align-items:flex-end;gap:2px}
.lg-h{padding-block:4px;border-bottom:var(--line-width) solid var(--line-strong);color:var(--ink-mid);font:var(--weight-medium) var(--fs-xs)/1.4 var(--font-ui)}
.lg-r{min-height:44px;padding-block:5px;border-bottom:var(--line-width) solid var(--line-subtle)}
.lg-sum{min-height:0;border-bottom:0;border-top:var(--line-width) solid var(--line-strong);margin-top:-1px}
.l1{display:flex;flex-wrap:wrap;align-items:center;gap:0 4px;min-width:0;color:var(--ink)}
.l1.mono{font-size:var(--fs-xs)}
.l2{color:var(--ink-mid);font-size:var(--fs-xs);overflow-wrap:anywhere}
.imark{position:relative;flex:none;display:inline-flex;width:16px;height:16px;color:var(--ink)}
.imark svg{width:16px;height:16px}
.imark .sd{right:-4px;bottom:-3px;width:8px;height:8px;border-width:1px}
.l1.st{flex-wrap:nowrap;white-space:nowrap}
.st .dot{flex:none;width:8px;height:8px;border-radius:var(--radius-pill);background:var(--state-idle)}
.st.working .dot{background:var(--state-ok)}
.st.needs .dot{background:var(--state-warn)}
.st.needs{color:var(--warn-text);font-weight:var(--weight-medium)}
.st.offline .dot{background:var(--state-off)}
.st.offline{color:var(--ink-mid)}
.pc-cap{padding:6px 8px 4px;color:var(--ink-mid);font-size:var(--fs-xs);line-height:1.45}

.lane{display:flex;flex-wrap:wrap;align-items:center;gap:0 6px;margin:0 8px;padding:6px 0 2px;border-top:var(--line-width) solid var(--line-subtle);color:var(--ink-mid);font-size:var(--fs-xs);line-height:var(--line-ui)}
.pc-sum+.lane{border-top-color:var(--line-strong)}
.lane-name{color:var(--ink);font-weight:var(--weight-semibold)}
.lane.off .lane-name{color:var(--ink-mid)}
.lane-state{margin-left:auto;text-align:right}
.lane-note{flex-basis:100%;text-align:right}
.brow{min-height:40px;padding-block:3px}
.brow.off .role{color:var(--ink-mid);font-weight:var(--weight-regular)}

.say{padding:0 8px 6px;color:var(--ink);font:var(--weight-regular) var(--fs-base)/var(--line-ui) var(--font-ui)}
.say b{font-weight:var(--weight-semibold)}
.sups{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px;padding:4px}
.sup{display:flex;flex-direction:column;justify-content:center;gap:2px;min-width:0;min-height:44px;padding:4px 8px;border:var(--line-width) solid var(--line-subtle);border-radius:var(--radius-control)}
.sup:last-child:nth-child(odd){grid-column:1/-1}
.sup .l1{gap:0 6px}
.sup .imark{margin-right:2px}
.nb{white-space:nowrap}
.l2m{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:0 4px}
.sup.off .role{color:var(--ink-mid);font-weight:var(--weight-regular)}

.ledger{width:100%;border-collapse:collapse;font-size:14px;line-height:1.45}
.ledger th,.ledger td{padding:10px 12px;text-align:left;vertical-align:top;border-bottom:var(--line-width) solid var(--line-subtle)}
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
.pair{grid-template-columns:minmax(0,1fr);gap:10px}
.count{font-size:12px;margin-top:4px}
.hero-note{border-left:0;padding-left:0;border-top:1px solid var(--line-subtle);padding-top:10px}
.sec{padding:16px 12px}
.multiples{grid-template-columns:minmax(0,1fr)}
.panel figcaption small{min-height:0}
.row,.brow,.lg-r:not(.lg-sum){min-height:var(--rail-item-min)}
.ledger thead{display:none}
.ledger,.ledger tbody,.ledger tr,.ledger th,.ledger td{display:block;width:auto}
.ledger tbody th{width:auto;border-bottom:0;padding:12px 0 4px}
.ledger td{padding:4px 8px;border-bottom:0}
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
.multiples{grid-template-columns:repeat(2,minmax(0,1fr))}
.panel,.pc,.ledger tr,.pair figure{break-inside:avoid}
.pc,.pickcol{-webkit-print-color-adjust:exact;print-color-adjust:exact}
}
`;

const out = join(here, "2026-12-05-project-card-concepts.html");
writeFileSync(out, page());
console.log(`wrote ${out}`);
