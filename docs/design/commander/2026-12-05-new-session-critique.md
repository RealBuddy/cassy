# Commander New session: what reads as unprofessional today

Audience: the operator, then whoever builds the replacement.
Captured headless from the production sheet at source tree `ecfc0f1e77` on December 5, 2026, at 1280×800 and 390×844, in light and dark, against a fixture host. Every state the sheet can show is in [the inventory](2026-12-05-new-session-states.md). The three replacements are drawn in [the concepts page](2026-12-05-new-session-concepts.html).

**Verdict:** the sheet states one plan three times, spends more than half a phone screen before the first choice, and answers every refusal by taking the form away and showing a small red box, often with a command to type.

**Was:** on a phone the first project sits 465px down an 844px screen and the form runs 1,776px, more than two screens. The plan is on screen three times. The sheet changes height between views, from 736px to 318px on desktop. Four places hand the operator a command. **Now, in all three concepts:** the plan is stated once, every remedy is a button, errors stay beside the choice they belong to, and the sheet keeps one size.

The rule from the operator, December 5: Commander never tells the operator to type a command; an action is a button.

Paths are relative to the repo root. `ls` is `hub-web/src/launch-session.ts`, `am` is `hub-web/src/account-meters.ts`, `uc` is `hub-web/src/account-usage-check.ts`, `css` is `hub-web/src/styles.css`. The numbers 1 to 15 are stable; the concepts page and the comparison refer to them.

## The same thing said several times

### 1. The plan is stated three times

With pulse-card chosen, the form says so in the plan strip at the top, in the tinted row of the list, and in the line beside Start. The supervisor and the worker count get the same treatment: strip, tile or field, and Start line. The project's name is on the form 4 times, counting its path.

Where: plan strip (`ls:333`, `ls:688-705`), Start line (`ls:135-138`, `ls:945-947`).

<img src="2026-12-05-new-session/today/today-form-chosen-phone-light.png" alt="Phone, light. The plan strip names pulse-card, the account and 3 workers; the list row for pulse-card is tinted; the bar at the foot reads pulse-card, Claude, 3 workers via gateway." width="390">

### 9. Starting says the whole plan a fourth time, as one long sentence

The starting view sets a 15-word sentence in the display serif at 21px: project, supervisor, account in brackets, worker count, route and machine, with "workers" twice in a row. A mono "0 s" hangs off its last word. On a phone it wraps to four lines.

Where: `ls:141-146`, `ls:974`, `ls:1023-1029`, `css:2926-2927`.

<img src="2026-12-05-new-session/today/today-starting-desktop-light.png" alt="Desktop, light. A short sheet with one serif sentence that starts Starting pulse-card with Claude and ends on soundwave, then 0 s in small mono type. One Close button." width="640">

<img src="2026-12-05-new-session/today/today-starting-phone-dark.png" alt="Phone, dark. The same sentence wraps to four lines with 0 s after the last word. The Close bar sits in the upper half and the rest of the screen is empty." width="390">

## Layout and order

### 2. On a phone, more than half the first screen is spent before the first choice

The machine select, the three-line plan strip, the "Project" legend, the tabs and the filter come first. The first project row starts at 465px of 844. The first row that can be chosen starts at 565px, because the row above it is a running project. The whole form is 1776px in an 810px window: 2.2 screens. Supervisor starts at 815px, Account at 930px, Workers at 1470px and the route at 1571px.

Where: `ls:331`, `ls:333`, `ls:335-341`.

<img src="2026-12-05-new-session/today/today-form-empty-phone-dark.png" alt="Phone, dark, nothing chosen. Machine select, then a plan strip reading Choose a project, support@gabber.studio and Supervisor alone, then the Project legend, two tabs and the filter. The first project row begins past the middle of the screen." width="390">

### 3. The action bar is a slab that floats over the content

The bar is an opaque tinted box set in from the sheet's edges. Rows run under it: on desktop the third account is cut off behind it and a "W" from the Workers label shows below its left corner. On a phone it covers the supervisor tiles. The design record says a dialog's bar is a light frost with a hairline, and the sheet itself when nothing scrolls under it (`hub-web/DESIGN.md:280`). The sheet overrides that with a solid fill (`css:2938`). The bar covers 694 to 751px on desktop and 738 to 827px on a phone.

<img src="2026-12-05-new-session/today/today-form-chosen-desktop-dark.png" alt="Desktop, dark. The bar with the Start line, Cancel and Start sits over the lists. The third account row and the last project row are cut off behind it." width="640">

<img src="2026-12-05-new-session/today/today-browse-phone-light.png" alt="Phone, light, Browse tab. The bar covers the lower half of the Claude, Codex and Grok tiles." width="390">

### 4. On desktop, Workers and the route sit under the project list, below the fold

The markup order is supervisor, account, workers, route (`ls:350-353`). On a wide screen the style sheet moves Workers and the route to the left column, under the project list (`css:2959`); at middle widths it uses a third arrangement (`css:2867`). Workers starts at 740px, behind the bar that covers 694 to 751px. The route starts at 844px, past the bottom of the 800px window. Neither is seen until the operator scrolls. Reading order and tab order no longer match what is on screen.

<img src="2026-12-05-new-session/today/today-account-logged-out-desktop-light.png" alt="Desktop, light, scrolled down. Workers and Workers' model traffic sit in the left column under the project list. The right column holds the accounts." width="640">

### 10. The machine is a full-width select above everything

Most operators have one or two machines. Its label and select take about 60px at the top of the form at full width: 846px on desktop for one word. A machine's state is hidden inside its option text ("soundwave · reconnecting"), and the same fact is said again in a paragraph where the project list should be.

Where: `ls:331`, `ls:208-213`, `ls:779-781`, `ls:883-887`.

<img src="2026-12-05-new-session/today/today-offline-phone-dark.png" alt="Phone, dark. The machine select reads soundwave · reconnecting. Under the filter a paragraph says Lost connection to soundwave. Reconnecting… Start is dimmed." width="390">

### 14. The permission view leaves most of a phone screen empty

When a pairing cannot start sessions, the form is replaced by two paragraphs, a three-line command and a Copy button. The Close bar ends 526px down an 844px screen. The 318px under it are blank. The view has no primary action.

Where: `ls:358-365`, `ls:830-848`.

<img src="2026-12-05-new-session/today/today-grant-command-phone-light.png" alt="Phone, light. Two paragraphs, a three-line cas hub pair command, a Copy command button, a note, then a Close bar in the middle of the screen with empty sheet below." width="390">

## Rows and controls that do not line up

### 5. Account rows are ragged

Each row holds a name, a tag, a reason, two meters and a refresh button, and they do not share a grid. The "5H" and "WEEK" eyebrows float beside the bars. On desktop "77% left" runs straight into "WEEK" with no space. "in 2 h" hangs under each bar on its own line. The refresh button is a 32px circle beside 12px text (`css:3896`). "Recommended" is a filled pill (`css:3885`) and "Default" is plain grey text (`css:2881-2882`), though they are the same kind of fact.

Where: `ls:1123-1134`, `am:76-85`, `uc:36`.

<img src="2026-12-05-new-session/today/today-form-chosen-desktop-light.png" alt="Desktop, light. Three account rows. The first has a Recommended pill and a two-line reason; the second has Default in plain text. Under each, two small bars with 5H and WEEK labels, percentages and reset times on separate lines." width="640">

### 6. Supervisor tiles are uneven

Claude carries a second line, "Default", so its label sits higher than Codex and Grok in tiles of the same height. The hint under the tiles, "Which assistant runs the supervisor.", restates the legend "Supervisor". The capture under 5 shows both.

Where: `ls:327`, `ls:350`, `ls:801-805`, `css:2883`.

### 11. Workers is a free-text field for a number from 0 to 16

The field is labelled "Workers (optional)" with the placeholder "None" and a hint under it. It accepts any text. A wrong value is caught only when Start is pressed, and the message appears as a red paragraph at the foot of the left column, away from the field.

Where: `ls:352`, `ls:355`, `ls:262-267`, `ls:960-967`.

<img src="2026-12-05-new-session/today/today-invalid-workers-desktop-light.png" alt="Desktop, light, scrolled down. The Workers field holds 40. A red line at the foot of the left column reads Workers must be a whole number from 0 to 16. The bar reads pulse-card, Claude, no workers." width="640">

### 12. A running project sits in the pick list with a different row

A project that already has a session is listed among the choices with no radio, a third line ("Running · agile-hawk-33") and its own filled "Attach" button. The radio column is ragged, and the form shows two primary buttons at once, Attach and Start. The design record allows both today (`hub-web/DESIGN.md:284`).

Where: `ls:1097-1100`.

<img src="2026-12-05-new-session/today/today-accounts-loading-desktop-dark.png" alt="Desktop, dark. The first project row, cassy, has no radio and a filled Attach button. Start is filled too. The Account column holds only the words Loading accounts…" width="640">

### 13. Loading and leftover lines are bare text

While accounts load, the Account column is the words "Loading accounts…" over empty space, as in the capture under 12. Accounts that cannot be used are announced by an unstyled line, "1 not offered", under the list, as in the capture under 11.

Where: `ls:661`, `ls:675`.

## Errors and commands

### 7. A refusal throws the form away

When the machine refuses to start, the form is replaced by a smaller sheet: a box with a red left edge, the machine's raw message in a mono block, and two buttons. The only filled button says "Back". Back returns to the form with focus on the project filter, whichever choice the refusal was about. On desktop the sheet's height jumps from 736px (form) to 338px and 386px in the two refusals measured; starting is 318px and the permission view 443px. On a phone the bar starts 322px and 395px down the screen in those two refusals, with blank sheet below.

Where: `ls:371-375`, `ls:1033-1048`, `ls:481`, `ls:1080-1081`, `css:2928`.

<img src="2026-12-05-new-session/today/today-error-login-phone-dark.png" alt="Phone, dark. A red-edged box says the Claude account support@gabber.studio isn't logged in on soundwave, with the command cas claude login and a Copy button. Below it, the machine's message in mono. Close and a filled Back in the upper half; the rest of the screen is empty." width="390">

<img src="2026-12-05-new-session/today/today-error-doctor-desktop-light.png" alt="Desktop, light. A short sheet. The red-edged box says soundwave couldn't start the session somewhere that outlives its hub, and to check the hub service on the machine (cas doctor). Below it a systemd-run failure in mono. Close and a filled Back." width="640">

### 8. Commands in four places

The sheet tells the operator to type or copy a command in four places:

- The permission view prints a `cas hub pair` command with "Copy command" (`ls:361-362`, `ls:833-836`). Capture under 14.
- A logged-out account prints `cas claude login` with "Copy" (`ls:1139-1141`). Capture under 4, lower right.
- The logged-out refusal prints the same command (`ls:279`). First capture under 7.
- Six sentences name a command, a path setting or running Cassy on the machine: `cas doctor` (`ls:291`, `ls:295`, `ls:303`, `ls:1008`), "the hub service's PATH" (`ls:289`) and "Run Cassy in a project on the machine once" (`ls:903`). Second capture under 7.

The inventory tags 12 rows with a command and lists 12 more that send the operator elsewhere with no button.

### 15. A wrong worker count is contradicted by the sheet itself

In the capture under 11, repeated here, the field holds 40, the error is a red paragraph at the foot of the left column, and the Start bar says "no workers". The plan strip says "Workers · 0" in the same state. A value the sheet cannot read is counted as none (`ls:700-701`, `ls:946`, `ls:136`).

<img src="2026-12-05-new-session/today/today-invalid-workers-desktop-light.png" alt="Desktop, light. Workers field holds 40, a red error line sits at the foot of the column, and the bar beside Start reads no workers." width="640">

## Platform rules it breaks

Checked against the Modern Web Guidance references for dialogs, forms, validation and tabs. Lines are in `ls` unless named.

| Rule | What the sheet does | Where |
| --- | --- | --- |
| A set of fields that is submitted is a `<form>` with a submit button | No `<form>`. Every button is `type="button"`, so Enter never starts a session and the browser's own validation cannot run | `:328-377` |
| A button that is announced as disabled does nothing | Start is `aria-disabled="true"` at 42% opacity and still runs on a click, which then shows "Choose a project first." | `:356`, `:942`, `:479`, `:954-958`, `css:51` |
| A field states its own limits | Workers has `pattern="[0-9]*"`, which does not say 0 to 16; the range lives in script | `:352`, `:262-267` |
| An error sits beside its field and is tied to it | One shared red line at the foot of the form, with no `aria-invalid` and no description link | `:355`, `:960-966` |
| A required choice is marked | Project is required and nothing says so | `:334-335`, `:1101`, `:1148` |
| Tabs are real tabs or not tabs | A hand-rolled tablist. Arrowing between the two tabs discards the chosen project, and the selected tab changes weight, so the labels shift | `:336-347`, `:504-511`, `:727`, `:797`, `css:2828` |
| A group is named once and holds only its options | Each list is a `div role="radiogroup"` with its own label inside a fieldset that already has a legend, and it also holds the Attach button and the folder buttons | `:342`, `:346`, `:676`, `:1099`, `:922`, `:931` |
| One polite live region; none for loading text | Two live regions are rewritten on every keystroke in Workers, and each loading line is a third | `:333`, `:356`, `:502`, `:661`, `:890`, `:925` |
| An option's label is short | Each account's radio label wraps the name, tags, reason and both meters; each meter is an image with a long label of its own | `:1133`, `am:84` |
| A dialog's name is not repeated by its content | The form section is labelled by the dialog's title a second time | `:328`, `:332` |
| A search field has a visible label | The filter has a placeholder and an `aria-label` only | `:341` |
| How a dialog closes is chosen on purpose | No `closedby` and no `cancel` handler: Esc closes and a click outside does not, by default and not by decision | `:328`, `:467-512` |
| Help stays visible at every size; touch targets are at least 44px (`hub-web/DESIGN.md:240`) | Both hints are hidden on a landscape phone; the route's ⓘ is a 24px target | `css:2984`, `css:3873` |

The parallel standards audit of menus and tabs (findings TAB-08 to TAB-13) found the same tab problems: arrow keys between the tabs discard the chosen project (`launch-session.ts:727`) and the selected tab changes weight, so the labels shift (`styles.css:2828`).

## What is already right

- The sheet is a native `<dialog>` opened with `showModal()` (`ls:441`), named by its title (`ls:328`), and shown only while open (`css:1198`).
- Supervisor, account and route are fieldsets with legends and native radios (`ls:350-353`).
- Views that are not showing are `hidden`, so they are out of the tab order (`ls:823`).
- Rows are at least 48px tall, 52px on a phone (`css:2836`, `css:2941`).
- The scrolling area keeps its scroll to itself (`css:2813`).
- A gateway that is not ready disables its own radio and says why beside it (`ls:629`, `ls:639-640`).
- Progress is a rule and a count of seconds, with no spinner (`ls:1022-1029`).

Limits: nothing was run against a live hub. The captures use a fixture host with invented but realistic accounts, projects and gateway data, at 1x. Pixel positions were measured headless from the same build at 1280×800 and 390×844; a different project or account count moves them. Landscape and tablet widths were not captured.
