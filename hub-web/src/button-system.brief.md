# Brief: Button system and scrollbars

## Single idea

Every control in the conversation screen is cut from the same cloth as Send: a filled pill whose fill, not an outline, says how much it matters.

## Hero form

A ranked strip. Each action cluster (header, composer, rail header) reads left to right as a rank: quiet, tonal, then the one filled action last. The rank is carried by fill alone, so the eye lands on Send or on the rail's primary without reading a label, and Interrupt is the only shape in the header with a coloured edge.

## Emotional register

Solid and settled. No hairline outlines at rest: a secondary is a `--bg-raised` tone step with a semibold label, the same weight Send uses. Hover adds the `--line-strong` edge instead of brightening, so nothing flashes under the pointer. Scrollbars are a thin `--line-subtle` thumb on no track that firms to `--line-strong` only while the pointer or focus is in the scroller.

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

Sizes: `.btn-sm` 32px, default 36px, `.btn-lg` 44px; every `.btn` is at least 44px in the phone query. States are shared: hover `--bg-hover` with a `--line-strong` edge, pressed or expanded `--bg-active` with a `--color-action` edge, focus `--focus-ring-width` in `--color-focus` at a 2px offset, unavailable a dashed `--line-strong` ring in `--ink-mid`.

## Critique
