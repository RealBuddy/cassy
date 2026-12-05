# Commander's visual language: comparison and pick

Audience: the operator, choosing which language to build.
Drawn in [the concepts page](2026-12-05-visual-language-concepts.html) on the Lanes card, the Steps New session sheet, a thread and a dialog. Today's look is judged in [the critique](2026-12-05-visual-language-critique.md); counts are from [the inventory](2026-12-05-visual-language-inventory.md); every text and background pair is in [the contrast table](2026-12-05-visual-language-contrast.md).

**Pick: C · Strata.** It is the only one of the three that is quiet enough for a tool that stays open all day and still plainly ours: sandstone is the house paper, and teal is already one ribbon of the brand mark. It is also the shortest way from today, because it changes values, deletes effects and adds no new component.

**Was:** on a phone with a blocker and a question, 35% of the screen is colour in light and 46% in dark, shared between red, amber, violet and teal. **Now, in Strata:** 18% in both, and amber is 85% and 88% of it. **Was:** 23 left-edge bars, 11 blur declarations, gradients and glows on every primary button, eight corner radii in one thread. **Now, in all three:** no bar, no blur, flat buttons, and at most four radii, each with one use.

## The three, side by side

| Question | A · Paper | B · Blueprint | C · Strata |
| --- | --- | --- | --- |
| How one surface is told from the next | A 2px ink rule and space | A 1px outline at 3:1 | A step in tone |
| Shape | Square; 4px controls; nothing round | Square everywhere; ticks, hatching, a double line | Round means press; 16, 10 and 6px for the rest |
| Where hue appears | Amber, green and red, on states only | One blue for everything, amber against it | Teal on one button and links; amber on what needs you |
| Background | Flat paper | Cobalt with an 8px drafting grid | Soft sandstone bands |
| Type | Inter, mono small capitals for labels | Mono uppercase names and buttons | Inter throughout |
| Dark theme | Warm near-black; the same ink logic inverted | The field itself: white on cobalt | Dark sandstone; surfaces step lighter |
| Lowest text contrast, light and dark | 5.19 and 6.08 | 5.19 and 4.72 | 4.54 and 5.55 |
| Style rules to edit, beyond new token values | 184, and the thread is rebuilt as a transcript | 184, and four new patterns | 136, and no new component |
| Weakest point | Reads as a document: a long thread has little rhythm, images and code have no frame, and the question is the least marked of the three | Tiring over a day; images, provider marks and code fight a saturated field, and the solid buttons are louder than the amber outline | The quietest: tone alone is a small difference, so it leans on spacing being right |

All 40 pairs pass AA in both themes in all three; the render stops with an error if one does not.

## Why not the other two

- **Paper** is the rigorous runner-up, and the better choice if Commander should read as a ledger. It costs the most to reach: the thread becomes a transcript with speaker labels, which is new markup and not a new look.
- **Blueprint** is the bold one and the identity statement. A saturated field behind a rail that is open eight hours is tiring, and everything that is not ours (screenshots, provider marks, code) has to fight it. Revisit it for a launch screen or a marketing page.

## What Strata should take from them

- From Paper: a state is a word with a dot, never a bar or an outline, and a list of facts is ruled and not boxed.
- From Blueprint: state dots that differ in shape as well as colour, and hatching for a machine that is offline.
- From today: the provider marks, the crown, the density of the rail, and amber as the one attention colour.

## Migration cost

Two kinds of change, counted from the style sheets at `edf362f15b` (5,623 lines in ten sheets).

- **Token values, each changed in one place:** 68 colour and surface tokens get a new value in light and in dark. Glass's 84 token definitions (51 overrides and 33 of its own) are deleted, with its 7 gradient tokens and 1 blur token. In Strata, 9 shadow tokens become 1 and 8 radius tokens become 4.
- **Style rules to edit, in any of the three: 113.** 11 `backdrop-filter` declarations, 8 gradients written in rules, 28 left-edge rules (23 bars and the 5 rules that switch one off), 10 serif titles, 47 literal radii that are not pills, 7 literal shadows and 2 literal colours.
- **Pills to re-point:** of 98 pill sites, 48 are buttons, 27 are dots, avatars and meters, and 23 are tags, counts and fields. Strata keeps buttons and dots round and squares the 23: 113 + 23 = **136**. Paper and Blueprint also square the 48 buttons: 113 + 71 = 184.
- **Not counted:** Strata drops card borders, either by giving `--line-subtle` (read 76 times) the surface's own colour or by deleting the borders. `hub-web/DESIGN.md` and `docs/design/design-tokens.json` gain the four radii and the rule that round means press.

## Open questions

- In dark, the two answers on the amber question card are both dark filled pills. One should be quiet; settle it when it is built.
- Whether Glass stays as an option. I would delete it: two looks double every count above.
- Hover, focus, motion and forced colours are not drawn. Today's fallbacks for more contrast and reduced transparency are worth keeping.

## Next step

Re-value the tokens and delete the Glass layer first. That alone changes the palette, the background and the depth, and can be judged on the real product before any of the 136 rules are touched.

Limits: static drawings of four surfaces with fixture data, not a build. In dark, Paper and Strata are close in colour and differ in shape and structure; Blueprint is the only one that leaves the warm neutrals. Counts are of rules in the style sheets, not of effort; no estimate was made. The pixel count is of one phone screen.
