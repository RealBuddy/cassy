# Commander New session: every state, and when it shows

Audience: the operator and whoever builds the chosen New session concept.
Read from source tree `ecfc0f1e77` on December 5, 2026. Nothing here was changed; this is the inventory the three concepts in [the concepts page](2026-12-05-new-session-concepts.html) are held to. What reads as unprofessional in these states is in [the critique](2026-12-05-new-session-critique.md).

**Was:** the sheet can show 133 separate states across four views. 12 of them hand the operator a command to type or copy, and 34 sit in a view that takes the form away. **Now, as proposed:** every state below has one named seat in each of the three concepts, none of them carries a command, and the form stays on screen.

The rule from the operator, December 5: Commander never tells the operator to type a command; an action is a button. Rows that break it are tagged **CLI**.

Paths are relative to the repo root. `ls` is `hub-web/src/launch-session.ts`, `am` is `hub-web/src/account-meters.ts`, `uc` is `hub-web/src/account-usage-check.ts`, `css` is `hub-web/src/styles.css`.

Words in double quotes are the exact words on screen. Names in braces stand for a real value: `{machine}` is the machine's name, `{CLI}` is Claude, Codex or Grok, `{account}` is an account's name, `{project}` is a project's name. "Steady" means it stays until the underlying fact changes.

## 1. Opening and the machine

The sheet is one modal dialog with four views: the form, permission (`grant`), starting and error (`ls:317`, `ls:821-828`). Only one view shows at a time.

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 1 | The dialog opens with the title "New session" and a × button | `showModal()` (`ls:441`); title `<h2>` and close button (`ls:330`). It opens on the form (`ls:431`), or on the permission view when the chosen machine may not start sessions (`ls:537`) | Until closed |
| 2 | Which machine it opens on | The machine asked for; else the current machine if it may start sessions and is reachable; else the first machine like that; else the current machine if it may start sessions; else the first that may; else the current machine; else the first (`ls:428-430`) | Decided once per open |
| 3 | Supervisor, route, filter and worker count start from the defaults | Every open clears them (`ls:435-439`) | Once per open |
| 4 | "Machine" label over a native select that lists every paired machine | Two or more paired machines (`ls:331`, `ls:779-781`) | Form and permission views; hidden in starting and error (`ls:826-827`) |
| 5 | No machine picker. The form then names the machine nowhere: the plan strip and the Start line carry project, supervisor and workers only | One paired machine (`ls:781`); plan strip (`ls:688-705`), Start line (`ls:135-138`) | Steady |
| 6 | Picker option: the machine's name alone | The machine may start sessions and is reachable (`ls:210`). Reachable means its connection is unset, Live or Unsteady (`ls:202-205`) | Steady |
| 7 | Picker option: "{machine} · can't start sessions yet" | This browser's pairing lacks the session-launch permission (`ls:209`, `ls:194-196`) | Until the permission is granted |
| 8 | Picker option: "{machine} · can't reach", or the connection state in lower case, such as "{machine} · reconnecting" | The machine is not reachable (`ls:211-212`) | Until it reconnects |
| 9 | Choosing another machine clears the project, the account, the browse position and the tab, then loads that machine's projects and accounts | `ls:493`, `ls:518-542` | Each change |
| 10 | An open sheet follows connection changes: the picker is redrawn, and when reachability or the permission changed the machine is started over | `ls:550-565`. Only in the form and permission views (`ls:558`) | Each change |
| 11 | In place of the project list: "{machine} needs pairing again before it can start sessions." | The machine may start sessions, is not reachable, and its connection is Needs pairing (`ls:883-887`, `ls:221`). The filter is disabled (`ls:886`) and the Account step is hidden (`ls:657`) | Until it is paired again |
| 12 | In place of the project list: "This browser is blocking its connection to {machine}. Allow Local network access for this site; its projects load once it connects." | Same, connection Blocked by browser (`ls:223`) | Until the browser allows it |
| 13 | In place of the project list: "This browser can't connect to {machine}. Update your browser, then reload this page." | Same, connection Browser can't connect (`ls:224`) | Until the browser is updated |
| 14 | In place of the project list: "Can't reach {machine}", a dash, then "retrying. Its projects load once it's back." | Same, connection Can't reach · retrying (`ls:225`) | Until it answers |
| 15 | In place of the project list: "Connecting to {machine}… Its projects load once it's connected." | Same, connection Connecting or Idle (`ls:226`) | Seconds |
| 16 | In place of the project list: "Lost connection to {machine}. Its projects load once it's back." | Same, connection Unreachable (`ls:227`) | Until it answers |
| 17 | In place of the project list: "Lost connection to {machine}. Reconnecting… Its projects load once it's back." | Same, any other connection state (`ls:228`) | Until it answers |
| 18 | Focus on open goes to the project filter; to the title when the filter is disabled or hidden; in the permission view to Allow, else to Copy command | `ls:1072-1086` | Once per open, and again after Back |
| 19 | Closing: ×, Cancel or Close, or Esc. Loads are cancelled, the elapsed count stops and focus returns to the control that opened the sheet | `ls:478`, `ls:445-450`, `ls:468-473`. Esc is the dialog's native behaviour: the source sets no `closedby` and no `cancel` handler | At once |

## 2. Project

A fieldset with the legend "Project" (`ls:334-335`). Nothing marks it as required.

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 20 | Tabs "Known projects" and "Browse" | The machine reports at least one folder to browse (`ls:336-339`, `ls:788-792`). With none, the tab strip is hidden | Steady |
| 21 | Switching tabs discards the chosen project. Left and Right arrows switch tabs too | `ls:724-727`, `ls:504-511` | Each switch |
| 22 | Filter field with the placeholder "Filter projects" | `ls:341`. Every typed word must appear in the name or the path (`ls:252-259`). Disabled while the machine is offline, loading or failed (`ls:886`, `ls:891`, `ls:896`) | Steady |
| 23 | "Loading projects…" | The project list is not loaded yet (`ls:889-892`) | Until the machine answers |
| 24 | "Couldn't load {machine}'s projects." followed by the error's own message. No button retries it | The request failed (`ls:894-897`, `ls:717`). Only choosing the machine again or reopening the sheet reloads (`ls:541`) | Until reloaded |
| 25 | "No projects on this machine yet. Browse to find one." | No known projects; folders to browse exist (`ls:902-903`) | Steady |
| 26 | **CLI** "No projects on this machine yet. Run Cassy in a project on the machine once and it appears here." | No known projects and nothing to browse (`ls:903`) | Steady |
| 27 | "No project matches “{query}”." | The filter matches nothing (`ls:906-908`) | While the filter holds |
| 28 | Project row: radio, name, path in mono. Most recently used first | `ls:1101`; order (`ls:247-249`, `ls:714`) | Steady |
| 29 | Chosen row: tinted, with an edge | Radio checked (`ls:814-818`). Choosing reloads the accounts for that project with the account back on its default (`ls:766-770`, `ls:580-583`) and clears the invalid line (`ls:772`) | Until another is chosen |
| 30 | Running project row: name, path, a green dot with "Running · {codename}", and a primary "Attach" button. No radio | The project already has a session (`ls:1097-1100`). Attach closes the sheet and opens that session (`ls:486-487`, `ls:1050-1057`) | While the session runs |
| 31 | Browse, nothing opened: the line "Choose where to look" over one row per folder root (name, path, ›) | Browse tab, several roots, none opened (`ls:921-923`, `ls:1152`). A single root opens straight away (`ls:729-732`) | Until a root is opened |
| 32 | Browse crumbs: "All" (with several roots), the root, then each folder; the last one is plain text | `ls:1151-1164` | While browsing |
| 33 | "Opening folder…" | A folder is loading (`ls:925`, `ls:750`) | Until the machine answers |
| 34 | "Couldn't open that folder." followed by the error's own message | The folder request failed (`ls:926`, `ls:761`) | Until another folder is opened |
| 35 | Folder row: name, "Folder", ›. A button, not a choice | The entry is not a project (`ls:931`). Opening it discards the chosen project (`ls:488-489`, `ls:739`) | Steady |
| 36 | Project folder row: radio, name, "Project folder" | The entry can start a session (`ls:929-930`, `ls:1145-1148`) | Steady |
| 37 | "No folders here." | The folder is empty (`ls:932`) | Steady |
| 38 | "Showing the first {N} folders. Open a folder to narrow it down." | The machine cut the listing short (`ls:933`) | Steady |

## 3. Supervisor

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 39 | Legend "Supervisor" over three radio tiles: Claude, Codex, Grok | `ls:25-29`, `ls:327`, `ls:350` | Steady |
| 40 | "Default" as a second line inside one tile | The tile is the machine's default supervisor, or Claude when the machine names none this build offers (`ls:801-805`, `ls:241-244`) | Steady |
| 41 | Preselected tile: the machine's default | Until the operator picks one (`ls:535`); a picked one survives a machine restart-over (`ls:494`, `ls:562-564`) and is dropped on the next open (`ls:435`) | Per open |
| 42 | Hint "Which assistant runs the supervisor." | `ls:350`. Hidden on a landscape phone (`css:2977`, `css:2984`) | Steady |
| 43 | Picking a tile moves the account to that supervisor's default and redraws the Account step | `ls:494` | Each change |

## 4. Account

What the step shows is decided in `accountStep` (`ls:116-132`) and drawn in `renderAccounts` (`ls:650-679`).

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 44 | No Account step | Grok (`ls:91`, `ls:117`); the supervisor is not installed on the machine (`ls:123`); the machine is not reachable (`ls:657`) | Steady |
| 45 | "Loading accounts…" | Accounts not loaded yet (`ls:119`, `ls:661`). They load on open (`ls:541`), again when a project is chosen (`ls:770`), on Try again (`ls:483`), after three kinds of refusal (`ls:991`) and when the machine's accounts change (`ls:576-578`) | Until the machine answers |
| 46 | "Couldn't list {CLI} accounts on {machine}. The session uses the machine's default account." with a "Try again" button | The request failed (`ls:121`, `ls:591-593`, `ls:662-664`) | Until Try again succeeds |
| 47 | "{CLI}'s default account isn't logged in on {machine}. The session uses the machine's default account." with "Try again" | The machine reports `not_logged_in` for the supervisor (`ls:125`, `ls:128`) | Until fixed on the machine |
| 48 | "The {CLI} account the hub is set to use doesn't exist on {machine}. The session uses the machine's default account." with "Try again" | The machine reports `profile_missing` (`ls:126`) | Until fixed on the machine |
| 49 | "{machine} couldn't check {CLI}'s accounts. The session uses the machine's default account." with "Try again" | Any other error from the machine (`ls:127`) | Until Try again succeeds |
| 50 | "No {CLI} accounts found on {machine}. The session uses the machine's default account." with "Try again" | The list is empty (`ls:130`) | Until an account exists |
| 51 | Account list: one radio row per account that is logged in and is not a duplicate | `ls:666`, `ls:67`, `ls:676`, row (`ls:1123-1134`) | Steady |
| 52 | Preselected account: the recommended one, else the default, else the first that is logged in | `ls:94-97`, `ls:597` | Until the operator picks |
| 53 | "Recommended" as a pill beside the name | The machine recommends this account (`ls:1126`) | Steady |
| 54 | "Default" as plain text beside the name | It is the machine's default account (`ls:1133`) | Steady |
| 55 | Reason line under the recommended account, such as "Week resets in 31 h. Soonest here, so it's used before it expires." | Recommended, with usage windows or a fresh check (`ls:672-673`, `am:108-129`). Endings: "Only login here." (`am:119`), "Soonest here, so it's used before it expires." (`am:120`), "Sooner login is under the floor." (`am:121`), "Sooner login is excluded: {reason}." (`am:122`), "{account} resets sooner, but its read is {age}." (`am:124`), "{account} resets sooner by {machine}'s check, which the recommender didn't use." (`am:125`), "{account} resets sooner ({when}) on this read, newer than the recommender's." (`am:126`). An older hub's own sentence is shown as sent (`ls:673`) | Steady |
| 56 | Reason line opens "Only {N}% left; resets {when}." | The recommended account has under 20% left in its tightest window (`am:98`, `am:115-116`) | Steady |
| 57 | Reason line "No weekly reading to rank by" | The recommended account has no weekly reading (`am:110`) | Steady |
| 58 | Line under another account, such as "9% week left, under the 15% floor" | The machine excluded it from the recommendation (`ls:1127-1129`, `am:147-153`) | Steady |
| 59 | Two meters per row, "5h" and "Week": a bar, "{N}% left" and "in 2 h" | A current reading (`ls:1131`, `am:79-84`). Its tone is `low` under 25% left and `crit` under 10% (`am:69`) | Steady |
| 60 | Meter reads "≤ {N}% left" with "read 3 h ago" | The reading is older than 60 minutes (`am:15`, `am:50`, `am:80-81`, `am:33-38`) | Until refreshed |
| 61 | Muted meter with "{machine}'s check" and its age | The numbers come from this machine's own ↻ check while a hub is configured (`ls:1119`, `am:60`, `am:64`) | Until the hub's next read |
| 62 | Meter reads "Unknown · reset since last read" | The window's reset time has passed since the read (`am:55`, `am:86`) | Until refreshed |
| 63 | Meter reads "Unknown" | The used share is missing or out of range (`am:57`, `am:86`) | Until refreshed |
| 64 | Meter reads "Not reported" | The provider sent no such window (`am:53`, `am:86`) | Steady |
| 65 | Meter is a dash | The hub that holds the shared numbers is unreachable (`am:48`, `am:86-88`) | Until the hub answers |
| 66 | Text in place of meters: "Not on the hub · {N}% 5h, {N}% week left, read {age}" | The account is not on the hub and no ↻ check ran (`ls:1130`, `am:135-139`) | Until checked |
| 67 | The hub's own usage sentence in place of meters | No windows, but a usage text was sent (`ls:1132`) | Steady |
| 68 | ↻ button on every row, named "Check usage for {account}" | `uc:36`. It never changes the chosen account (`uc:28`) | Steady |
| 69 | ↻ busy and disabled; status "Refreshing usage" | A check is running (`uc:34`, `uc:36`, `uc:55`) | Until it returns |
| 70 | Status "Usage refreshed", with the hub's reason when it sends one | The check returned (`uc:34`, `uc:59`) | Until the sheet closes or reopens (`ls:425`, `ls:448`) |
| 71 | Status "Usage check is rate-limited. Try again shortly." | The hub answered 429 (`uc:12`) | Until the next check |
| 72 | Status "Could not check usage. Try again.", or the hub's own detail | The check failed (`uc:13-15`, `uc:62`) | Until the next check |
| 73 | Disclosure "{N} not offered" under the list | At least one account is logged out or a duplicate (`ls:667`, `ls:675`, `ls:67`) | Steady |
| 74 | **CLI** Inside it, a logged-out account: its name, "Logged out. Log in on the machine:", the command `cas {cli} login {account}` and a "Copy" button | `ls:1139-1142`, `ls:99-103` | Until logged in on the machine |
| 75 | Inside it, a duplicate: its name and the hub's reason, which opens "duplicate of" | `ls:1141`, `ls:67` | Steady |
| 76 | "No {CLI} account here can start a session." | Accounts exist and none is offered (`ls:676`) | Until one logs in |

## 5. Workers

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 77 | Label "Workers (optional)" over a text field with the placeholder "None", then "Up to 16. None starts the supervisor alone." | `ls:352`. Empty on every open (`ls:438`). The hint is hidden on a landscape phone (`css:2984`) | Steady |
| 78 | Field left empty: no worker count is sent and the machine starts the supervisor alone | `ls:262-264`, `ls:973` | Steady |
| 79 | A whole number from 0 to 16 is accepted as typed | `ls:265-266` | Steady |
| 80 | "Workers must be a whole number from 0 to 16." in the red line at the foot of the form; focus returns to the field | Start pressed with anything else in the field (`ls:265`, `ls:960-966`, `ls:355`). Nothing checks the field before Start | Until the next keystroke in the field (`ls:502`) |
| 81 | While the field holds a wrong value, the plan strip reads "Workers · 0" and the Start line reads "no workers" | A value that does not parse counts as none (`ls:700-701`, `ls:946`, `ls:136`) | While the value is wrong |

## 6. Worker route

Decided in `routeStep` (`ls:78-88`), drawn in `renderRoute` (`ls:621-642`). The worker count plays no part: the step shows with no workers too (`ls:616-618`).

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 82 | No route step | The machine's hub is too old to offer the choice, the accounts are not loaded, or no project is chosen (`ls:617`, `ls:79`, `ls:625`) | Until a project is chosen |
| 83 | Legend "Workers' model traffic" over two radio tiles: "Direct" and "Home gateway" | `ls:353`. Preselected: the operator's pick, else what the project is set to (`ls:80`) | Steady |
| 84 | Scope line, such as "Home gateway moves Claude workers. The supervisor and other workers stay direct." | `ls:81-83`, `ls:632`. It names every supervisor type the gateway serves, or says "No workers" | Steady |
| 85 | ⓘ disclosure "About the home gateway": "Workers keep their own account for hooks and sessions; the hub picks which of its accounts serves each request. If the hub isn't ready when a worker starts, that worker starts direct and says so." | Gateway available and chosen (`ls:85`, `ls:636-638`, `ls:353`). The ⓘ is 24px across (`css:3873`) | While Home gateway is chosen |
| 86 | Gateway not ready: the Home gateway tile is disabled, Direct is chosen, and a line reads "The home gateway isn't ready on {machine}: {reason}." | The machine reports the gateway unavailable (`ls:80`, `ls:84`, `ls:629-630`, `ls:639-640`) | Until the gateway is up |

## 7. Plan strip and Start bar

The plan strip sits above every control (`ls:333`) and the Start bar is pinned to the foot (`ls:356`). Both are announced as they change (`aria-live`).

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 87 | Plan strip, first cell: "PROJECT" over the project's name, or "Choose a project" | `ls:693` | Steady |
| 88 | Plan strip, second cell: "SUPERVISOR · {CLI}" over the account's name, or "Machine default account", or "One account" for Grok | `ls:695-696`, `ls:681-685` | Steady |
| 89 | Under it, one capacity line such as "77% 5h left · 62% week left · 5h resets in 2 h"; "hub unreachable"; or the "Not on the hub" line | The chosen account has windows or a check (`ls:697-699`, `am:158-167`, `am:135-139`) | Steady |
| 90 | Plan strip, third cell: "WORKERS · {N}" over "Supervisor alone", "Through the home gateway" or "Direct" | `ls:700-704` | Steady |
| 91 | Start bar line "Choose a project to start." | No project chosen (`ls:945-947`) | Until a project is chosen |
| 92 | Start bar line such as "pulse-card · Claude · 3 workers via gateway"; ends "1 worker", "{N} workers" or "no workers" | A project is chosen (`ls:135-138`, `ls:945-946`) | Steady |
| 93 | Start at 42% opacity and announced as disabled. It still answers a click | No project chosen, or the machine cannot start one now (`ls:356`, `ls:941-942`, `css:51`, `ls:479`) | Until a project is chosen |
| 94 | "Choose a project first." in the red line at the foot of the form | Start pressed with no project (`ls:954-958`) | Until a project is chosen (`ls:772`) |
| 95 | "Cancel" closes the sheet | `ls:356`, `ls:478` | At once |

## 8. Permission to start sessions

A view that replaces the form (`ls:358-365`), drawn in `renderGrant` (`ls:830-848`). The machine picker stays above it (`ls:827`).

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 96 | The permission view shows in place of the form | The chosen machine's pairing lacks the session-launch permission (`ls:537`), or Start was refused with a 403 that is `scope_denied` or carries no code (`ls:983-987`) | Until allowed |
| 97 | "Allow starting sessions on {machine} from this browser." with the primary button "Allow starting sessions on {machine}" | The pairing already holds the three control permissions (`ls:837-839`, `ls:846`, `hub-web/src/pairing-scopes.ts:80-84`) | Until pressed |
| 98 | "Re-pairing {machine} didn't keep starting sessions. Allow it again from this browser." with the same button | Same, after a re-pair dropped the permission (`ls:844-845`, `ls:164-165`) | Until pressed |
| 99 | Allow pressed: the button is disabled, then the form loads for that machine | `ls:850-863`, `ls:874` | Until the machine answers |
| 100 | A red-edged alert with the machine's message, or "Could not enable session launch."; it takes focus | The grant failed (`ls:864-873`, `css:2924`). A 403 also switches to the invitation variant below (`ls:866`) | Until the machine is chosen again (`ls:519-522`) |
| 101 | Invitation variant, lead: "This browser can't start sessions on {machine} yet. Pair with a control invitation to allow it." | The pairing lacks a control permission, or the grant answered 403 (`ls:837`, `ls:847`). No Allow button (`ls:838`); Close is the only button (`ls:364`) | Until paired again |
| 102 | **CLI** "Starting sessions is a separate permission this browser asks for once per machine. Run this on the machine, then open the link it prints in this browser." over the command `cas hub pair --origin {origin} --scopes {scopes}` and a "Copy command" button | Same variant (`ls:361-362`, `ls:833-836`, `ls:840-841`, `hub-web/src/pairing-scopes.ts:160`, `hub-web/src/pairing-scopes.ts:168-170`) | Until paired again |
| 103 | "The link re-pairs this browser with the machine: what it can do now is kept, and starting sessions is added." | Same variant (`ls:363`, `ls:842`) | Until paired again |

## 9. Starting

A view that replaces the form (`ls:366-370`). The machine picker is hidden (`ls:826`).

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 104 | One sentence in the display serif under a 3px rule, such as "Starting {project} with Claude ({account}) and 3 workers, workers via the home gateway, on {machine}…" | Start pressed with a project and a valid worker count (`ls:974`, `ls:141-146`, `ls:1016-1019`, `css:2925-2926`) | Until the session lands or is refused |
| 105 | Elapsed seconds in mono at the end of that sentence: "0 s", "1 s" | `ls:1023-1029`, `css:2927` | Ticks each second |
| 106 | "Asking {machine} to start it." | The request is on its way (`ls:974`) | Until the machine answers |
| 107 | "Waiting for the {project} supervisor to come up on {machine}." | The machine accepted (`ls:998`). Commander then asks once a second whether the session is listed (`ls:324`, `ls:1000-1012`) | Up to 90 seconds (`ls:323`) |
| 108 | "You can close this. The session keeps starting on the machine and appears in your conversations." with a "Close" button | `ls:368-369`. Close has focus (`ls:1030`) | While starting |
| 109 | The sheet closes and the session's conversation opens | The machine attached to an existing session (`ls:995`), or the new session is listed (`ls:1004`); `ls:1050-1057` | At once |

## 10. Refusals

A view that replaces the form (`ls:371-375`), filled by `showError` (`ls:1033-1048`) from `launchErrorCopy` (`ls:274-315`). Each row below is a heading in semibold and one line of advice inside a red-edged box (`css:2928`). The buttons are always "Close" and a primary "Back" (`ls:374`). Back has focus (`ls:1047`), returns to the form and puts focus on the project filter (`ls:481`, `ls:1080-1081`), whichever choice the refusal was about. The machine picker is hidden (`ls:826`).

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 110 | **CLI** "The {CLI} account {account} isn't logged in on {machine}." / "Run this on {machine}, or pick another account, then start again." with the command `cas {cli} login {account}` and "Copy" | `not_logged_in` with a chosen account (`ls:276-279`, `ls:1038-1043`) | Until Back or Close |
| 111 | "The home gateway isn't ready on {machine}." / "Choose Direct, or start the hub on the machine, then start again." | `gateway_unavailable` (`ls:282-283`) | Until Back or Close |
| 112 | "{machine} doesn't know that worker route." / "Choose Direct, or update Cassy on the machine." | `invalid_routing` (`ls:284-285`) | Until Back or Close |
| 113 | "That {CLI} account isn't on {machine} any more." / "The account list has been refreshed. Pick another account, then start again." | `invalid_profile` (`ls:286-287`) | Until Back or Close |
| 114 | **CLI** "{CLI} isn't installed where {machine}'s hub can find it." / "Install {CLI} on {machine}, or add it to the hub service's PATH, then start again." | `cli_missing` (`ls:288-289`) | Until Back or Close |
| 115 | **CLI** "The {CLI} account the hub is set to use doesn't exist on {machine}." / "Check the hub's launch profile for {CLI} on {machine} (cas doctor shows it), then start again." | `profile_missing` (`ls:290-291`) | Until Back or Close |
| 116 | "{CLI} isn't logged in on {machine}." / "Log in to {CLI} on {machine}, then start again." | `not_logged_in` with no chosen account (`ls:292-293`) | Until Back or Close |
| 117 | **CLI** "{machine} couldn't check that {CLI} is ready." / "Try again. If it keeps failing, run cas doctor on the machine." | `cli_probe_failed` (`ls:294-295`) | Until Back or Close |
| 118 | "That folder can't be started." / "Only a project's main folder can start a session, and it must still be there. Pick it again from the list." | `invalid_target` (`ls:296-297`) | Until Back or Close |
| 119 | "The machine refused that number of workers." / "Choose from 0 to 16 workers, or leave it empty for none." | `invalid_workers` (`ls:298-299`) | Until Back or Close |
| 120 | "{machine} doesn't know the {CLI} supervisor." / "Choose another supervisor, or update Cassy on the machine." | `invalid_supervisor_cli` (`ls:300-301`) | Until Back or Close |
| 121 | **CLI** "{machine} couldn't start the session somewhere that outlives its hub." / "Nothing was started. Check the hub service on the machine (cas doctor), then try again." | `containment_unavailable` (`ls:302-303`) | Until Back or Close |
| 122 | "A session with that name already exists." / "Start again; the machine picks a fresh name." | `name_in_use` (`ls:304-305`) | Until Back or Close |
| 123 | "This browser's pairing with {machine} is no longer active." / "Pair {machine} again, then start the session." | `revoked` (`ls:306-307`) | Until Back or Close |
| 124 | "This browser isn't allowed to start sessions on {machine}." / "Pair again with session launch allowed." | `scope_denied` on any status but 403; a 403 goes to the permission view (`ls:308-309`, `ls:983`) | Until Back or Close |
| 125 | "Couldn't reach {machine}." / "Check that the machine is awake and on your network, then start again." | No answer: status 0, which is also what a thrown request becomes (`ls:311`, `ls:978-980`) | Until Back or Close |
| 126 | "{machine}'s hub can't start sessions yet." / "Update Cassy on the machine, restart its hub, then try again." | Status 404 or 405 (`ls:312`) | Until Back or Close |
| 127 | "{machine} couldn't start the session." / "Try again. The machine's message is below." | Any other refusal (`ls:313`) | Until Back or Close |
| 128 | **CLI** "{machine} started the {project} supervisor, but it hasn't come up yet." / "It may still be starting. It appears in your conversations when it does; if it never does, check cas doctor on the machine." | The session is not listed 90 seconds after the machine accepted (`ls:1005-1009`, `ls:323`) | Until Back or Close |
| 129 | Disclosure "The machine's message" holding the machine's raw text in a mono block | The refusal carried a detail (`ls:373`, `ls:1044-1046`, `css:2937`) | With the refusal |
| 130 | Behind the refusal, the account list reloads, so Back shows it as it is now | `invalid_profile`, `not_logged_in` or `gateway_unavailable` (`ls:991`) | Once |

## 11. Copy buttons

Three places hold a command with a copy button: the invitation command, a logged-out account and the logged-out refusal.

| # | What shows | Exact trigger | How long |
| --- | --- | --- | --- |
| 131 | **CLI** "Copy command" on the invitation; "Copy" on a logged-out account and on the refusal | `ls:362`, `ls:1140`, `ls:372`; handler (`ls:482`, `ls:1060-1070`) | Steady |
| 132 | **CLI** The button reads "Copied" | The clipboard took the command (`ls:1064-1065`) | 2 seconds (`ls:1069`) |
| 133 | **CLI** The button reads "Select and copy the command" | The clipboard refused (`ls:1066-1067`) | 2 seconds (`ls:1069`) |

## Counts

Counted from the tables above.

- **133 rows** in 11 sections.
- **12 rows carry a command** (rows 26, 74, 102, 110, 114-115, 117, 121, 128, 131-133). Three print a command beside a copy button: the invitation (row 102), a logged-out account (row 74) and the logged-out refusal (row 110). 6 name `cas doctor`, the hub service's PATH, or running Cassy on the machine, inside a sentence. The last 3 are the copy button's own states.
- **12 more rows ask for work outside the sheet** with no command and no button, such as "update Cassy on the machine", "pair again" or a browser setting (rows 11-13, 101, 111-112, 116, 120, 123-126).
- **34 rows sit in a view that replaces the form**: permission, starting or a refusal (rows 96-108, 110-130). The 19 refusals (rows 110-128) all share one layout and one pair of buttons, Close and Back.
- **7 sentences** can stand in for the project list while the machine is away (rows 11-17), and **5** can stand in for the account list (rows 46-50).

Limits: nothing was run against a live hub for this inventory. The captures in the critique use a fixture host with invented accounts, projects and gateway data. Row numbers are stable for cross-reference from the concepts page and the comparison.

<!-- seat table follows -->

## Where each state sits in the three concepts

Rows are grouped by number. "Machine line" is the line under the title that names the machine in all three concepts. "Drawn in" names the moment on [the concepts page](2026-12-05-new-session-concepts.html) that shows it; each moment is drawn once per concept. "Not drawn" means the seat is decided here and no panel shows it.

| Rows | A · Plan rows | B · Steps | C · Side by side | Drawn in |
| --- | --- | --- | --- | --- |
| 1-3 | Opens as the plan with the Project row open | Opens on step 1 | Opens with both columns | Just opened |
| 4-10 | Machine line, with a Change button when there are two or more machines. A machine's state is a word on that line | Same | Same | Every moment, for a machine that is online. Other states: Not drawn |
| 11-17 | Machine line turns amber and carries the sentence; "Pair again" is a button for row 11. The Project row is closed and dimmed | Same; step 1 is dimmed | Same; the left column is dimmed | Not drawn. The amber machine line is drawn in Refused: the machine |
| 18 | Focus on the filter in the open Project row | Focus on the filter in step 1 | Focus on the filter | Not drawn: the page is static |
| 19, 95 | × and Cancel in the same places; Esc closes | Same; Cancel is Back after step 1 | Same | Every moment |
| 20-21 | No tabs. "Not in the list? Browse folders" under the project list | Same, in step 1 | Same, in the left column | Just opened |
| 22, 27-29 | Project row, open: filter and list. Chosen: the row closes to the project's name and path | Step 1; the choice moves to the rail | Left column; the chosen row is tinted | Just opened, Ready to start. No match (row 27): Not drawn |
| 23-24 | Inside the open Project row; a failed load gets a "Try again" button | Inside step 1 | Inside the left column | Not drawn |
| 25-26 | "No projects on {machine} yet." with "Browse folders". Row 26 loses its instruction; what it says with nothing to browse is an open question | Same | Same | Not drawn |
| 30 | One line under the list: "{project} is already running." with a quiet "Open {project}" | Same | Same | Just opened |
| 31-38 | Browse opens inside the Project row, in place of the list | Inside step 1 | Inside the left column | Not drawn |
| 39, 41, 43 | Supervisor row; Change opens a three-way control over the accounts | Step 2 | Top of the right column, always open | An account is signed out (A, B); every moment (C) |
| 40, 42 | Gone: the default is the one preselected, and the legend is the only label | Same | Same | Every moment |
| 44 | Supervisor row names the supervisor alone | Step 2 holds the control alone | No account list | Not drawn |
| 45 | Supervisor row: "Finding accounts on {machine}. Starting now uses its default account." | Step 2: placeholder rows and the same sentence | Right column: the same | Accounts still loading |
| 46-50 | Amber note on the Supervisor row with "Try again"; row 47 adds "Sign in" | Amber note in step 2; the rail marks step 2 | Amber note above the account list | Not drawn. The note is drawn in Refused: the account |
| 51-54 | Account list inside the open Supervisor row. Recommended and Default are the same outlined tag | Step 2 | Right column | An account is signed out (A, B); every moment (C) |
| 55-58 | One line per account: what is left, and "under the floor" when that is why it is not recommended. The longer reason is not carried over | Same | Same | An account is signed out |
| 59-67 | The same one line, as text. An old or missing reading is said in words on that line. No bars | Same | Same | A current reading: An account is signed out. Others: Not drawn |
| 68-72 | Not on the sheet. Checking usage stays in the Accounts panel | Same | Same | Not drawn |
| 73-74 | A signed-out account is listed last, without a radio, with "Sign in" | Same | Same | An account is signed out |
| 75 | A duplicate is left out of the list | Same | Same | Not drawn |
| 76 | Amber note on the Supervisor row with a "Sign in" button per account | Amber note in step 2 | Amber note above the list | Not drawn |
| 77-79 | Workers row: a stepper from 0 to 16, starting at 0 | Step 3 | Right column | Every moment |
| 80-81, 119 | Cannot happen: the stepper holds only 0 to 16 | Same | Same | Every moment |
| 82-84 | A line under the Workers row with one action: "Through the home gateway. Use direct". Absent with no workers | Two options in step 3, each with its scope in a line | The same sentence as A | Ready to start |
| 85 | Gone. B's option lines say what the note said | The option's own line | Gone | Ready to start (B) |
| 86 | "Direct. The home gateway is not running on {machine}." with "Start the gateway" | The Home gateway option cannot be picked and carries the button | Same as A | Gateway not running |
| 87-92 | Gone: the three rows are the plan | Gone: the rail holds the answers | Gone: the chosen rows are the plan | Ready to start |
| 93-94 | Start is always enabled. Pressed with no project, it marks the Project row | Next is always enabled and marks step 1 | Start marks the left column | Not drawn |
| 96-100 | Machine line turns amber with "Allow starting sessions"; a failure stays there with "Try again" | Same | Same | Not drawn |
| 101-103 | Machine line: "Pair again to allow it", which opens the Pair a machine dialog with session launch chosen. No command | Same | Same | Not drawn |
| 104-108 | The sheet stays. The rows lose their controls and the footer becomes a progress rule: "Starting {project} on {machine}", the seconds, and Close | The rail shows three finished steps and the step becomes a three-line summary | The chosen rows stay as plain lines | Starting |
| 109 | The sheet closes and the conversation opens | Same | Same | Not drawn |
| 110, 113-117, 120 | Amber note on the Supervisor row with two buttons: "Sign in to {account}", "Use {other account}" | Back on step 2, marked amber in the rail, with the same note and buttons | The same note and buttons above the account list | Refused: the account (row 110). Others: Not drawn |
| 111-112 | Amber note on the Workers row with "Use direct" and, for row 111, "Start the gateway" | Step 3 | Workers, in the right column | Not drawn |
| 118 | Amber note on the Project row, which reopens | Back on step 1 | Amber note above the project list | Not drawn |
| 121-128 | Machine line turns amber with "Check {machine}"; rows 123-124 carry "Pair again" | Same | Same | Refused: the machine (row 127). Others: Not drawn |
| 129 | Open question: the machine's raw message has no seat yet | Same | Same | Not drawn |
| 130 | The account list reloads behind the note | Same | Same | Not drawn |
| 131-133 | Gone: no command, so nothing to copy | Same | Same | Every moment |

Three buttons in this table need the hub to do something it does not do today: "Sign in", "Start the gateway" and "Check {machine}". The cost is set out in [the comparison](2026-12-05-new-session-comparison.md).
