import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test, expect, journeyPart } from "./journey";
import { SCOPES, type LaunchWorld, type Machine } from "./hub-double";
import { PELICAN } from "./world";
import type { Page } from "@playwright/test";

// A row is named "<project> on <machine>, …"; the row's own controls are not.
const casSrcRow = (page: Page) => page.getByRole("navigation", { name: "Choose a supervisor" }).getByRole("button", { name: /^cas-src on / });
const newSession = (page: Page) => page.getByRole("button", { name: "New session", exact: true });

/** Atlas with one live supervisor on cas-src; ledger-api and old-notes are idle projects. */
const ATLAS: Machine = {
  id: "atlas",
  label: "Atlas · Linux",
  sessions: [{ name: PELICAN, supervisor: PELICAN, project_dir: "/home/dev/cas-src", workers: [], liveness: "live" }],
};

const target = (id: string) => ({ kind: "project", id });

function atlasLaunch(): LaunchWorld {
  return {
    projects: [
      { id: "p-old", name: "old-notes", path: "/home/dev/old-notes", last_touched_at: "2026-03-01T09:00:00Z", touch_count: 2, running_session: null, target: target("p-old") },
      { id: "p-cas", name: "cas-src", path: "/home/dev/cas-src", last_touched_at: "2026-09-27T18:00:00Z", touch_count: 90, running_session: PELICAN, target: target("p-cas") },
      { id: "p-ledger", name: "ledger-api", path: "/home/dev/ledger-api", last_touched_at: "2026-09-28T08:00:00Z", touch_count: 12, running_session: null, target: target("p-ledger") },
    ],
    browse_roots: [{ id: "root-code", name: "code", path: "/home/dev/code" }],
    browse: {
      "root-code:": { path: "", entries: [{ name: "clients", path: "clients", launchable: false, project_id: null, target: null }] },
      "root-code:clients": { path: "clients", entries: [{ name: "acme-portal", path: "clients/acme-portal", launchable: true, project_id: null, target: { kind: "browse", root_id: "root-code", path: "clients/acme-portal" } }] },
    },
    refuse: { "p-old": { status: 422, error: "not_logged_in", detail: "claude: not logged in for profile main (run `claude /login`)" } },
    // cas-9666: every Claude account on the machine, one logged out, one a long address.
    profiles: {
      claude: { installed: true, profiles: [
        { name: "main", logged_in: true, is_default: true },
        { name: "support@petrastella.io", logged_in: true, is_default: false },
        { name: "customer-success-escalations@petrastella-international.example", logged_in: true, is_default: false },
        { name: "old@petrastella.io", logged_in: false, is_default: false },
      ] },
      codex: { installed: true, profiles: [{ name: "main", logged_in: true, is_default: true }] },
      grok: { installed: true, profiles: [] },
    },
    defaultCli: "claude",
    names: ["bright-heron-21", "quiet-fox-5"],
    bootPolls: 2,
  };
}

test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });

for (const [width, colorScheme, phone] of [[1280, "light", false], [390, "dark", true]] as const) {
  test.describe(`Field errors at ${width}`, () => {
    test.use({ viewport: { width, height: 844 }, colorScheme, isMobile: phone, hasTouch: phone });
    test(`HUB-J13 makes account confirmation and Workers errors actionable at ${width}`, journeyPart, async ({ page, journey }) => {
      const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], scopes: { atlas: [...SCOPES, "session-launch", "factory-manage"] }, launch: { atlas: atlasLaunch() } });
      const headers = { "access-control-allow-origin": "*", "access-control-allow-headers": "authorization,dpop,content-type", "access-control-allow-methods": "GET,POST,OPTIONS" };
      const accounts = [{ key: "claude:work", provider: "claude", name: "work", display_name: "work", login_state: "logged_in", disabled: false, duplicate_of: null, is_default: false, recommendation: null, windows: [], usage_observed_at: null, capabilities: { remove: null, disable: null, enable: "Already enabled", rename: null, set_default: null } }];
      const mutations: unknown[] = [];
      await page.route(/^https:\/\/atlas\.test\/v1\/accounts$/, route => route.fulfill({ headers, json: { accounts } }));
      await page.route(/^https:\/\/atlas\.test\/v1\/accounts\/operations$/, route => {
        if (route.request().method() === "OPTIONS") return route.fulfill({ status: 204, headers });
        mutations.push(route.request().postDataJSON());
        return route.fulfill({ status: 400, headers, json: { error: "unexpected_operation" } });
      });
      await journey.open();
      const editor = page.getByRole("dialog", { name: "Accounts", exact: true }).getByTestId("accounts-editor");
      const confirmation = editor.getByRole("textbox");
      await journey.stage("Wrong capitalization gets an error in the account card", async () => {
        await page.getByRole("button", { name: "Accounts", exact: true }).click();
        const dialog = page.getByRole("dialog", { name: "Accounts", exact: true });
        await dialog.getByRole("button", { name: "More actions for work", exact: true }).click();
        await dialog.getByRole("menu", { name: "More actions for work", exact: true })
          .getByRole("menuitem", { name: "Remove", exact: true }).click();
        await confirmation.fill("Claude:work");
        if (phone) await editor.getByRole("button", { name: "Confirm", exact: true }).click();
        else await confirmation.press("Enter");
        await expect(confirmation).toHaveAttribute("aria-invalid", "true");
        await expect(confirmation).toBeFocused();
        const alert = editor.getByRole("alert");
        await expect(alert).toBeVisible();
        await expect(confirmation).toHaveAccessibleDescription((await alert.textContent())!);
        expect(mutations).toEqual([]);
      });
      await confirmation.fill(accounts[0]!.key);
      await expect(confirmation).toHaveAttribute("aria-invalid", "false");
      await page.getByRole("button", { name: "Close accounts" }).click();
      const sheet = page.getByRole("dialog", { name: "New session", exact: true });
      const workers = sheet.getByRole("textbox", { name: /^Workers/ });
      let hint: string | null = null;
      await journey.stage("Workers out of range keeps the hint and gets its own error", async () => {
        await newSession(page).click();
        const start = sheet.getByRole("button", { name: "Start", exact: true });
        await start.click();
        await expect(sheet.getByRole("searchbox", { name: "Filter projects" })).toBeFocused();
        await expect(sheet.getByRole("radiogroup", { name: "Projects" })).toHaveAttribute("aria-invalid", "true");
        await sheet.getByRole("radio", { name: /ledger-api/ }).check();
        hint = await workers.getAttribute("aria-describedby");
        await workers.fill("99");
        if (phone) await start.click();
        else await workers.press("Enter");
        await expect(workers).toHaveAttribute("aria-invalid", "true");
        await expect(workers).toBeFocused();
        const ids = (await workers.getAttribute("aria-describedby"))!.split(/\s+/);
        expect(ids).toContain(hint);
        const alert = sheet.locator(`[id="${ids.find(id => id !== hint)}"]`);
        await expect(alert).toHaveAttribute("role", "alert");
        await expect(alert).toBeVisible();
        expect(hub.launches).toEqual([]);
      });
      await workers.fill("2");
      await expect(workers).toHaveAttribute("aria-invalid", "false");
      await expect(workers).toHaveAttribute("aria-describedby", hint!);
    });
  });
}

// Independent goals have their own budget; each still enters through Commander.
test("HUB-J13 grant launch and keep the permission across a reload", journeyPart, async ({ page, journey }) => {
  const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], launch: { atlas: atlasLaunch() } });
  const sheet = page.getByRole("dialog", { name: "New session" });

  await journey.stage("A paired controller enables launch from Commander", async () => {
    await journey.open();
    await expect(casSrcRow(page)).toBeVisible();
    // cas-865c: New session is named by its goal before the permission too; it
    // opens the sheet's grant view, which explains what is asked.
    const toggle = newSession(page);
    await expect(toggle).toBeVisible();
    await expect(toggle).toHaveAttribute("data-launch-grant", "true");
    await toggle.tap();
    await expect(sheet).toBeVisible();
    await expect(sheet.getByRole("button", { name: "Allow starting sessions on Atlas · Linux" })).toBeVisible();
    await expect(sheet.getByRole("button", { name: "Allow starting sessions on Atlas · Linux" })).toBeFocused();
    await sheet.getByRole("button", { name: "Allow starting sessions on Atlas · Linux" }).tap();
    // cas-e123: this single deliberate Allow grants the named machine.
    // A second consent would leave the project picker hidden.
    await expect(sheet.getByRole("button", { name: /^Allow starting sessions/ })).toHaveCount(0);
    await expect(sheet.getByRole("radio", { name: /ledger-api/ })).toBeVisible();
    await expect(sheet.getByRole("searchbox", { name: "Filter projects" })).toBeFocused();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "no sideways scrolling").toBe(true);
    await sheet.getByRole("button", { name: "Cancel", exact: true }).tap();
    await expect(sheet).toBeHidden();
  });

  await journey.stage("The granted scope stays available", async () => {
    await hub.seedPaired();
    await page.reload();
    await expect(page.getByRole("button", { name: "New session", exact: true })).toBeVisible();
    await expect(newSession(page)).not.toHaveAttribute("data-launch-grant", "true");
  });
});

test("HUB-J13 attach to an already running project", journeyPart, async ({ page, journey }) => {
  const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], scopes: { atlas: [...SCOPES, "session-launch"] }, launch: { atlas: atlasLaunch() } });
  const sheet = page.getByRole("dialog", { name: "New session" });
  const back = page.getByRole("button", { name: "‹ Conversations", exact: true });
  await journey.open();

  await journey.stage("A running project attaches instead of starting again", async () => {
    await page.getByRole("button", { name: "New session", exact: true }).tap();
    await sheet.getByRole("button", { name: `Attach to cas-src (${PELICAN})` }).tap();
    await expect(sheet).toBeHidden();
    await expect(page.getByRole("button", { name: "Send to the cas-src supervisor", exact: true })).toBeVisible();
    await back.tap();
  });
});

test("HUB-J13 recover from a refused launch by browsing a folder", journeyPart, async ({ page, journey }) => {
  const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], scopes: { atlas: [...SCOPES, "session-launch"] }, launch: { atlas: atlasLaunch() } });
  const sheet = page.getByRole("dialog", { name: "New session" });
  await journey.open();

  await journey.stage("A launch refused by the machine says why", async () => {
    await page.getByRole("button", { name: "New session", exact: true }).tap();
    await sheet.getByRole("radio", { name: /old-notes/ }).check();
    await sheet.getByRole("button", { name: "Start", exact: true }).tap();
    const alert = sheet.locator('[data-launch-view="error"]').getByRole("alert");
    await expect(alert).toBeVisible();
    // cas-cee5 (journey F32): the login command is code with Copy, as a
    // logged-out account row shows it, not prose to retype.
    await expect(alert).toBeVisible();
    await expect(alert.getByRole("code")).toHaveText("cas claude login main");
    await alert.getByRole("button", { name: "Copy cas claude login main", exact: true }).tap();
    await expect(alert.getByRole("button", { name: "Copy cas claude login main", exact: true })).toBeVisible();
    await sheet.getByText("The machine's message").tap();
    await expect(sheet.getByText("claude: not logged in for profile main")).toBeVisible();
    await sheet.getByRole("button", { name: "Back", exact: true }).tap();
    await expect(sheet.getByRole("radio", { name: /old-notes/ })).toBeChecked();
  });

  await journey.stage("Arrow keys on the project tabs keep the chosen project", async () => {
    const known = sheet.getByRole("tab", { name: "Known projects" });
    await known.focus();
    await page.keyboard.press("ArrowRight");
    await expect(sheet.getByRole("tab", { name: "Browse" })).toBeFocused();
    await expect(known).toHaveAttribute("aria-selected", "true");
    await page.keyboard.press("ArrowLeft");
    await expect(known).toBeFocused();
    await expect(sheet.getByRole("radio", { name: /old-notes/ })).toBeChecked();
    await expect(sheet.getByRole("button", { name: "Start", exact: true })).toBeEnabled();
  });

  await journey.stage("Browse a launch folder and start a repository in it", async () => {
    await sheet.getByRole("tab", { name: "Browse" }).tap();
    await sheet.getByRole("button", { name: /clients/ }).tap();
    await expect(sheet.getByRole("navigation", { name: "Folder", exact: true })).toContainText("clients");
    await sheet.getByRole("radio", { name: /acme-portal/ }).check();
    await sheet.getByRole("button", { name: "Start", exact: true }).tap();
    await expect(sheet).toBeHidden({ timeout: 15_000 });
    await expect(page.getByRole("button", { name: "Send to the acme-portal supervisor", exact: true })).toBeVisible();
    expect(hub.launches.at(-1)?.body).toEqual({ target: { kind: "browse", root_id: "root-code", path: "clients/acme-portal" }, supervisor_cli: "claude", profile: "main" });
  });
});

test("HUB-J13 read the grant command and supervisor and worker hints on a phone", journeyPart, async ({ page, journey }) => {
  const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], scopes: { atlas: ["machine-read", "session-read"] }, launch: { atlas: atlasLaunch() } });
  const sheet = page.getByRole("dialog", { name: "New session" });

  await journey.stage("The grant command reads as whole tokens on a phone, with Supervisor and Workers explained", async () => {
    // cas-cee5 (journey F31): a read-only pairing cannot allow launch from
    // here, so the sheet shows the command to run on the machine. It wraps
    // only between whole tokens at 390px ("pane:i / nput" was the defect).
    await journey.open();
    await expect(newSession(page)).toHaveAttribute("data-launch-grant", "true");
    await newSession(page).tap();
    // The grant view's one visible command.
    const code = sheet.getByRole("code");
    await expect(code).toContainText("session:launch");
    const splits = await code.evaluate((node) => {
      const chars: Array<{ char: string; top: number }> = [];
      const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
      const range = document.createRange();
      for (let text = walker.nextNode(); text; text = walker.nextNode()) {
        const value = text.textContent ?? "";
        for (let index = 0; index < value.length; index += 1) {
          range.setStart(text, index); range.setEnd(text, index + 1);
          chars.push({ char: value[index]!, top: Math.round(range.getClientRects()[0]?.top ?? 0) });
        }
      }
      return chars.flatMap((item, index) => index > 0 && item.top !== chars[index - 1]!.top && chars[index - 1]!.char !== " " && chars[index - 1]!.char !== "," && item.char !== " " ? [`${chars[index - 1]!.char}|${item.char}`] : []);
    });
    expect(splits, "the command breaks only at spaces and after commas").toEqual([]);

  });
});

test("HUB-J13 allow launch with a long machine name on a phone", journeyPart, async ({ page, journey }) => {
  const machine: Machine = { ...structuredClone(ATLAS), label: "soundwave — a very long personal workstation name with several extra words and anunbrokentailthatneedstowrap", sessions: [...ATLAS.sessions, { name: "bright-heron-21", supervisor: "bright-heron-21", project_dir: "/home/dev/ledger-api", workers: [], liveness: "live" }] };
  const launch = atlasLaunch();
  launch.projects.find((project) => project.id === "p-ledger")!.running_session = "bright-heron-21";
  const hub = await journey.hub({ machines: [machine], paired: ["atlas"], launch: { atlas: launch } });
  const sheet = page.getByRole("dialog", { name: "New session" });

  await journey.stage("A long machine name fits the phone consent", async () => {
    await journey.open();
    await expect(newSession(page)).toHaveAttribute("data-launch-grant", "true");
    await newSession(page).tap();
    const allow = sheet.getByRole("button", { name: `Allow starting sessions on ${machine.label}` });
    await expect(allow).toBeVisible();
    await expect(sheet.getByRole("button", { name: "Close", exact: true })).toBeVisible();
    expect(await allow.evaluate((button) => button.getBoundingClientRect().right <= innerWidth), "the long button fits the viewport").toBe(true);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), "no sideways scroll").toBe(true);
    // cas-84a2: on a loaded queue runner the tap's touch dispatch never came
    // back while the sheet was still settling after the reload. Tap only once
    // every finite time-based animation on the page has finished (the sheet's
    // own state, not a wall-clock wait; a scroll-driven one never finishes,
    // cas-6c0d), and give the tap its own deadline so a stall names the tap
    // instead of eating the whole test timeout.
    await page.evaluate(() => Promise.all(document.getAnimations()
      .filter((animation) => animation.timeline === document.timeline && animation.effect?.getComputedTiming().iterations !== Infinity)
      .map((animation) => animation.finished.catch(() => undefined))));
    await allow.tap({ timeout: 15_000 });
    // The machine already runs ledger-api: consent must reveal its live
    // supervisor, rather than an idle-project radio.
    await expect(sheet.getByRole("button", { name: "Attach to ledger-api (bright-heron-21)", exact: true })).toBeVisible();
    await expect(sheet.getByRole("searchbox", { name: "Filter projects" })).toBeFocused();
    await expect(sheet.getByRole("button", { name: /^Allow starting sessions/ })).toHaveCount(0);
    await sheet.getByRole("button", { name: "Cancel", exact: true }).tap();
  });
});

// cas-e123: the consent is the only permission decision, across input and
// display modes. Keep cancellation and read-only invitations explicit.
const consentCells = [
  { id: "M01", width: 1280, dark: false },
  { id: "M02", width: 390, dark: false, long: true },
  { id: "M03", width: 1280, dark: true, cancel: true },
  { id: "M04", width: 390, dark: true, cancel: true },
  { id: "M05", width: 390, dark: false, forced: true },
  { id: "M06", width: 1280, dark: false, contrast: true },
  { id: "M07", width: 390, dark: false, motion: true },
  { id: "M08", width: 1280, dark: false, readonly: true },
];
for (const cell of consentCells) {
  test(`HUB-J13 one launch consent ${cell.id} (cas-e123)`, journeyPart, async ({ page, journey }) => {
    await page.setViewportSize({ width: cell.width, height: 844 });
    await page.emulateMedia({ colorScheme: cell.dark ? "dark" : "light", forcedColors: cell.forced ? "active" : "none", contrast: cell.contrast ? "more" : "no-preference", reducedMotion: cell.motion ? "reduce" : "no-preference" });
    const machine = { ...ATLAS, label: cell.long ? "soundwave — a very long personal workstation name with several extra words and anunbrokentailthatneedstowrap" : ATLAS.label };
    const scopes = cell.readonly ? ["machine-read", "session-read", "pane-read"] : [...SCOPES];
    const hub = await journey.hub({ machines: [machine], paired: ["atlas"], scopes: { atlas: scopes }, launch: { atlas: atlasLaunch() } });
    const sheet = page.getByRole("dialog", { name: "New session" });
    await journey.open();
    await journey.stage(`${cell.id} the machine permission is readable before consent`, async () => {
      await page.getByRole("button", { name: "New session", exact: true }).click();
      await expect(sheet).toBeVisible();
      await expect(sheet.getByTestId("launch-lead")).toContainText(machine.label);
      expect(hub.scopesFor("atlas")).not.toContain("session-launch");
      const allow = sheet.getByRole("button", { name: `Allow starting sessions on ${machine.label}` });
      if (cell.readonly) {
        await expect(allow).toHaveCount(0);
        await expect(sheet.getByRole("code")).toContainText("session:launch");
      } else {
        await expect(allow).toBeFocused();
        expect(await allow.evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
      }
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      if (process.env.DELIVERY_QA && cell.id === "M01") {
        mkdirSync(process.env.DELIVERY_QA, { recursive: true });
        writeFileSync(join(process.env.DELIVERY_QA, "consent.html"), `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>${readFileSync("dist/app.css", "utf8")}</style></head><body>${await sheet.evaluate(node => node.outerHTML)}</body></html>`);
      }
    });
    await journey.stage(`${cell.id} cancel keeps permission, or one Allow opens projects`, async () => {
      if (cell.readonly) {
        await sheet.getByRole("button", { name: "Close", exact: true }).click();
        await expect(sheet).toBeHidden();
        expect(hub.scopesFor("atlas")).not.toContain("session-launch");
        return;
      }
      if (cell.cancel) {
        if (cell.width === 390) await page.keyboard.press("Escape");
        else await sheet.getByRole("button", { name: "Close", exact: true }).click();
        await expect(sheet).toBeHidden();
        expect(hub.scopesFor("atlas")).not.toContain("session-launch");
        await page.getByRole("button", { name: "New session", exact: true }).click();
      }
      const allow = sheet.getByRole("button", { name: `Allow starting sessions on ${machine.label}` });
      await expect(allow).toBeFocused();
      await page.keyboard.press("Enter");
      const search = sheet.getByRole("searchbox", { name: "Filter projects" });
      await expect(search).toBeFocused();
      await expect(sheet.getByRole("radio", { name: /ledger-api/ })).toBeVisible();
      await expect(sheet.getByRole("button", { name: /^Allow starting sessions/ })).toHaveCount(0);
      await expect(search).toHaveAccessibleName(/\S/);
      expect(hub.scopesFor("atlas")).toContain("session-launch");
      expect(hub.launches).toEqual([]);
      if (process.env.DELIVERY_QA && cell.id === "M01") writeFileSync(join(process.env.DELIVERY_QA, "projects.html"), `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>${readFileSync("dist/app.css", "utf8")}</style></head><body>${await sheet.evaluate(node => node.outerHTML)}</body></html>`);
    });
  });
}

// One shared action, reached through both entry points; provider data is a fixture.
test("HUB-J13 check native account usage before starting without switching", journeyPart, async ({ page, journey }) => {
  const launch = atlasLaunch();
  const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], scopes: { atlas: [...SCOPES, "session-launch", "factory-manage"] }, launch: { atlas: launch } });
  const headers = { "access-control-allow-origin": "*", "access-control-allow-headers": "authorization,dpop,content-type", "access-control-allow-methods": "GET,OPTIONS" };
  const calls: string[] = [];
  await page.route(/^https:\/\/atlas\.test\/v1\/accounts$/, route => route.fulfill({ headers, json: { accounts: ["claude", "codex"].map(provider => ({ key: `${provider}:main`, provider, name: "main", display_name: `${provider} main`, login_state: "logged_in", disabled: false, duplicate_of: null, is_default: true, recommendation: null, windows: [], usage_observed_at: null, capabilities: { remove: "Protected", disable: null, enable: "Already enabled", rename: "Protected", set_default: null } })) } }));
  await page.route(/^https:\/\/atlas\.test\/v1\/accounts\/usage\?/, async route => {
    if (route.request().method() === "OPTIONS") return route.fulfill({ status: 204, headers });
    expect(route.request().method()).toBe("GET");
    const account = new URL(route.request().url()).searchParams.get("account")!; calls.push(account);
    return route.fulfill({ headers, json: { checked_at: "2026-11-03T17:00:00Z", observed_at: "2026-11-03T16:00:00Z", source: "native snapshot", windows: [{ name: "5h", used_percent: 23, resets_at: "2050-11-03T20:00:00Z" }, { name: "weekly", used_percent: 44, resets_at: "2050-11-08T16:57:00Z" }], reason: "Snapshot is stale. Open a session on this account to refresh." } });
  });
  await journey.open();
  for (const width of [1280, 390]) for (const colorScheme of ["light", "dark"] as const) {
    await page.setViewportSize({ width, height: 900 }); await page.emulateMedia({ colorScheme });
    await journey.stage(`Native usage in Accounts at ${width} ${colorScheme}`, async () => {
      await page.getByRole("button", { name: "Accounts", exact: true }).click();
      const dialog = page.getByRole("dialog", { name: "Accounts", exact: true });
      for (const provider of ["claude", "codex"]) {
        const trigger = dialog.getByRole("button", { name: `More actions for ${provider} main`, exact: true });
        const menu = dialog.getByRole("menu", { name: `More actions for ${provider} main`, exact: true });
        const first = menu.getByRole("menuitem", { name: width === 390 ? "Refresh usage" : "Set default", exact: true });
        await trigger.press("ArrowDown");
        await expect(first).toBeFocused();
        await page.keyboard.press("End");
        await expect(menu.getByRole("menuitem", { name: "Disable", exact: true })).toBeFocused();
        await page.keyboard.press("Home");
        await expect(first).toBeFocused();
        await page.keyboard.press("Escape");
        await expect(trigger).toBeFocused();
        await expect(menu).toBeHidden();
        // A phone row keeps its width for the name: the check sits in the ⋯ menu there.
        if (width === 390) {
          await trigger.press("Enter");
          await first.press("Enter");
        } else await dialog.getByRole("button", { name: `Check usage for ${provider}:main`, exact: true }).click();
        // The check's windows land on the row's meters as "% left"; its reason reaches the status.
        const row = dialog.locator(`[data-account-key="${provider}:main"]`);
        await expect(row.locator('[data-testid="account-meter"][data-window="5h"]')).toHaveAttribute("data-left", "77");
        await expect(row.locator('[data-testid="account-meter"][data-window="week"]')).toHaveAttribute("data-left", "56");
        await expect(dialog.locator(`[data-usage-account="${provider}:main"] [data-testid="account-usage-status"]`)).toContainText("Snapshot is stale");
      }
      expect(await dialog.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    });
    await page.getByRole("button", { name: "Close accounts" }).click();
    await journey.stage(`Native usage in New session at ${width} ${colorScheme}`, async () => {
      await page.getByRole("button", { name: "New session", exact: true }).click();
      const dialog = page.getByRole("dialog", { name: "New session", exact: true });
      await expect(dialog.getByRole("radio", { name: /^main Default/ })).toBeChecked();
      await dialog.getByRole("button", { name: "Check usage for claude:support@petrastella.io", exact: true }).click();
      const entry = dialog.locator(".launch-account-entry").filter({ has: page.locator('input[value="support@petrastella.io"]') });
      await expect(entry.locator('[data-testid="account-meter"][data-window="5h"]')).toHaveAttribute("data-left", "77");

      await expect(dialog.getByRole("radio", { name: /^main Default/ })).toBeChecked();
      expect(hub.launches).toEqual([]);
      expect(await dialog.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    });
    await page.getByRole("dialog", { name: "New session", exact: true }).getByRole("button", { name: "Cancel", exact: true }).click();
  }
  expect(calls).toContain("claude:main"); expect(calls).toContain("codex:main");
});

// Home-gateway routing: New session pins the worker route and names its scope;
// Accounts keeps hub accounts apart from native profiles, read-only.
test("HUB-J13 choose the home gateway for workers and read the hub's accounts", journeyPart, async ({ page, journey }) => {
  const launch = atlasLaunch();
  const hub = await journey.hub({ machines: [structuredClone(ATLAS)], paired: ["atlas"], scopes: { atlas: [...SCOPES, "session-launch"] }, launch: { atlas: launch } });
  const headers = { "access-control-allow-origin": "*", "access-control-allow-headers": "authorization,dpop,content-type", "access-control-allow-methods": "GET,OPTIONS" };
  const gateway = { available: true, preselected: "direct", clients: ["claude", "codex"] };
  await page.route(/^https:\/\/atlas\.test\/v1\/launch\/profiles(?:\?.*)?$/, route => {
    if (route.request().method() === "OPTIONS") return route.fulfill({ status: 204, headers });
    const target = new URL(route.request().url()).searchParams.get("target");
    return route.fulfill({ headers, json: { ...launch.profiles, ...(target ? { gateway } : {}) } });
  });
  await page.route(/^https:\/\/atlas\.test\/v1\/accounts$/, route => route.fulfill({ headers, json: { accounts: [{ key: "claude:main", provider: "claude", name: "main", display_name: "daniel@example.test", login_state: "logged_in", disabled: false, duplicate_of: null, is_default: true, recommendation: null, windows: [], usage_observed_at: null, capabilities: { remove: "Protected", disable: null, enable: "Already enabled", rename: "Protected", set_default: null } }] } }));
  await page.route(/^https:\/\/atlas\.test\/v1\/accounts\/gateway$/, route => route.fulfill({ headers, json: { status: "ready", host: "loopback", inventory: "ok", team_accounts: 0, accounts: [
    { provider: "claude", label: "hel***@example.test", state: "active", recent_requests: 75, recent_failed: 0, recent_minutes: 200 },
    { provider: "codex", label: "sup***@example.test", state: "active", recent_requests: 41, recent_failed: 1, recent_minutes: 200 },
    { provider: "codex", label: "pip***@example.test", state: "disabled", recent_requests: 0, recent_failed: 0, recent_minutes: 200 },
  ] } }));
  await journey.open();
  const sheet = page.getByRole("dialog", { name: "New session", exact: true });
  for (const width of [1280, 390]) for (const colorScheme of ["light", "dark"] as const) {
    await page.setViewportSize({ width, height: width === 390 ? 844 : 800 }); await page.emulateMedia({ colorScheme });
    await journey.stage(`Worker route in New session at ${width} ${colorScheme}`, async () => {
      await newSession(page).click();
      const route = sheet.getByTestId("launch-route");
      await expect(route).toBeHidden();
      await sheet.getByRole("radio", { name: /ledger-api/ }).click();
      await expect(route).toBeVisible();
      await expect(route.getByRole("radio", { name: "Direct", exact: true })).toBeChecked();
      await route.getByRole("radio", { name: "Home gateway", exact: true }).click();
      await expect(route.getByRole("radio", { name: "Home gateway", exact: true })).toBeChecked();
      await route.scrollIntoViewIfNeeded();
      await route.locator(".launch-route-more > summary").click();
      await expect(route.locator(".launch-route-note")).toBeVisible();
      expect(await sheet.evaluate(el => el.scrollWidth <= el.clientWidth), "no sideways scrolling").toBe(true);
    });
    await sheet.getByRole("button", { name: "Cancel", exact: true }).click();
    await journey.stage(`Hub accounts apart from native profiles at ${width} ${colorScheme}`, async () => {
      await page.getByRole("button", { name: "Accounts", exact: true }).click();
      const dialog = page.getByRole("dialog", { name: "Accounts", exact: true });
      const section = dialog.getByTestId("accounts-gateway");
      await section.scrollIntoViewIfNeeded();
      await expect(section.getByRole("listitem")).toHaveCount(3);
      await expect(section.getByRole("button")).toHaveCount(0);
      await expect(section.getByRole("radio")).toHaveCount(0);
      expect(await dialog.evaluate(el => el.scrollWidth <= el.clientWidth), "no sideways scrolling").toBe(true);
    });
    await page.getByRole("button", { name: "Close accounts" }).click();
  }
  await journey.stage("Start pins the gateway route for the session's workers", async () => {
    await newSession(page).click();
    await sheet.getByRole("radio", { name: /ledger-api/ }).click();
    await sheet.getByTestId("launch-route").getByRole("radio", { name: "Home gateway", exact: true }).click();
    await sheet.getByRole("button", { name: "Start", exact: true }).click();
    await expect.poll(() => hub.launches.length).toBe(1);
    expect(hub.launches[0].body).toMatchObject({ target: target("p-ledger"), routing: "gateway" });
  });
});
