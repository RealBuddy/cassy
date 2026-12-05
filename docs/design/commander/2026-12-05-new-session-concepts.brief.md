# Brief: 2026-12-05-new-session-concepts.html

Audience: the operator, choosing how Commander's New session sheet should work; then whoever builds the choice.
Source: the state inventory in [2026-12-05-new-session-states.md](2026-12-05-new-session-states.md) and the critique in [2026-12-05-new-session-critique.md](2026-12-05-new-session-critique.md), both read from tree `ecfc0f1e77`.

## Single idea

A new session is one choice and two defaults, so the sheet should be the plan with the project as its only question, and not a form that asks for everything.

## Hero form

Before/after pair. The same phone at the same moment, the sheet just opened, is shown as it is today and as Plan rows draws it. A bar beside each phone runs from the top of the screen to the first project the operator can pick. The length of that bar is the claim, so the pair carries it without a chart.

## Emotional register

Calm, exact, finished. Earned by: never more than one violet button on a sheet, no red anywhere (a refusal is amber and sits on the row it belongs to), monospace only for a project's path, and the same eight moments in the same order under every concept so the eye compares shapes and not layouts.

## Distinctive move

Every sheet on the page is the dialog itself, drawn from Commander's tokens, and it takes its form from its own width. The same markup is the desktop dialog in the 1280px capture and the phone sheet in the 390px capture, so no concept is drawn twice and none is a mock-up in a device frame.

## Deliberately omitted

- No command text anywhere on the concept sheets. Today's sheet appears only as a capture.
- No usage bars on account rows. Today's rows carry two labelled bars, two percentages and two reset times each; here an account is a name and one line, because the choice is which account, not how full it is. The Accounts panel keeps the bars.
- No one-line summary beside Start and no plan strip above the form. Each concept states the plan once.
- No interaction. The page is static HTML with no script, so each state is its own panel and nothing hides behind a hover.
- No redesign of the Pair a machine dialog. One button here opens it; its own command text is a separate surface.
- No row of counts ("3 concepts, 8 moments, 24 sheets"): the counts argue nothing.

## Critique

Three readers. Two fresh readers scored blind in turn, each from the screenshots and the visual-QA receipts alone and each one render before the next. The first scored distinctiveness 3, fit 4, hierarchy 3, craft 3 and accessibility 3, which is under the floor; its defects were fixed and the page re-rendered. The second column below is the second reader's score of that render. What each named is listed under the table.

| Dimension | Author | Second reader | Evidence |
| --- | --- | --- | --- |
| Distinctiveness | 4 | 4 | The serif verdict with one violet clause sits over two phones, each with a bar and a serif figure (465 px, 191 px), and every concept section opens with its own three figures in the same face. Every sheet below is the dialog itself and not a framed mock-up. The glass card round the hero is Commander's own and adds nothing. |
| Fit to argument | 4 | 4 | The two bars carry the claim without the prose: how far down the screen the one choice sits. It is not a 5: the plan's three rows only read as a plan in the second moment, and "1,776 px" and "three times" are said in the note, not shown. |
| Hierarchy | 4 | 4 | One verdict, one pair, the note a step down; the hero ends at 761 of 800px on a desktop. Below it the same eight moments run in the same order under each concept. It is not a 5: above the fold the pick is named only by the label over the second phone. |
| Craft | 4 | 3 | `visual-qa.mjs --strict` PASS, 0 findings, light and dark, at 1280×800, 390×800 and 390×844, run on the final render. Seams that remain are listed below: a tag that wraps on a phone, panels of unequal height, and a second "Sign in" in two concepts. |
| Accessibility | 3 | 3 | Contrast passes in both schemes at all three sizes. The primary button's label sits on a gradient the tool cannot measure; the second reader sampled it at 4.87:1 to 6.43:1. No script on the page, one `main`, one `h1`, scoped table headers. The hero's two phones are drawn at about half size on a 390px screen, so their text is small there; the same sheet is the first panel under Plan rows at full size. Print was not read. |

Scored by fair-fox-98 and two blind readers on December 5, 2026; floor holds (distinctiveness, fit and hierarchy at 4, nothing at 0).

Fixed after the first reader's pass:

- Steps, Starting: the rail and the summary both stated the plan; the rail now shows three finished steps with no answers. After a refusal the rail no longer repeats the current step's answer.
- The refused-account note was three different components; it is one note with the same two buttons in all three concepts.
- Side by side showed a shorter account line than the other two; all three show the same line.
- "Just opened" said the account came from the machine's defaults while the list tags another account Default; the caption now says the machine's default supervisor with the account it recommends.
- Side by side, Starting: the chosen rows kept their selected boxes and the Recommended tag; they are plain lines.
- Plan rows on a phone: "Use direct" dropped under the stepper; the route sentence is its own line under the row.
- Machine refusal: the dot was green beside an amber sentence and the second line started under it; the dot is amber and the text hangs beside it.
- Amber outlines were a 1px hairline in light; they are 2px.
- Steps on a phone: the rail labels collided; the Starting summary stacks label over value.
- The hero's numbers were 13px captions; they are set in the display serif, each concept opens with its measured figures, and the pick carries a tag beside its title.
- The hero said the bar runs to the first project that can be picked; today's first row is a running project, so it says the first project in the list and that the first one that can be chosen is another 100 px down.
- "2.2 screens" beside an 844px screen is "more than two screens"; "one violet button per sheet" was untrue of Starting and is "never more than one".
- The comparison's pick column was the narrowest; the three are equal. The caveat that three buttons need new hub work was only at the foot; it is in the hero note too.

Fixed after the second reader's pass:

- Steps, Accounts still loading: "Start now uses its default account" sat over a Next button; all three say "Starting now uses its default account".
- Ready to start: the caption called the moment "the whole plan", which Steps never shows on one screen; the sentence is gone.
- Side by side, Starting: the supervisor line named the account alone; it names Claude before the account, like the other two.
- Steps in dark: finished and current steps differed by hue only; the current step's rule is twice as thick in both schemes.
- "1021 px" and "1042 px" beside "1,776 px"; all carry the comma.
- The hero's zoomed sheet set its small capitals unevenly ("PRO JECT"); they are even.
- On a phone the figures under each concept title and the foot line started 4px left of the text above them; they line up.
- Table cells ended on single words ("started", "times)", "one"); no line ends on one word now.

Named by the readers and left as they are:

- Start and Next are drawn enabled with nothing chosen, and after a refused account. That is the platform rule in the critique: a submit button stays enabled and marks what is missing when pressed; today's dimmed Start still acts.
- Steps and Side by side show "Sign in" twice after a refused account: once in the note and once on the account's own row, where every signed-out account has it. Plan rows, the pick, shows one because its account list is closed.
- Steps words the route as two options with a line each; Plan rows and Side by side use one sentence with one action. The difference is the concept.
- Steps after a refused account shows Start on step 2, because every other step is already answered.
- Plan rows shows a sentence while accounts load and the other two show placeholder rows, because its Supervisor row is closed.
- "Change", "Done" and "Use direct" are text buttons, not outlined pills; they are 40px tall on a phone.
- Button, field and stepper outlines measure about 2:1. They are Commander's own strong line under the glass look, a question for `hub-web/DESIGN.md` and not for this page.
- The grids have panels of unequal height, and Side by side runs one panel per row: the sheets are drawn at their real sizes.
- "Recommended" wraps under the address in the selected row on a phone in Steps and Side by side, and "floor" ends a line alone in the account lists.
- The filter sits at a different inset in each concept, following each concept's own padding.
- The stray glyph under today's footer in the hero capture is in the capture: it is today's sheet (critique problem 3).
- On a phone the first screen drops the line that names and dates the page; the title and the pair take its place.
- Wording kept from today: "under the floor".
