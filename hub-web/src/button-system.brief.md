# Brief: Button system and scrollbars

## Single idea

Every control in the conversation screen is cut from the same cloth as Send: a filled pill whose fill, not an outline, says how much it matters.

## Hero form

A ranked strip. Each action cluster (header, composer, rail header) reads left to right as a rank: quiet, tonal, then the one filled action last. The rank is carried by fill alone, so the eye lands on Send or on the rail's primary without reading a label, and Interrupt is the only shape in the header with a coloured edge.

## Emotional register

Solid and settled. No hairline outlines at rest: a secondary is a `--bg-raised` tone step with a semibold label, the same weight Send uses. Hover adds the `--line-strong` edge instead of brightening, so nothing flashes under the pointer. Scrollbars are a thin `--line-strong` thumb on no track that firms to `--ink-mid` only while the pointer or focus is in the scroller; `--line-subtle` is under 3:1 against the ground, so it is not used for the thumb.

## Distinctive move

The theme control is a swatch, not a sentence. One group on the list: a disc of the look's own action colour, the look's name over "who · why" in two wrapping lines, and a round undo arrow. It shows the look instead of printing "Theme: … · … · …" into a pill that truncates.

## Deliberately omitted

No outlined secondary: the outline was what made eight controls read as debug chips beside one real button. No second accent for "important secondary" actions: one `.btn-primary` per cluster. No press animation, because Strata adds no motion. No scrollbar that appears only while scrolling: that needs script, and a thumb that is always present but quiet keeps the scroller findable by pointer and unchanged for keyboard and assistive technology.

## System

| Variant | Class | Rest | Use |
| --- | --- | --- | --- |
| Primary | `.btn-primary` | `--you-bg` fill, `--you-fg` label | Send, the rail's Add / Review grant / Send |
| Secondary | `.btn-secondary` | one tone step from its ground (`--bg-raised` on a panel, `--bg-panel` on the list or in a card), `--ink` | Raw output, Commands, Show work, attach, mic, emoji, Add worker…, Focus epic…, Write access…, Cancel, Undo |
| Quiet | `.btn-quiet` | no fill, `--ink` | the ⋯ row trigger, menu items, the theme control's two parts |
| Icon | `.btn-icon` | a disc of the size; pairs with secondary or quiet | Commands, attach, mic, emoji, ⋯, Revert |
| Destructive | `.btn-destructive` | `--tint-crit` wash, `--state-crit` label and edge; hover fills `--crit-bg` | Interrupt, Stop / Restart / Revoke confirmations |

Sizes: `.btn-sm` 32px, default 36px, `.btn-lg` 44px (46px in the composer, level with its field); every size is 44px under `(max-width: 53rem), (pointer: coarse)`. States are shared: hover `--bg-hover` with a `--line-strong` edge (primary mixes its fill 8% toward its label instead), pressed or expanded `--bg-active` with a `--line-strong` edge, `aria-pressed="true"` alone takes the `--color-action` edge, focus `--focus-ring-width` in `--color-focus` at a 2px offset, unavailable a dashed `--line-strong` ring in `--ink-mid`.

## Critique

Strict visual QA passes on the committed tree: 79 fixtures, 4 specimen colourways and 1 solved theme, each in 2 schemes at 3 viewports. Before and after captures cover the default colourway and the rose theme, light and dark, at 1280 and 390 (task artifacts). Three repairs came out of the first captures: default padding dropped from 16px to `--space-3`, because the header identity truncated at 1280; an open ⋯ trigger lost its `--color-action` edge, because on rose it read as an error ring; and the thumb moved up from `--line-subtle`, which fell under 3:1.

| Dimension | Score | Evidence |
| --- | --- | --- |
| Distinctiveness | 4 | Rank is carried by fill: the header reads tonal, destructive, tonal, tonal and the composer ends on the one filled pill. The look control shows the look's own colour as a disc. |
| Fit | 5 | Strata tokens only; `.btn` paints five custom properties and a surface rule only places a button. The rose theme and the four colourways are solved with no per-theme rule. |
| Hierarchy | 5 | One `.btn-primary` per cluster. Interrupt is the only header control with a coloured edge and label, in every scheme. |
| Accessibility | 5 | Every size is 44px on touch; one focus ring on every variant; unavailable is a dashed ring, never a fade; the thumb is always present and keyboard scrolling is untouched. |
| Restraint | 4 | No outline at rest, no press motion, no scripted scrollbar. Dialogs, cards, the list header icons and the amber count pill keep their own dress until they move to `.btn`. |

PASS.
