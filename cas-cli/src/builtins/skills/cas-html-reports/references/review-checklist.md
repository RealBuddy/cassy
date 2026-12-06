# Pre-commit review checklist

Run this before committing the trio (markdown, concept brief, HTML). Anything unchecked is a defect,
not a nitpick. Twelve sections, 0–11; section 0 gates the rest.

## 0. Plan alignment, concept brief and critique

Before scoring form, record `## Plan alignment` in the concept brief:

- [ ] Name the originating plan or request, its revision/section, goal and success criteria.
      Preserve the specified thresholds, population and time window. If the source is unavailable,
      mark alignment unverified and ask the supervisor; do not invent replacement criteria.
- [ ] Map each original criterion to the report's evidence and a met, unmet or unknown assessment.
      State the resulting plan verdict and check that the markdown and HTML verdict agree with it.
      For an explanatory request without success criteria, record that fact and check that the
      takeaway answers the originating question instead of inventing a pass/fail test.
- [ ] Label any author-added criteria or stricter statistical bar as additional analysis, with
      their source and rationale. They cannot silently veto a verdict that meets the plan.
      A different recommendation may follow, but must stay separate from the plan verdict.
      Adopting a new success criterion requires an explicit plan revision and its owner's decision.
- [ ] Reject a report whose conclusion contradicts its criterion assessments before scoring form.
      For example, if every routing criterion is met but an added confidence threshold is unmet,
      report that the plan criteria are met; present the extra uncertainty and any recommendation
      separately. A missing observation on an original criterion remains unknown, never a pass.

- [ ] `<basename>.brief.md` exists beside the markdown and names the single idea, the hero form with
      its reason, the emotional register, one distinctive move, and what was omitted.
- [ ] The hero is a figure that shows the argument, visible above the fold at 1280×800 and at 390×844.
      A paragraph, a row of numbers, or a table of everything is not a hero.
- [ ] The `cas-ui-craft` critique table is appended to the brief under `## Critique` with evidence per
      score: distinctiveness, fit to argument, hierarchy, craft, accessibility, each 1–5. The first
      three are 4 or above and no dimension is 0.
- [ ] Four headless renders exist — 1280 and 390 px, light and dark — and were looked at: no text pair
      under 4.5:1 in either scheme, no clipped or overflowing text, no rule or neighbour crossing a
      glyph or mark, no page-level horizontal scroll at 390 px.
- [ ] The `--strict` visual-QA receipt (or its stated fallback) from the `cas-ui-craft` critique
      rubric is `PASS`; every allowlisted exception names a selector, finding type, and specific
      reason. Only the small `visual-qa.md` is ever committed beside the report.
- [ ] The tokens in `:root` are the target project's `DESIGN.md`, by name; the task's `design:`
      line names that file.
- [ ] System fonts only; nothing loads from the network, web fonts included.

## 2. Information architecture

- [ ] The `data-verdict` headline states the selected type's lead in at most 40 words (conclusion for
      evaluative reports; capability or system takeaway for explanatory reports), and the hero
      figure follows it before any other section.
- [ ] The page fits its height budget at 1280 px: 4,000 px for an executive or external reader,
      8,000 px for a practitioner. Case-by-case rows are aggregated or collapsed.

## 4. Responsive layout

- [ ] Readable at 390 px wide with no horizontal scroll except inside wide tables.
- [ ] Wide tables scroll within their own container, not the page.
- [ ] Charts scale with `viewBox` and `preserveAspectRatio`, not fixed pixel widths.

## 5. Accessibility

- [ ] Contrast ≥ 4.5:1 for text, ≥ 3:1 for graphical objects, in light and dark.

## 6. Interaction quality

- [ ] **JS disabled: reload — no content is lost.** Tabs become stacked sections; details render expanded.

## 7. Dependency policy

- [ ] Zero external requests. Grep the file for `http://`, `https://`, `src=`, `@import`, `cdn` — nothing
      loads at render time (links a reader may *click* are fine).

## 9. Print readiness

- [ ] Print preview: every panel and `<details>` is expanded; nothing is hidden.

## 10. Visual emphasis

- [ ] The one thing the reader must take away is the most visually prominent thing on the page.
- [ ] Emphasis is used sparingly enough to still mean something.

## 11. Provenance and source of truth

- [ ] For client-facing reports: no internal ticket IDs, team names, tool names, or process narration
      anywhere in the HTML.
