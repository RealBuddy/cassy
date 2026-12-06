---
version: alpha
name: Cassy
description: The brand every Cassy report, release report and HTML document wears; Commander's Strata tokens and faces, with no palette of its own.
inherits: hub-web/DESIGN.md
source: [hub-web/public/cassy-tokens.css, hub-web/src/fonts.css]
brand-mark: hub-web/public/favicon.svg
maps:
  bg: "--bg-root"
  surface: "--bg-panel"
  surface-hero: "--bg-panel"
  card: "--bg-raised"
  line: "--line-subtle"
  line-strong: "--line-strong"
  ink: "--ink"
  ink-muted: "--ink-mid"
  verdict: "--color-verdict"
  verdict-soft: "--bg-active"
  evidence: "--ink-mid"
  action: "--color-action"
  primary: "--color-action"
  good: "--state-ok"
  warning: "--state-warn"
  danger: "--state-crit"
  series-neutral: "--color-series-neutral"
  font-display: "--font-ui"
  font-body: "--font-ui"
  font-mono: "--font-mono"
  emphasis: "--color-action"
  on-emphasis: "--you-fg"
  radius-panel: "--radius-container"
  radius-tile: "--radius-control"
  radius-chip: "--radius-tag"
---
## Overview

This is the repo-level brand that `cas-html-reports`, `cas-release-report`, `cas-ui-craft` and `cas-dataviz` read as "the project's DESIGN.md". A Cassy document should be recognisable as Commander: a quiet page, lighter opaque cards stepped by tone, one accent, the display serif verdict, Inter prose and JetBrains Mono numbers.
It defines no colours. The palette is the hub's, documented in [hub-web/DESIGN.md](hub-web/DESIGN.md) and published as `hub-web/public/cassy-tokens.css` (the token blocks of `hub-web/src/tokens.css`, hash-versioned). `hub-web/src/fonts.css` carries Commander's Inter and JetBrains Mono faces, and `brand-mark` is the Cassy tile.
`source` lists what a document inlines: the token CSS whole, and each `@font-face` with its `.woff2` as a data URI. `maps` names the variable behind each document role. A renderer declares each role as `--role: var(--variable)` and skips one already named like its variable. The release-report renderer does exactly this. When the hub changes a token, `npm run tokens` regenerates the file and every new document follows it. `hub-web/src/tokens.test.ts` fails if this frontmatter gains a colour literal or names a variable the hub does not ship.
Lint (`npx @google/design.md lint DESIGN.md`) is clean: no colours means no contrast pairs and no orphaned tokens. The contrast figures below were measured against the hub values.

## Colors

- Use the role names in `maps`. `verdict` and `action` are the one accent (`verdict` is its text step): one emphasis per figure, as in the hub. A document wears the hub's default colourway.
- On screen the page is `bg`; the hero and reading cards are `surface`, the lighter step, and inner tiles are `card` (`--bg-raised`), the deeper one. Every fill is opaque.
- Print is the light set; fills print with `print-color-adjust: exact`.
- Evidence is quiet: `ink-muted` for captions, provenance and axis labels. It holds 4.5:1 on every fill here; the hub's token generation refuses a palette that does not.
- `emphasis` is the hub's Send fill with `on-emphasis` as its text, a pair the hub measures at 4.5:1 or better: one lead figure per document, never a row of them.
- Status roles (`good`, `warning`, `danger`) mark status only, never a decorative fill. Charts take `cas-dataviz` encodings: the decisive mark in `verdict`, other marks in `series-neutral` (a neutral against the accent in both schemes), gridlines in `line`.

## Typography

- Verdict and title: `font-display`, 400, with the emphasised phrase in `verdict` italic. The lockup wordmark is `font-display` 500. In Strata `font-display` is the body face (Inter); no serif ships.
- Prose: `font-body` (Inter) at 16px on screen, 10pt in print, measure 68ch. Headings 600, never above it.
- Eyebrows and section numbers: `font-mono` 600, 12px, uppercase, .08em tracking, `ink-muted`.
- Figures: `font-mono` 500, tabular; ledger columns right-aligned.

## Layout

- The hub's 4px grid. One centred column up to 1152px with a 16px gutter (8px at 390px); cards stack 16px apart (8px on a phone).
- The first screen at 1280×800 and 390×844 holds the verdict and its figure, nothing above them but the lockup line.
- In print, sections flow continuously (`break-before: auto`) and nothing breaks inside a tile, card, row or figure.

## Elevation & Depth

- Depth is tone: the page (`bg`) → the hero and section cards (`surface`) → inner tiles (`card`). No blur and no shadow, on screen or in print; a 1px `line` drawn inset may edge a card that sits on its own fill.

## Shapes

- `radius-panel` (16px) for the hero and section cards, `radius-tile` (10px) for tiles and the figure card, `radius-chip` (6px) for note panels and code wells.
- A Was → Now pair takes Commander's bubble shapes: Was is the supervisor's (`radius-tile` on the inner corners, `radius-panel` outside), Now the operator's mirror image.
- Rules: `line` 1px between rows and themes, `line-strong` for totals and the closing folio, a 3px left rule on note panels and code wells.

## Components

- **Hero.** Lockup (the `brand-mark` tile and product name) with the eyebrow, then the verdict and the change map in one `surface` panel; the map sits on a card edged with `line`.
- **Section card.** Eyebrow number ("02 / 06") above a 600 heading, on an opaque `surface` card.
- **Glance tiles.** The first measure is the lead tile on `emphasis`; the rest are `card` tiles. The counting note below is a note panel (`card`, 3px `line-strong` left rule).
- **Was → Now.** Was on `card` in `ink-muted`; Now on `surface` with a 2px inset `action` edge, as Commander marks the open conversation. Each label is a mono eyebrow, Now's in `verdict`.
- **Ledger.** Mono uppercase header, `line` row rules, `line-strong` closing rule, tabular figures.
- **Code well.** `card` fill, 3px `verdict` left rule, mono; install commands large enough to copy by eye.
- **Folio.** A closing line inside the last card (product, version, source and print links in mono `ink-muted`, above a `line-strong` rule) and, in print, a running footer with the document title and page "n / N" in the `font-mono` stack (the first face installed on the printing machine) and `ink-muted`.

## Do's & Don'ts

- ✅ Inline the `source` files and use `var(--role)` everywhere.
- ❌ Never type a hex value into a document stylesheet or copy the hub's colours into a second palette; a document that needs a colour the hub lacks gets a hub token first.
- ✅ Keep one accent emphasis per figure and one lead tile per document.
- ❌ Never add a blur, a gradient or a shadow to a document; a new surface picks a tone step.
- ✅ Write every change as Was → Now in plain sentences.
- ❌ Never recolour the mark or set the wordmark in anything but `font-display`.
