# Brief: the project crown

## Single idea

One supervisor leads a project. The operator sees which one at a glance, sees when a silent leader is about to lose the lead, and hands it to another supervisor without a terminal.

## Hero form

A mark, not a panel: one 14px crown after the holder's name inside the existing project card. Everything else is the row the operator already reads.

## Emotional register

Sovereign and calm. One crown, one colour, no badge, no fill. A silent holder is stated in the row's quiet metadata voice and only takes the warning colour in its last two minutes.

## Distinctive move

The crown is the only accent on its row and the only crown on its card. Non-holders carry no mark at all; their one difference is the word Bestow.

## Deliberately omitted

No crown on non-holders, no outline "empty crown", no gold: amber is reserved for asks. No toast, confetti or modal: the confirmation opens under the row and the crown settles in over 320ms. No new screen, no usage counter, no history of past holders. No countdown while the holder renews.

## Component map

- `project-crown.ts` owns the glyph, the newest crown reading among a project's sessions, the holder test and the countdown text and its display clock.
- `ProjectNavigation` chooses the one holder row per card and names the holder in the card when that row is filtered out.
- `ConversationList` renders the crown and countdown in the row, and Bestow with its one confirmation as a keyed control beside the row, the way End session is.
- `team-view.ts` names the holder in the Team head.
- `main.ts` sends `bestow_crown` through the session operations route and shows the new holder from the operation's outcome.

## State and acceptance

| State | Owner | Visible result and recovery |
| --- | --- | --- |
| Holder renewing | Hub catalog (`HubSession.crown`) | Crown after the holder's name; no countdown. |
| Holder silent over 4 min | Display clock | The row reads name, crown, machine, "passes in N min", changing each minute. Where the line is too short the countdown wraps under the name inside the avatar's height, so the row keeps its height. |
| Under 2 min | Display clock | Same words in `--warn-text`, medium weight. |
| Holder's row filtered out | Navigation | The card names holder, machine and countdown on one line. |
| Pairing with `factory:manage` | Fleet permissions | Bestow on every other reachable supervisor's row. Without the scope it is never rendered and the hub answers 403. In a card that offers Bestow, End session is its power glyph in a trailing column at every width, so each row stays one line. |
| Confirming | Conversation list | "Pass the crown from A on M to B on N?" with Cancel focused first, then Bestow crown. |
| Passed | Operation outcome | Crown moves at once, focus lands on the new holder, a status region says who holds it. |
| Refused or failed | Operation outcome | The reason beside the row, Bestow offered again, crown unmoved. |

## Tokens, accessibility and budgets

Use `hub-web/DESIGN.md@3577bff4a1`. The crown is `--color-verdict` in `currentColor`, drawn on a 14px grid with every horizontal edge on a whole pixel, shown at 14px with its band on the name's baseline. The countdown is `--ink-mid` at `--fs-xs`, `--warn-text` when urgent. Bestow is an `--ink-mid` text button with a `--bg-hover` wash; the confirming button is outlined in `--color-verdict`. The glyph has `role="img"` and the label "Crown holder"; the row's spoken name repeats it and the countdown. Bestow is a native button named with its target, reachable in Tab order before End session, 44px tall on a phone and hit-tested clear of the row's time and End at 1280 and 390 px. The settle animation is skipped under reduced motion and forced colors. No images, fonts, requests or dependencies are added; the countdown is a 20-second display clock over times already in the catalog.

## Critique

| Dimension | Score | Evidence |
| --- | --- | --- |
| Distinctiveness | 4 | A single hand-drawn crown in the verdict colour is the card's only ornament; nothing else in Commander uses the shape. |
| Fit to argument | 5 | One leader per project reads as one crown per card; three supervisors on two machines show exactly one. |
| Hierarchy | 4 | Name, crown, machine, then the countdown; Bestow sits in a trailing column in the metadata colour. |
| Craft | 4 | Reviewed at 1280x800 and 390x844 in light and dark: the glyph's band and points are crisp at 14px, every row is one line and no machine name truncates beside Bestow. |
| Accessibility | 4 | HUB-J28 walks Bestow by keyboard: Cancel focused first, focus on the new holder, a status region, and the crown's label in the row's spoken name. |

Scored by quiet-hound-62 on 2026-12-04.
