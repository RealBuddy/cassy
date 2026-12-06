# Petrastella design language

The house visual language for every surface Petrastella ships: HTML reports, dashboards, product
pages, docs, and application UI. `design-tokens.json` beside this file is the machine-readable
twin; the values here and there are identical by test. A project inherits this language through
the `design-spec` skill and overrides it in its own `DESIGN.md`. A neutral grey-and-blue palette
is the white-label palette, a brand choice for white-label work, never the default.

The name is the brief: *Petra* — cut sandstone, warm, ruled, permanent; *Stella* — one bright
point that tells you where to look. Warm paper, one indigo mark, and typography that argues.

## 1. Type

Rules that make the type read as ours:

- A verdict sentence is set in the serif, never bolded, never all-caps, at most 22 words. Emphasis
  inside it is italic or the indigo mark, not weight.
- Headings are sans 600; the serif is reserved for sentences that state a conclusion. If a serif
  line does not state a conclusion, set it in sans.
- Numbers a reader will compare are mono tabular and right-aligned. A standalone hero number is
  mono at hero-number size with its unit in caption type, not glued to the digits.
- Body measure never exceeds 68ch. Wide screens get a margin column, not wider prose.

## 2. Space and layout

Containers that hold text follow the `container` rules in the tokens: no fixed height on a
text-bearing box unless the same rule declares its overflow strategy (scroll inside, ellipsis with
a title, or a clamp with a visible affordance); `overflow: hidden` only on decorative surfaces
with no text; tables and ledgers wider than their column scroll inside themselves; at least 12px
between a border and the glyphs it encloses; every text node wraps or scrolls at 390px with no
page-level horizontal scroll. Clipped text, a border through a glyph, and overlap are defects
the critique rubric scores as zero, whatever else the page does well.

## 3. Color

Named intents and their rules:

- **verdict** marks exactly one thing per figure. Two indigo marks in one chart means the chart has
  two arguments; split it.
- **evidence** is deliberately the muted ink. Evidence surrounds the verdict; it does not compete.
- **action** shares the verdict hue because a page has one accent. The two never share a figure:
  a chart carries no links, and a control rail carries no verdict mark.
- **status** colors (good, warning, danger) appear only when something *is* good, at risk, or
  failing, always with a label or sign, never as a series color and never as decoration.
- A rule that sets a background sets its foreground on the same line. White-on-white and
  ink-on-ink come from inherited colour meeting a new surface; the tokens make the pair explicit.

## 4. Chart grammar

Marks, in order of preference: dot, bar, line, slope, dumbbell, waffle. A pie, gauge, or
radar never appears. Stroke 1.5px; hairline 1px in `line`; the decisive mark 2.5px in `verdict`.

Slot 2 rose sits close to `danger` in dark mode; a figure that carries a danger status skips slot 2
and takes slot 3. The series slots share the verdict, rose and teal hues but sit in the chart lightness band
(OKLCH L 0.43–0.77 light, 0.48–0.67 dark) with chroma ≥ 0.10, so `verdict` itself is never a series color.
`neutral` (slate) is not a slot: it is the labelled other/rest bucket and reads as gray by design. Every slot,
the 3-slot subset and the full set pass the `cas-dataviz` `validate_palette.js` checks on `surface` and `bg` in
both schemes (receipts: docs/factory). Magnitude is a single-hue indigo ramp (five steps in
the tokens). Polarity is danger → line → good with the sign always printed. Validate any other subset with the
`cas-dataviz` palette script against the surface in use.

Every figure states its claim as its title, its population, window, unit, and source beneath it,
and carries a text alternative plus the numbers in a real table.

## 7. Inheriting and overriding

- Override a role, keep its intent. A project may make `verdict` teal; it may not make `verdict`
  the same value as `danger`, and it may not give `warning` a job other than status.
- The type pairing (serif argument, sans reading, mono numbers) survives every override. A project
  may swap the specific stacks; a project that wants an all-sans page is choosing the neutral
  white-label palette and must say so in its `DESIGN.md` Overview.
- The neutral white-label palette is: `bg` #F5F6F8 / #0F1117, `surface` #FFFFFF / #161A24, `verdict` and
  `action` #2F5FD8 / #7AA2FF, status trio unchanged, display family = body family. It exists for
  clients whose brand must lead; it is never chosen for lack of a decision.
