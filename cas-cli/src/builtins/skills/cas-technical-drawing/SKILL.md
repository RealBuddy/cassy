---
name: cas-technical-drawing
description: Use when a project needs a technical or shop drawing of a physical object — orthographic set, isometric, section, exploded view, joinery detail, part card, parts list or DXF — rendered from one parts-and-joints model and checked mechanically.
metadata:
  managed_by: cas
---

# Technical drawings

Never draw geometry by hand. Every view is a projection of one solid model; correctness is measured, not eyeballed. A page titled "30° isometric" once shipped with 17° axes, 25% mismatched axis scales and its fence lying flat — rules with no check are decoration.

## Steps

1. **Write the concept brief into the model, before any render.** In `model.json` (schema: [model-schema.md](references/model-schema.md)) record the builder's contract: overall envelope, every part with its finished `size` and world placement, every joint with its stated width and depth, the assembly order (`explode`), the named visual `reference` with 3–5 identity features, and the print contract (`sheet`, `units`). Run the renderer, never read it: `node <skills-dir>/cas-technical-drawing/scripts/draft.mjs --help` lists every flag, and the 123 KB source is not documentation. Done when `node <skills-dir>/cas-technical-drawing/scripts/draft.mjs check model.json` reports the model checks (`cut-size`, `joints`, `interference`, and `cut-list` when a cut list exists) and every FAIL is either fixed or written down as a source-plan finding.
2. **Choose views by what each must teach**, and drop the rest:

   | Question the reader has | View |
   | --- | --- |
   | What am I making, how big is it? | isometric sheet, overall dimensions |
   | Where does every part go, what are the controlling sizes? | orthographic set + variant sheets |
   | What is hidden inside (grooves, webs, buried parts)? | section through the relationship |
   | In what order and along which axis does it go together? | exploded sheet |
   | How do I cut this joint? | joint teaching sheet |
   | What do I cut, from what, how many? | part cards + parts list |

3. **Run the likeness critique** ([likeness-critique.md](references/likeness-critique.md)) on the isometric: render `--plain`, thumbnail it at 200 px, give a zero-context agent only the image and ask "what is this object?", then point to each identity feature in the pixels and score silhouette, proportion and part identification. Done when the score meets the floor and the scorecard is saved beside the drawings.
4. **Deliver the print contract.** Title-block type and mark follow [DESIGN.md first](../design-spec/references/design-md-first.md). Commit `model.json` beside the drawings and treat it as the source of truth; a change to the object is a change to the model followed by a re-render, never an edit to the SVG.
