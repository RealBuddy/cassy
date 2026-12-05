# Commander New session: comparison and pick

Audience: the operator, choosing which concept to build.
Drawn in [the concepts page](2026-12-05-new-session-concepts.html). What is wrong today is in [the critique](2026-12-05-new-session-critique.md); every state and its seat in each concept is in [the inventory](2026-12-05-new-session-states.md). Captures of the page on a phone and a desktop, in light and dark, are in [2026-12-05-new-session/concepts](2026-12-05-new-session/concepts/).

**Pick: A · Plan rows.** Most starts change nothing but the project. Plan rows is the only concept built on that: it shows the plan, asks for the project, and opens another choice only when asked. It is the same sheet on a phone and on a desktop.

**Was:** on a phone the first project sits 465px down an 844px screen, the form runs 1,776px, the plan is on screen three times, and a refusal swaps the form for a smaller sheet that hands the operator a command. **Now, in all three concepts:** no command text, never more than one violet button on a sheet, a refusal stays on the form beside the choice it belongs to, the worker count is a stepper, and the plan is stated once.

## The three, side by side

Positions and lengths are the phone form of each sheet at 390×844, measured headless from the concepts page. Presses are counted from the drawings.

| Question | A · Plan rows | B · Steps | C · Side by side |
| --- | --- | --- | --- |
| Presses on the usual path, from open to started | 2: a project, then Start | 4: a project, Next, Next, Start | 2: a project, then Start |
| Where the first project sits on a phone (today 465px down) | 191px | 254px | 191px |
| Sheet length on a phone, just opened (today 1,776px, more than two screens) | 758px | 637px | 1,021px |
| Sheet length on a phone, ready to start | 466px | 548px | 1,042px |
| How often the plan is stated (today 3 times) | Once: the rows are the plan | Once, in the rail, a word per step | Once: the chosen rows |
| Where a refused account shows (today a different sheet) | On the Supervisor row, with its two buttons | Back on step 2, marked in the rail | Above the account list |
| Where a machine problem shows | The machine line | The machine line | The machine line |
| Changing the account | Change opens the row in place | Back to step 2 | Always on screen |
| Same layout on phone and desktop | Yes | Yes | No: two columns become one long one |
| What Commander has to build | Rows that open one at a time | Step state, a rail, Back and Next | A restyle of today's form |
| Weakest point | The account list is one press away | Two extra presses on every start, and the whole plan is never on one screen | The longest sheet on a phone, and a fourth of it is settings most starts never touch |

## Why not the other two

- **Steps** is the shortest sheet when it opens and the easiest to read on a phone, and it charges for that on every start: two presses of Next that choose nothing when the defaults are right. The plan is never on one screen until the session is already starting.
- **Side by side** is the cheapest to build and shows everything at once on a desktop. On a phone it is 1,021px against 758px, still longer than one screen, and the account list sits in front of every start although most starts never change it. It repairs today's sheet without changing what the sheet asks.

## What Plan rows should take from them

- From Side by side: on a wide desktop the open row can sit beside the plan, so the plan never moves while a choice is open.
- From Steps: nothing structural. On a phone the open Project row may take the full height of the sheet, which is what step 1 does.
- Already shared by all three, and worth shipping first on today's layout: the stepper for workers, Start as the only filled button, the refusal as a note beside its choice, and every instruction to run a command removed.

## Cost and open questions

- **Three buttons need the hub to do something it does not do today.** The hub's routes at `ecfc0f1e77` are listed in `cas-cli/src/hub/server.rs:162-304`:
  - "Sign in to {account}": the hub starts the provider's sign-in on the machine and hands Commander the link. No route starts one. The account operations are remove, disable, enable, rename and set default (`cas-cli/src/hub/accounts.rs:49`).
  - "Start the gateway": the hub starts its home gateway. `/v1/accounts/gateway` only reads it (`cas-cli/src/hub/account_routes.rs:164`).
  - "Check {machine}": the hub checks that it can start a session and answers in plain words. `/v1/diagnostics` exists and reports the network status and the session count (`cas-cli/src/hub/server.rs:899-950`), not whether a supervisor can start.
- **Until those exist,** each button can open the place where the work is done today: the Accounts panel for a sign-in, the Pair a machine dialog for a pairing. The sheet still shows no command.
- **Already there:** "Allow starting sessions" (`hub-web/src/launch-session.ts:859`), "Try again", "Use {other account}" and "Use direct" need nothing new.
- **Commander:** `hub-web/src/launch-session.ts` keeps its data loading and its refusal codes. The four views become one form with rows that open, the refusal copy is rewritten without commands, and each refusal code is given the row it belongs to. `hub-web/DESIGN.md` gains two rules: Commander copy carries no command, and a dialog keeps one primary button.
- **Open:**
  - The Pair a machine dialog still prints a command. It is a separate surface, and the rule applies to it too.
  - The machine's raw refusal message (inventory row 129) has no seat in any concept. Either "Check {machine}" replaces it, or it stays behind a "Details" line.
  - What the Project row says on a machine with no projects and nothing to browse (inventory row 26), now that it may not say "run Cassy on the machine".
  - Whether the sheet should remember the last worker count for each project.
  - The account's longer recommendation reason (inventory rows 55-57) is dropped from the sheet. If the operator misses it, it belongs in the Accounts panel.

## Next step

Build Plan rows on the existing sheet's data with the shared rules, with each new button opening the place where its work is done today. Then add the three hub capabilities, sign-in first: it removes two of the three printed commands.

Limits: nothing here was run against a live hub. Today's sheet is a headless capture of the production code with fixture data. The presses are counted from the drawings and were not measured on a build. The concepts are static drawings: focus order, keyboard use and screen-reader output were designed to the platform rules in the critique and have not been tested. No effort estimate was made.
