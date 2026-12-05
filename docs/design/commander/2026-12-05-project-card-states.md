# Commander project cards: every state, and when it shows

Audience: the operator and whoever implements the chosen card concept.
Read from source tree `46f8f1f3ae` on December 5, 2026. Nothing here was changed; this is the inventory the three concepts in [the concepts page](2026-12-05-project-card-concepts.html) are held to.

**Was:** a card shows up to 40 separate facts, each decided on its own, so an install paints several warnings at once. **Now, as proposed:** every fact below has one named place in each concept, and the facts an install touches are grouped as one event.

Paths are relative to the repo root. `nav` is `hub-web/src/project-navigation.ts`, `row` is `hub-web/src/conversation-list.ts`, `ver` is `hub-web/src/machine-version.ts`, `crown` is `hub-web/src/project-crown.ts`, `main` is `hub-web/src/main.ts`, `css` is `hub-web/src/styles.css`, `hub` is `cas-cli/src/hub/mod.rs`, `skew` is `cas-cli/src/factory_binary_skew.rs`.

Transient key: **I** install, **R** supervisor reload, **C** crown handoff, **N** reconnect or network loss. "Steady" means it stays until the underlying fact changes.

## 1. The card frame

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 1 | A card for the project | At least one listed session that has not ended and passes the filter (`nav:131`, `nav:168-170`). Only running sessions are listed; dormant ones are hidden unless revealed (`main:807`, `hub:1051`) | While a session runs | Steady |
| 2 | Project name, 15px semibold | Display name, else folder, else identity (`row:219-221`, `nav:189-195`) | Steady | No |
| 3 | Project name in muted ink | No row needs you, none is working, no train in progress (`nav:229`, `nav:245`, `css:3506`) | Until work starts | No |
| 4 | Chevron, rows hidden | The operator collapsed the card on this device; search reopens it (`nav:197-205`) | Until toggled | No |
| 5 | Machine chip: green dot | The machine's connection is live (`nav:207-209`, `main:5195`, `main:1589-1592`) | Steady | **N** |
| 6 | Machine chip: hollow dot, "offline" | Connection not live. Four missed 5-second heartbeats, about 20 seconds, drop it (`hub-web/src/connection-state.ts:91-93`) | Until the machine answers | **N** |
| 7 | Machine chip: plain ring | Online state not known yet (`nav:209`) | First seconds after load | **N** |
| 8 | Chip text "Hub 4.74.2 · installed 4.75.0" and "Run cas hub restart", amber, outlined | The hub process is older than the binary installed on its machine (`ver:67-75`, `ver:79-83`, `nav:209`, `css:3494-3497`) | From the install until the hub restarts and Commander re-reads it on reconnect (`hub-web/src/connection.ts:523-532`) | **I** |
| 9 | Chip text "Cassy 4.75.0" and "Update available → 4.76.0", amber | GitHub's latest stable release is newer than what is installed. Checked at most hourly (`ver:5`, `ver:73-74`, `main:848`) | Until that release is installed | Steady |
| 10 | Amber card edge is not used today | Severity is only on rows and the Needs you section | n/a | n/a |

## 2. The summary line under the name

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 11 | Split bar and "train 3/5" | A session's status reports a release train (`nav:226-227`, `nav:230`, `nav:242`, `hub-web/src/progress-model.ts:300-308`) | While the train exists | No |
| 12 | "idle" | No train, and the card is quiet as in row 3 (`nav:229-230`) | Until work starts | No |
| 13 | "8 workers" | Sum of worker counts over sessions whose machine is online (`nav:224-225`, `nav:231`) | Steady; an offline machine's workers drop out of the sum | **N** |
| 14 | "no workers" | An online session reports zero workers (`nav:231`) | Steady | No |
| 15 | "0 blocked" in muted ink | A status was read and no reported task is blocked (`nav:228`, `nav:237-240`) | Steady | No |
| 16 | "11 blocked" in **red semibold** | The largest blocked-task count among the card's sessions is above zero (`nav:228`, `nav:238`, `css:3505`). A blocked task is one waiting on another task; it does not wait on the operator (`main:2417-2419`) | Until those tasks unblock. The count is the last status read: at most one read per session per minute, and none while its supervisor is unreachable (`main:2393-2403`), so it freezes during a reload | **R** (frozen, not caused) |
| 17 | Line hidden | No status read yet and no online session (`nav:244`) | First seconds after load | **N** |

## 3. A supervisor row

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 18 | Avatar: provider mark, two letters, or machine monogram | Reported harness; letters for one without a mark; monogram when none (`hub-web/src/provider-mark.ts:61-74`) | Steady | No |
| 19 | Dot green, "Working" | Recent pane output or an unanswered message within 30 seconds, or a session phase other than idle or blocked (`main:492`, `main:5171`, `main:5176`) | While it works | No |
| 20 | Dot muted green, "Idle" | Online and none of the above (`main:5176`, `nav:259`) | Steady | No |
| 21 | Dot amber, "Needs you" | An unanswered ask or blocker addressed to the operator (`main:5140`, `nav:15`, `nav:259`) | Until answered | No |
| 22 | Dot grey, "Offline" | The row's machine is not live (`main:5167-5168`, `main:5176`) | Until the machine answers | **N** |
| 23 | Supervisor name | Always; "Supervisor" when the name is blank (`row:332-334`) | Steady | No |
| 24 | Crown after the name | This row's supervisor holds the project crown (`nav:253-254`, `row:335`, `crown:33-36`) | Until the crown passes | **C** |
| 25 | Crown settles in, 320ms | The holder changed since the last paint (`row:437-439`, `row:485-489`, `css:3585`) | 320ms | **C** |
| 26 | "· soundwave" | Always: the machine the session runs on (`row:339`) | Steady | No |
| 27 | "passes in 3 min" | The holder has not renewed for four minutes (`crown:5`, `crown:41-47`); refreshed every 20 seconds (`main:3325`). The crown lasts 15 minutes (`cas-cli/src/cloud/crown.rs:19`) | Up to 11 minutes | **C** |
| 28 | Same text in amber | Under two minutes left; "passes now" at zero (`crown:7`, `crown:46`, `css:3538`) | Up to 2 minutes | **C** |
| 29 | Mono codename and "Most recent" | Two sessions of one project on one machine (`nav:251`, `row:331`, `row:337`) | While both run | No |
| 30 | "Standby" pill | The session is parked with workers stopped (`row:319`, `hub:786-787`) | Until Resume | No |
| 31 | Time: "now", "3m", "2h", "1d" | The session's own last activity (`row:171-179`, `main:5151-5156`) | Steady; ages each minute | No |
| 32 | Time in amber semibold | The row needs you (`row:312`, `css:1842`) | Until answered | No |
| 33 | Unread bubble with a count | Supervisor replies newer than this device's read mark (`main:5137`, `row:315`) | Until opened | No |
| 34 | Amber dot at the right | Asks or blockers waiting (`row:316`) | Until answered | No |
| 35 | Open row: violet edge | This conversation is open (`row:479`) | While open | No |

## 4. The build pill on a row

Shown only for a live, reachable session on an online machine (`row:268-270`, `row:322`). One pill at most, in this order (`row:326-328`).

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 36 | "Restart needed · 4.74.2", **amber outlined** | The supervisor's MCP front end has deferred loading a newer build (`skew:469-470`, `skew:516`, `ver:56`) | From the install until that supervisor reloads | **I**, **R** |
| 37 | "Build unverified", **amber outlined** | Not deferred, and the hub cannot show that the backend equals the installed build with a known front end (`skew:471-475`, `ver:57`). That is true whenever the hub sees zero or two MCP processes for the supervisor, which is what a reload looks like (`hub:814-817`) | The length of a reload, plus up to a 10-second cache (`hub:643`). Measured about eight minutes across the fleet on Dec 5 | **I**, **R** |
| 38 | "4.75.0 ↑", amber outlined | An older hub sends no build badge, and the MCP version is older than the installed one (`row:327`, `ver:27-35`) | Until reload | **I**, **R** |
| 39 | "4.75.0", quiet outline; hover shows "loaded 9:02 AM ET" | The build is current and its load time is known (`row:325`, `row:328`, `ver:48-53`, `hub:820-822`) | Until the next reload | Steady |
| 40 | No pill | Build current but load time unknown, or the row is offline, ended or unreachable | Steady | **N** |

## 5. The second line of a row

At most one, chosen in this order (`row:303-309`, `row:282-293`).

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 41 | "Last known" | The row's machine is down (`row:308-309`, `main:5169`, `main:5176`) | Until the machine answers | **N** |
| 42 | "Ended · 3 workers stopped · Still alive: …" | The session was ended (`row:283-288`) | Until the catalog drops it | No |
| 43 | "Waiting for supervisor" | The session left the catalog with a message still pending while its machine is connected (`hub-web/src/worker-visibility.ts:29-31`) | Until the supervisor returns | **R** |
| 44 | "Reconnecting", "Unreachable", "Unsteady", "Can't reach · retrying", "Needs pairing", "Blocked by browser", "Browser can't connect"; with "· last known" on a kept catalog | The conversation's own connection is not live (`main:285`, `main:5176`, `hub-web/src/connection-state.ts:59-70`) | Until it reconnects | **N**, **R** |
| 45 | "Draft: …" | A reply is parked in a conversation that is not open (`row:290-291`) | Until sent or cleared | No |

## 6. Controls that open under or beside a row

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 46 | "Reload Cassy" | The hub says a reload is needed, or the version is behind (`row:519`) | From the install until reload | **I** |
| 47 | "Connecting to reload Cassy…", then "queued: …", "submitted: …", with three breathing dots | A reload was requested from this device (`row:510-511`, `row:532-535`, `css:3916-3921`) | Seconds to a minute | **R** |
| 48 | "Reload Cassy?" with Cancel and "Restart and reload" | A Codex supervisor, which reloads by restarting (`row:515-529`) | Until confirmed | **R** |
| 49 | A reason instead of the button | Wrong harness, a pairing without command control, or the machine is offline (`row:512-513`, `main:5176`) | Steady | No |
| 50 | "Resume" | The row is on standby (`row:540-551`) | Until resumed | No |
| 51 | "Bestow" | Another row holds the crown, this row is live, and the pairing may manage the factory (`nav:258`, `main:5193-5195`) | While a crown exists | **C** |
| 52 | "Pass the crown from A on X to B on Y?", then "Passing the crown to B…", or an error | Bestow pressed (`row:835-912`) | Seconds | **C** |
| 53 | "End session", its confirmation, "Ending B…", or an error | Sibling sessions or a revealed dormant row, and the pairing may end sessions (`main:5183`, `row:741-829`) | Seconds | No |
| 54 | "B on X ended." in place of the row | A session was just ended from here (`row:365`, `row:696-709`) | 8 seconds | No |

## 7. Around the cards

| # | What shows | Exact trigger | How long | Transient |
| --- | --- | --- | --- | --- |
| 55 | Crown line on the card: crown, holder, machine, countdown | The holder's row is not in this list, for example filtered out or on an unpaired machine (`nav:252-257`) | While that holds | **C** |
| 56 | "Needs you" section: project, supervisor on machine, time, count, the question | Any row needs you (`nav:143-166`) | Until answered | No |
| 57 | "Needs you 2" filter and a machine filter with × | Something waits, or a machine chip was pressed (`nav:98-127`) | While true | No |
| 58 | "No conversations match this filter…" | A filter hides every card (`nav:263-267`) | While filtered | No |
| 59 | Skeleton rows | No machine has answered yet (`main:5200-5206`) | First seconds | **N** |

## What an install does to a card today

Times are from the 4.75.0 install on December 5, as recorded on the task that measures it (cas-bacf). The mechanism is read from code; the rendering was not captured live.

| Time (ET) | What happened | What the card showed |
| --- | --- | --- |
| 8:59 AM | New binary installed on both machines | Row 8 on each machine chip whose hub had not restarted. Row 36 or 37 on every live supervisor. Row 46 offered |
| 8:59–9:04 AM | Supervisors reload one at a time: 9:01:51, 9:02:09, 9:03:38, 9:04:27 | Each reloading supervisor shows row 37, sometimes with row 43 or 44. Those already done show row 39. Row 16 keeps its last count |
| About 9:07 AM | The last badge settles | Rows 39 everywhere |

Three things made eight routine minutes read as a fault:

1. One event, many warnings. An install is a single event per machine, but it is drawn as an amber outline on each row and each chip: up to six amber marks on one card.
2. "Unverified" is used for "reloading". The label is honest only when the build truly cannot be read. Commander's own rule is that an unknown is quiet evidence text and never a status pill (`hub-web/DESIGN.md`, "Unknown and empty states").
3. Red for a routine count. Blocked tasks do not wait on the operator, yet the count is the only red on the card, and it sat beside the amber.

## Where each state sits in the three concepts

Row numbers are the ones above. A is Ledger, B is Lanes, C is Briefing. "Drawn" names the panel on the concepts page that shows it; "not drawn" means the seat is specified here only.

The **update window** is the time from an install until every live supervisor on that machine has loaded the new build. Proposed limit: 15 minutes from the install (the December 5 fleet took eight). Inside it, a supervisor on the old build is expected. After it, the same fact is a reload that is overdue.

| Rows | State | A · Ledger | B · Lanes | C · Briefing | Drawn |
| --- | --- | --- | --- | --- | --- |
| 1–4 | Card, name, muted name, collapsed | Card head, as today | Card head, as today | Card head, as today | All panels; muted name in Idle; collapsed not drawn |
| 5–7 | Machine dot: online, offline, not known yet | Foot row: dot and name, with the word "offline" | The machine line's dot; in the card head for a one-machine project | Chips in the card head | Normal, Machine offline; "not known yet" not drawn |
| 8 | Hub older than the installed build | The caption line under the grid | A second line on the machine line | The line above all the cards during the window; the card's sentence after it | Mid-update |
| 9 | Update available | The caption line, in muted ink | The machine line: "4.75.0 · 4.76.0 available" | One line above all the cards | Not drawn |
| 10 | Amber card edge | Only when a row needs you | Only when a row needs you | Only when a row needs you | Normal (pulse-card) |
| 11–12 | Train bar and count; "idle" | Card head, right | Summary line | Summary line; "Idle." is the sentence | Normal, Idle |
| 13–14 | Worker count; "no workers" | Under each supervisor's state, summed in the foot row | Summary line | Summary line | All panels |
| 15–16 | Blocked count | Card head; ink at medium weight above zero, never red | Summary line; ink at medium weight above zero, never red | Summary line in muted ink; the sentence names a large count and says it does not wait on you | Many blocked, Mid-update |
| 17 | No status read yet | Head facts and foot sums stay empty | Summary line hidden, as today | Summary line hidden; the sentence reads "Connecting." | Not drawn |
| 18 | Avatar or provider mark | 16px mark at the start of the row | 32px avatar | 16px mark in the supervisor's chip | All panels |
| 19–22 | Working, Idle, Needs you, Offline | State column: dot and the word | Dot on the avatar; "needs you" is also a word on the row; an offline machine's rows turn quiet | Dot on the mark; needs you and offline rise to the sentence | Normal, Machine offline |
| 23 | Supervisor name | Supervisor column | Row | Chip | All panels |
| 24–25 | Crown, and its 320ms settle | After the name | After the name | After the name | All cassy panels |
| 26 | Machine name | Under the name | The machine line, once; not on the row | Second line of the chip | All panels |
| 27–28 | "passes in 3 min"; amber under two minutes | Under the machine name | The word beside the name | The sentence | Crown handoff |
| 29 | Codename and "Most recent" for two sessions on one machine | Codename in mono after the machine name; "recent" under the newer row's time | Codename in mono as the row's word, then "most recent" | Codename in mono in place of the machine name on the chip | Not drawn |
| 30 | Standby | State column reads "Standby" | The row's word | Second line of the chip; the sentence when every row is parked | Idle |
| 31–32 | Last activity; amber when the row needs you | Last column | End of the row | Second line of the chip, never amber: the card edge and the dot carry it | All panels |
| 33–34 | Unread count; amber dot for a waiting ask | Last column, under the time | End of the row | Right side of the chip | Normal |
| 35 | Open conversation: violet edge | Left edge of the grid row | Left edge of the row | Outline of the chip | Not drawn |
| 36–38 | Supervisor behind the installed build, inside the update window | Build column: the new version with "loading", or the old version with "next" | Row word "loading" or "next"; the machine line counts "1 of 2" | Not on the card. The line above the cards counts per machine; a reloading chip says "reloading" | Mid-update |
| 36–38 | The same, after the window | Build column: the old version with "reload" in amber text | Row word "still on 4.74.2 · Reload" | The sentence: "fierce-pelican-9 is still on 4.74.2", with Reload as the card's action | Not drawn |
| 37 | Build truly cannot be read, no install in progress | Build column: "–" with "not read" | Row word "build not read" | Second line of the chip | Not drawn |
| 39 | Current build and when it loaded | Build column, always visible | Version once on the machine line; "loaded 9:01 AM" as the row word during a window, in the row's title text otherwise | The chip's title text only | All panels |
| 40–41 | No build shown; "Last known" | Build column keeps the version with "last known" | The machine line: "offline since 9:02 AM · 2 last known" | The sentence, and "last known" on each chip | Machine offline |
| 42 | Ended, workers stopped, still alive | State column "Ended" with the stopped count; survivors in the caption line | The row's word | Second line of the chip | Not drawn |
| 43–44 | Waiting for supervisor; reconnecting and its variants | Second line of the State column, in place of the worker count | The row's word | Second line of the chip; the sentence when every row is affected | Not drawn |
| 45 | Draft | The word "draft" under the time; the text shows when the row opens | The row's word: "draft: …" | The word "draft" on the chip | Not drawn |
| 46–49 | Reload Cassy, its progress, its confirmation, or the reason it is unavailable | Opens under the row, as today | Opens under the row, as today | Opens from the chip; after the window it is also the card's one action | Not drawn |
| 50 | Resume | Under the row; at the card foot when the card has one row | Same | The card's one action | Idle |
| 51–52 | Bestow and its confirmation | With the row's other controls when the row opens. While a countdown shows, one "Pass crown…" at the card foot opens the same confirmation | Same | Same, beside the sentence | Crown handoff |
| 53–54 | End session; "ended" notice | In the row's place, as today | In the row's place, as today | In the chip's place | Not drawn |
| 55 | Crown line when the holder is not listed | A grid row with the crown, the holder and its machine; State and Build read "not listed" | A quiet row under the holder's machine line, or a last line "crown · name on machine" when that machine is not on the card | A line under the chips; the sentence when the crown is passing | Not drawn |
| 56–58 | Needs you section, filters, empty filter | Outside the card, unchanged | Outside the card, unchanged | Outside the card, unchanged; the card's sentence repeats the question | Not drawn |
| 59 | Skeleton rows | Unchanged | Unchanged | Unchanged | Not drawn |

Two changes apply to all three and are not seats: the label "Build unverified" is never shown during an update window, and the blocked count is never red.

## What the concepts need that the hub does not send yet

All three concepts read the same data as today, plus one new fact.

- **Needed: when the binary was installed on a machine.** With it Commander can say "Updating to 4.75.0, started 8:59 AM" for a bounded window, and switch to an honest "Reload needed" when a supervisor is still behind after that window. The hub already reads the installed file's change time to tell builds apart (`skew:397-401`); it does not publish it. Until it does, a concept can start the window at the first reload it sees (`hub:820-822`), which misses the first minute or two.
- **Derived, no new data:** how many of a machine's live supervisors run the installed build (rows 36–39), and whether its hub does (row 8).
- **Not available, so not drawn:** who receives the crown next, and how long a reload will take.

Limits: nothing was run against a live hub for this inventory. Row numbers are stable for cross-reference from the concepts page and the comparison.
