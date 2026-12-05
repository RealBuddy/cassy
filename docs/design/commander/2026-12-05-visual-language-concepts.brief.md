# Brief: 2026-12-05-visual-language-concepts.html

Audience: the operator, choosing Commander's visual language (shape, colour, background, theme); then whoever builds the choice.
Source: the critique in [2026-12-05-visual-language-critique.md](2026-12-05-visual-language-critique.md) and the token inventory in [2026-12-05-visual-language-inventory.md](2026-12-05-visual-language-inventory.md), both read from tree `edf362f15b`.

## Single idea

Colour is the only channel Commander has for "this needs you", and today the rest of the screen spends it: a red blocker flood in light, the violet wallpaper in dark. On a quiet screen amber is the loudest thing without trying.

## Hero form

Before/after pair. The same conversation at the same moment (a blocker and a question, on a phone) is shown as Commander draws it today and as the pick draws it. Under each phone is a strip that sorts every pixel of that screen by hue. Today's strip is mostly colour, in several families; the pick's strip is grey with one amber notch. The strip's shape is the claim.

## Emotional register

Quiet, exact, a little stubborn. Earned by: house paper and ink for the page itself with no glass, one indigo phrase in the verdict, numbers measured from the pixels and printed in mono, and the same four surfaces in the same order under every concept so the eye compares languages and not layouts.

## Distinctive move

Each concept is a token set and nothing else: the four surfaces are one piece of markup, and a concept may only change custom properties and the rules that read them. The token set is printed beside the surfaces it produced, so the swatches on the page are the values that drew the cards next to them.

## Deliberately omitted

- No mood boards, no logo explorations and no font specimens. A visual language is judged on the product's own surfaces.
- No interaction and no theme toggle. The page follows the system scheme and is static HTML with no script; each state is drawn.
- No fourth "Glass, tidied" concept. The critique says what is right in today's look; a tidy-up is the fallback and not a direction.
- No icon redesign. Provider marks and the crown are today's.
- No row of counts ("152 tokens, 3 concepts, 4 surfaces"): the counts argue nothing. They are in the inventory.
- No pixel-perfect rebuild of the Lanes card or the Steps sheet. Both are drawn from their spikes' markup; this page changes their language and not their layout.

## Plan alignment

- Originating request: the operator, December 5, 10:56 AM ET: "get me a designer on shapes / color / background / color theme", then "evaluate ours and suggest options, some things aren't great."
- Criteria: a critique with screenshots; a token inventory; three structurally distinct languages as full token sets on the same four surfaces; a contrast table per concept; phone and desktop captures in light and dark; a comparison with a pick and a migration cost; no production code.
- This is an explanatory design request, so the takeaway has to answer "evaluate ours and suggest options". It does: the page opens on what today's look costs, then shows three options and picks one.
- The verdict is the same in the page and in [the comparison](2026-12-05-visual-language-comparison.md): pick C · Strata.

## Critique

Two readers. The second scored blind, from the screenshots and the visual-QA receipts, one render before the final one; the defects it named that were fixed afterwards are listed under the table.

| Dimension | Author | Second reader | Evidence |
| --- | --- | --- | --- |
| Distinctiveness | 4 | 4 | Two phones at the same moment, each over a strip that sorts its pixels by hue. Today's strip is colour in several families; the pick's is grey with one amber notch. The three token sets are printed beside the surfaces they drew. |
| Fit to argument | 4 | 4 | The strips show the claim without a chart legend to read first: colour at rest falls to 18% in both themes and amber's share of what is left rises to 85% in light and 88% in dark. It is not a 5: the pick's phone is a drawing of the thread without today's tabs, header buttons and composer tools, so a small part of the drop is chrome that is not there. |
| Hierarchy | 4 | 4 | Verdict, the pair, then the measure; the lede is above the fold on a phone. Every concept repeats the same four surfaces in the same order. About 415px of board is empty under the project cards on desktop, because the surfaces differ in height and were not padded with invented content. |
| Craft | 4 | 3 | `visual-qa.mjs --strict` PASS, 0 findings, light and dark, at 1280×800, 390×800 and 390×844. The reader's 3 was for a render with table captions cut on a phone and uneven column heads; both are fixed below. Seams that remain: the code chip wraps in Blueprint and Strata, and question buttons stack in B and C and not in A. |
| Accessibility | 4 | 3 | All 40 pairs in each concept pass AA in both themes from the token values (120 rows), and the render script stops with an error under AA. No script, so nothing is lost with it off; fonts are embedded. Print was read by eye: 23 pages, nothing lost, each surface whole. Caveats: text inside the hero phones is about 5px at 390 (they are images with alt text, and the same thread is drawn full size under concept C), and the comparison prints in its stacked phone form. |

Scored by proud-gopher-69 and a blind second reader on December 5, 2026; floor holds (distinctiveness, fit and hierarchy at 4, nothing at 0). The author's craft and accessibility scores are one point above the reader's, and the reader did not rescore the final render.

Visual QA receipts: `~/.cas/artifacts/<project>/cas-20d6/visual-qa/visual-qa.md` (1280×800 and 390×800, 108 informational) and `~/.cas/artifacts/<project>/cas-20d6/visual-qa-844/visual-qa.md` (390×844, 54 informational). Every informational row is text over a background image (the Blueprint grid, the hatch, the Strata bands), which the checker cannot measure; the contrast table covers those with the `mark` role.

Fixed after the second reader's passes:

- Table captions were cut mid-word on a phone; they wrap now. The token table wraps "Used for", and the pixel table is turned so it has one row per hue and fits.
- The comparison stacks per question on a phone, its heading matches its three bullets, and its column heads share a baseline.
- The two hero phones showed different moments; the pick's no longer carries the reply and "Not sent", and keeps the 9:58 stamp.
- The lede said "red flood", which is false in dark; it says "red card".
- Contrast numbers sat away from their pair; they are beside it, and the header reads "Pair".
- The Blueprint and Paper intros overclaimed; they are cut back, and each concept's weakest-point row says what is weak.
- Worker rows are name over status everywhere, account tags sit on their own line, and token role names do not wrap.
- Strata's bands had a hard seam; they blend. Blueprint's shape scale is one square, "Everything 0".
- The scrim was 42% and hid the app behind a dialog; it is 18%.
- Print split surfaces across pages; each is kept whole.

Named by the second reader and left as they are:

- The light strip shows violet and teal as slivers. The pale wallpaper falls under the chroma floor and counts as neutral; the caption and the critique's limits say so.
- Empty board under the project cards on desktop and beside the token table. The surfaces have different heights and were not padded.
- The code chip wraps and the question buttons stack differently between concepts. The token sets have different metrics, and today's chip wraps the same way.
- All 120 contrast rows end in "pass". The task asks for every pair, so they are all printed.
- The dark page is cool around a warm hero panel, and the amber phrase is set in indigo. Those are the house report tokens.
- The comparison section uses three text measures.
