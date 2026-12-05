# Brief: 2026-12-05-project-card-concepts.html

Audience: the operator, choosing how Commander's project cards should work; then whoever builds the choice.
Source: the state inventory in [2026-12-05-project-card-states.md](2026-12-05-project-card-states.md), read from tree `46f8f1f3ae`.

## Single idea

An update is one event per machine, so the card should say it once, on the machine, and not as a warning on every supervisor.

## Hero form

Before/after pair. The same card at the same minute (cassy, 9:03 AM on December 5) is drawn the way it looks today and the way Lanes draws it. Today's card carries three amber outlines and one red count; the Lanes card states the update once, on each machine's line. The change in the number of marks is the claim, so the two cards carry it without a chart.

## Emotional register

Calm, exact, unhurried. Earned by: no status colour on the "now" card during an update, times printed to the minute in Eastern, one violet emphasis in the verdict, and the same six scenarios in the same order under every concept so the eye compares shapes and not layouts.

## Distinctive move

Every concept is drawn as the real card from Commander's own tokens and held to the same six moments: at the real rail width (374px) in the hero pair, and at 347px, the tighter case, in the small multiples. The page has no mock-up frames and no annotations on the cards: the cards are the figure.

## Deliberately omitted

- No KPI row of "59 states, 3 concepts, 6 scenarios": the counts argue nothing.
- No screenshots of today's Commander: the rendering during the install was not captured, so today's card is rebuilt from the code and labelled as rebuilt.
- No interaction. The page is static HTML with no script, so each state is drawn as its own panel and nothing hides behind a hover.
- No per-row controls (Reload, End session, Bestow confirmation) inside the small multiples: they keep today's placement in all three concepts and are listed in the inventory's seat table.

## Critique

Two readers. The second scored blind, from the screenshots and the visual-QA receipts, one render before the final one; the defects it named that were fixed afterwards are listed under the table.

| Dimension | Author | Second reader | Evidence |
| --- | --- | --- | --- |
| Distinctiveness | 4 | 4 | The serif verdict with one violet phrase sits over two unframed, unannotated real cards on the first screen, and the four sets of six cards repeat the move. |
| Fit to argument | 4 | 4 | The pair shows the claim without a chart: three amber outlines and a red count on the left, two machine lines reading "updating to 4.75.0" on the right. It is not a 5: the reader has to read the machine lines to see where the update went, and the two cards are close in height. |
| Hierarchy | 4 | 4 | Verdict, then the pair, then the note at a smaller size; nothing else is above the fold at 1280×800, and both cards end at 810 of 844px on a phone. The note is a third column inside the hero on desktop. |
| Craft | 4 | 3 | `visual-qa.mjs --strict` PASS, 0 findings, light and dark, at 1280×800, 390×800 and 390×844. Seams that remain: today's hub chip wraps to two lines on a phone (kept, because it is how today's card behaves), and the pair's two captions sit at different heights because the cards do. |
| Accessibility | 4 | 4 | Contrast passes in both schemes at all three sizes; no script, so nothing is lost with it off; one `main`, one `h1`, scoped table headers, labelled dots. Print was read by eye: twelve pages, nothing lost, each section starts a page. Caveat: the comparison prints in its stacked phone form. |

Scored by rapid-bear-30 and a blind second reader on December 5, 2026; floor holds (distinctiveness, fit and hierarchy at 4, nothing at 0).

Fixed after the second reader's pass:

- The "now" caption said "One line per machine" while prowl carries two; it now reads "Stated once on each machine line".
- This brief said four amber outlines and a 374px card everywhere; both are corrected above.
- The three eyebrows across the hero sat 7px apart; they share a baseline now.
- Briefing: the unread count dropped to a third line on a loading supervisor, an odd last supervisor sat at half width, the update line was indented and ran to four lines, and its action sat on the right while Ledger and Lanes put theirs on the left.
- Ledger: the foot's "3 of 3 on 4.75.0" broke mid-phrase; it is two set lines now.

Named by the second reader and left as they are:

- Lanes repeats "updating to 4.75.0" on every card that shares a machine. That is the reason the comparison takes Briefing's single line above the cards.
- The comparison's "amber and red marks" row reads 0 for all three. It is the result all three had to reach, so it stays.
- Times read "12m" in the time column and "12 min" in sentences, as they do in Commander today.
