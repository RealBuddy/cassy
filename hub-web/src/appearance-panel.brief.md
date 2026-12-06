# Brief: Appearance sheet

## Single idea

The operator can always tell which look Commander is wearing and who put it there, and can take any agent's choice back in one action.

## Hero form

An annotated timeline. The sheet opens on one verdict line, "Theme: Forest night · agile-hawk-33 · mood" with Revert beside it, then the last ten looks run down a spine, newest first. The current one carries the verdict mark. Each entry's author and intent sit in its margin note, and each has one Apply action. The history is a timeline because the question is "what changed, when, and by whom", and a ledger of unordered swatches cannot answer it.

## Emotional register

Calm and accountable. Commander Glass tokens only, in the colourway that is on. Who set a look is always text, never colour alone, and an agent's choice is never styled as more official than the operator's own.

## Distinctive move

The sheet is the one place a theme is both named and shown. Each timeline entry gets a five-chip strip (canvas, surface, ink, action, link) drawn from that entry's own solved colours, so a look can be recognised before it is applied. Every chip is a plain colour box with a text name beside the strip, so the figure has a text alternative, and none of them carries a gradient or a shadow.

## Deliberately omitted

No colour picker, no CSS box and no sliders: an agent cannot write CSS and neither can this sheet, so a theme is chosen here and authored by an agent. No live-preview-on-hover, because repainting the page under the pointer would break reading. No "undo" toast in addition to Revert. No Mood-theme explainer paragraph: the toggle's label says what it does and a second line states who holds the theme right now.

## State and ownership

`theme.ts` owns the current choice, the per-hub states, apply-once bookkeeping, and the fan-out of manual writes. The sheet is a lazy, body-mounted dialog like Accounts and keeps only its DOM. It renders from `ThemeController.snapshot()` and re-renders on that controller's change callback, so a repaint from another browser while the sheet is open updates it in place. The header chip reads the same snapshot. Scheme (system, light, dark) stays a per-device choice and lives in `scheme.ts`.

## Interface

Rows are real buttons and radios with names: Scheme and Colour are radio groups, history entries are buttons named "Apply <name>", Revert and Default are buttons, "Let supervisors theme Commander to their mood" is a checkbox, "Hand back to supervisors" appears only while the operator holds the theme. Revert is disabled with a stated reason when there is nothing to go back to. With no machine paired or reachable the sheet says choices apply on this device only. The palette gains "Appearance · Default theme", and Ctrl/Cmd+Alt+0 does the same thing even with no hub reachable.

## Acceptance and proof

Two browser contexts on the hub double: a set on one repaints the other. Reduced motion gives 0 ms computed durations on chrome elements. The shortcut restores the default with the hub unreachable. Everything works under the hosted CSP with no violation. Strict visual QA passes on the two Appearance fixtures at 1280 and 390 in light and dark.

## Critique

Strict visual QA passes on `appearance` and `appearance-agent-theme` at 1280, 390 and 844x390 in light and dark (captures in the task artifacts). The two repairs that came out of the first captures: the Scheme and Colour radios sit on one row each, so the sheet stays short enough that the history and the mood checkbox are visible without scrolling at 1280; and a long theme name wraps in its timeline entry instead of truncating, so the name that the verdict line gives is the name the entry gives.

| Dimension | Score | Evidence |
| --- | --- | --- |
| Distinctiveness | 4 | The five-chip strip makes each past look recognisable before it is applied; the spine and its filled current node carry the timeline. |
| Fit | 5 | Glass tokens only, the shared pill-action height and radius, Eastern 12-hour times; no inline style. |
| Hierarchy | 5 | One verdict line with Revert first, then pickers, then history, then the mood footer. |
| Accountability | 5 | Author and intent are text on the verdict line and in every entry's margin note; an agent's look is styled the same as the operator's. |
| Restraint | 4 | No picker, no CSS box, no preview-on-hover; Hand back appears only while the operator holds the theme. |
