# Agent-authored Commander themes

Status: design, December 6 2026. This file records decisions only; [DESIGN.md](../../../hub-web/DESIGN.md) stays the spec for Strata.

An agent restyles Commander by setting Strata tokens. It never writes CSS. Code solves every colour for contrast, the agent sees rendered captures before it applies anything, and every paired browser repaints live. One action reverts.

## What we keep from T3 Code, and what we change

T3 (`~/src/t3code` at `28592454`) gets these right, and we keep them: two seed colours expanded into a full OKLCH palette (`createVividThemeColors`), lightness-only contrast solving (`solveOklchLightness`), a documented set of stylable surfaces, atomic publish with rollback, live push to open clients, and apply-once per set.

| T3 gap | Decision here |
| --- | --- |
| The agent is blind: `THEME_GUIDE` ends "You cannot see the result" | `preview` renders the real Commander specimen headlessly. It returns four captures and a contrast report. `set` accepts only a preview the agent has already received. |
| `colors` overrides are trusted | An override is a starting point. The solver moves its lightness until every pair it touches passes, and reports each move. |
| Free CSS, plus a 125-line fetch sanitizer (`apps/web/src/themeCss.ts`) | No CSS text exists anywhere in the path, so nothing needs sanitizing. A theme is a closed set of token values. |
| Keyframes come in through free CSS | Motion is three tokens. Reduced motion is enforced in generated CSS, where a theme cannot reach it. |
| One server's clients only; mobile excluded | Desktop, phone and hosted Commander all use the same machine-hub API. Changes made by hand spread to every paired hub. |
| Undo means "set the stock theme" | Revert goes back one step, a shortcut restores the default, and a history keeps the last ten themes. |

## 1. Theme schema: Strata tokens only

A **theme spec** is what an agent or the Appearance sheet sends. A **solved theme** is what gets stored and applied.

```json
{
  "name": "Forest night",
  "seeds": { "canvas": "#14201A", "accent": "#5FBF8A" },
  "roles": { "dark": { "link": "#7FD3A4" } },
  "radius": { "container": 14, "control": 8, "tag": 4 },
  "shadow": "soft",
  "motion": { "pace": "standard", "easing": "gentle", "effects": ["crossfade"] }
}
```

| Field | Values | Bound |
| --- | --- | --- |
| `name` | text | 1 to 40 characters, no newlines |
| `seeds.canvas`, `seeds.accent` | `#RRGGBB` | Required. If accent chroma is 0.05 or more, its OKLCH hue may not fall between 45° and 100°, because amber means "needs you" ([DESIGN.md Colors](../../../hub-web/DESIGN.md#colors)). |
| `roles.light` / `roles.dark` | any of the 15 colourway roles: `canvas mark surface sunken line edge ink ink2 off action on-action link select you on-you` | Optional. Each override is re-solved (section 2). |
| `radius.container`, `.control`, `.tag` | whole px | container 8 to 20, control 4 to 12, tag 2 to 8, with container > control > tag. The pill stays 999px, because only something you can press is round. |
| `shadow` | `none`, `soft`, `standard`, `firm` | A preset sets `--shadow-overlay` and `--overlay-backdrop` from a fixed table. Strata's one shadow stays the only shadow. |
| `motion.pace` | `still` (0/0 ms), `brisk` (80/140 ms), `standard` (120/200 ms) | chrome/reveal durations. Nothing goes over 200 ms, the house limit. |
| `motion.easing` | `standard` = (0.2, 0, 0, 1); `gentle` = (0.4, 0, 0.2, 1) | |
| `motion.effects` | subset of `["crossfade"]` | Adding an effect requires a DESIGN.md decision. |

**Solved theme:** `{ solver: 1, name, light: {15 roles: hex}, dark: {15 roles: hex}, radius, shadow, motion }`. Values are hex, whole px or enums, and nothing else. Status colours (`needs`, `ok`, `danger`, …), machine accents, type, space and layout are not part of a theme.

**How a client applies it.** Commander keeps an adopted stylesheet with a single rule, `html[data-theme="custom"]`. It writes each allow-listed property name with `style.setProperty`: `--light-*`, `--dark-*`, `--radius-container|control|tag`, `--shadow-overlay`, `--overlay-backdrop` and `--theme-motion-*`. The browser re-checks each value's shape and never parses style text. This is the same mechanism as `html[data-colourway]`, so the scheme blocks, print set, more-contrast and forced-colours rules in `tokens.css` keep working unchanged.

**Built-in colourways are themes too.** The current choice is either `{ colourway: "moss" }` or `{ custom: <solved theme> }`. The colourway choice moves from `localStorage` into the same synced state. `localStorage` remains only as a boot cache so the page doesn't flash. Scheme (system, light, dark) stays per device: a theme always carries both schemes.

## 2. OKLCH contrast solver contract

- **One pair list.** The `PAIRS`, wash and machine-accent checks in `hub-web/scripts/generate-tokens.mjs` move into a `$contrast` block in `hub-web/design-tokens.json`. Two readers use it: the generator, which still refuses a bad built-in colourway, and the Rust solver. Neither keeps its own copy.
- **Pure and deterministic.** `solve(spec) -> Solved | Refusal`. The same spec always gives the same bytes, and output carries `solver: 1`.
- **Derivation.** Neutral fields take the canvas hue, with chroma capped at 0.05 to keep the flat look. They sit at Slate's measured lightness offsets from canvas: in light, surface is above canvas, and mark and sunken are below; in dark, surface is above mark, mark above canvas, and sunken lowest. Accent roles take the accent hue. The scheme that the canvas does not anchor is mirrored in lightness with the same hues.
- **Order.** Fields are solved first (`canvas mark surface sunken select you action`), then the foregrounds on them. Status colours and machine accents are fixed, so a field's lightness is also constrained by the status inks that must read on it.
- **Moves.** Only lightness moves, by bisection as in T3; hue and chroma stay, mapped into the sRGB gamut. Every pair in `$contrast` must pass in both schemes: text at least 4.5:1, marks at least 3:1, plus the washes and `on-action` on all five machine accents. Each pair of adjacent tone steps must differ by at least 0.02 ΔL, so depth stays tone.
- **Report.** `{ pairs: [{fg, bg, scheme, ratio, floor, pass}], adjusted: [{role, scheme, from, to, because: "<fg> on <bg>"}] }`.
- **Refusal.** When no lightness satisfies a constraint, nothing is saved. The refusal has code `contrast_unsolvable` and names the pairs. An amber-band accent is refused with `accent_reserved_hue`, and an out-of-range bound with `out_of_bounds`.

## 3. MCP tool `theme`

`theme` is a new deferred Cassy MCP tool, backed by one Rust module, `cas-cli/src/theme/` (schema, solver, store and captures). The hub routes and the `cas theme` CLI call the same module, so the module is the seam and these three are its only callers.

| Action | Input | Output |
| --- | --- | --- |
| `read` | none | `current` (colourway or solved theme, author, intent, revision, set_at), `owner` (`operator` or `open`), `mood_themes` (on/off), `next_mood_set_at`, `history` (up to 10: id, name, author, set_at), the built-in colourways, and `vocabulary` (every role with one line on where it paints, the bounds table and the pair list). |
| `preview` | a theme spec | `preview_id` (content hash), the solved theme, the contrast report, and `captures`: four PNGs (desktop 1280×800 and phone 390×844, light and dark). These come back as MCP image blocks plus file paths. If no headless browser is available, `captures_unavailable` explains why and how to fix it, and the report still comes back. |
| `set` | exactly one of `preview_id` (from the last 30 minutes), `history_id` or `colourway`; plus `intent` = `requested` or `mood` | `revision`, `applied` (hubs written, and browsers connected to this hub), and a revert hint. A raw spec is refused (`preview_required`): the agent has to look first. |
| `revert` | `to` = `previous` (default) or `default` | `revision`, plus what is now current |

- **Roles.** Any session can call `read` and `preview`. Supervisors and interactive sessions can call `set` and `revert`. Factory workers get `role_refused`.
- **Author.** The author is the caller's agent name and role, taken from the MCP session, never from input. Commander shows it.
- **Refusal codes:** `preview_required`, `preview_expired`, `contrast_unsolvable`, `accent_reserved_hue`, `out_of_bounds`, `role_refused`, `mood_themes_off`, `operator_holds_theme`, `mood_rate_limited` (with `retry_at`), and `hub_state_unwritable`.

## 4. Mood themes: the supervisor's own path

The supervisor uses the same tool, with `set intent=mood`.

| Rule | Decision |
| --- | --- |
| Opt-in | The `mood_themes` setting is off by default. The operator turns it on in Appearance ("Let supervisors theme Commander to their mood"). While it is off, `mood_themes_off`. |
| Operator's choice wins | Any manual choice in Commander sets `owner=operator`, and so does an agent `set intent=requested`, because the operator asked for it in the conversation. Mood sets then get `operator_holds_theme` until the operator presses **Hand back to supervisors**, which sets `owner=open`. |
| Rate limit | At most one mood set every 5 minutes per hub, counted from the last mood set. Previews are not limited, but they run one at a time per hub and are cached by `preview_id`. |
| Visible | While an agent's theme is current, the Commander header shows a chip: "Theme: Forest night · agile-hawk-33 · mood", with **Revert**. The same line heads the Appearance sheet. |
| One-step revert | **Revert** on the chip, `theme revert`, or the shortcut. |
| Honesty | Whether `intent` says `requested` or `mood` is the agent's claim. It is recorded in history and shown on the chip, and the skill says when each applies. The operator can always see who did what and undo it. |

## 5. Captures: where and how they are rendered

- **Specimen.** `hub-web/fixtures/theme-specimen` is composed from existing visual-QA fixture renderers. It has the list with an open row, a thread with supervisor and operator bubbles, the amber ask card, a code frame, the composer, pills and tags, and a dialog over the scrim. Together these paint every themed role, all four radii and the overlay shadow. It is built as a second Vite entry into `hub-web/dist/theme-specimen.html` and embedded in `cas` like the rest of `dist`. It is also added to `FIXTURE_NAMES`, so the strict visual-QA gate covers it in every built-in colourway and it cannot rot.
- **Renderer.** The theme module serves the embedded specimen from a temporary loopback listener (`127.0.0.1:0`). It is up only for the capture and doesn't need the hub running. It passes the solved theme in the query string and the scheme as `html[data-scheme]`, so no media emulation is needed.
- **Browser.** Lookup order: `CAS_THEME_BROWSER`, then Playwright's `chromium-headless-shell`, then system Chrome or Chromium on Linux and macOS. Each run is `--headless=new` with a throwaway `--user-data-dir`, `--hide-scrollbars`, `--window-size` and `--screenshot`. On Linux it also gets `--ozone-platform=headless`. `DISPLAY` and `WAYLAND_DISPLAY` are removed from the child's environment, so it never touches `:0`. Each capture has a 20-second timeout, and the four run in parallel.
- **Output.** Captures go to `~/.cas/hub/theme/previews/<preview_id>/{desktop,phone}-{light,dark}.png`, next to `report.json`, and only the last 20 previews are kept.

## 6. Storage and sync

- **Machine hub state.** `~/.cas/hub/theme/state.json` holds `{ revision, set_at, current, owner, mood_themes, last_mood_set_at, history[10] }`. It sits beside the pairing store, following the same precedent as `dismissed-sessions`. Writes are atomic, using a temporary file and a rename under a lock, and a failed write leaves the previous state in place.
- **Routes.** `GET /v1/theme`, `PUT /v1/theme` (a manual choice, or a settings or hand-back change) and `POST /v1/theme/revert` all use `Scope::MachineRead`, a read-level scope like the `Scope::SessionRead` that dismissals use. A theme is the operator's own cosmetic preference, not fleet control.
- **Live push.** The hub watches `theme/` with the `notify` crate it already depends on, and emits a new `MachineEventKind::ThemeChanged` on `/v1/events`, with `{ revision, set_at }` in its `payload`. Browsers then `GET /v1/theme`, and they also fetch it when they connect. A browser applies a revision only once, so replayed events are ignored. Re-setting identical content still bumps the revision.
- **Across machines.** A browser paired to several hubs applies the newest `set_at` among them, so one operator sees one look everywhere. Agent writes go only to the hub on the agent's own machine. Manual choices, the mood toggle and hand-back go to every hub the browser can reach, so a hold on one machine can't be beaten by a mood set on another.
- **Hosted Commander** (`hub.petrastella.io`) is a static origin that talks to the same machine hubs, so it gets themes with no extra work and stores nothing. Using CSSOM `setProperty` on an adopted sheet needs no CSP change.

## 7. Reduced motion

A theme writes `--theme-motion-chrome`, `--theme-motion-reveal` and `--theme-motion-easing`, never the product motion tokens. `--motion-easing` becomes `var(--theme-motion-easing, cubic-bezier(0.2, 0, 0, 1))`, and `generate-tokens.mjs` emits:

```css
@media (prefers-reduced-motion: no-preference) {
  :root { --motion-chrome: var(--theme-motion-chrome, 120ms); --motion-reveal: var(--theme-motion-reveal, 200ms); }
}
@media (prefers-reduced-motion: reduce) {
  :root { --motion-chrome: 0ms; --motion-reveal: 0ms; }
}
```

The `crossfade` effect uses `document.startViewTransition` only when reduced motion is not requested; otherwise the repaint is instant, and atomic as in `scheme.ts`. The literal 100 to 200 ms transitions in `styles.css` move to `var(--motion-chrome)` or `var(--motion-reveal)`. A new stylelint rule then requires `transition` and `transition-duration` values to use `var(--motion-*)` or be `none`. Infinite status loops such as the pulses and spinners are not theme motion. They keep their existing reduced-motion `none`.

## 8. Revert, shortcut and history

- **Revert** goes back to the previous history entry, and that becomes a new revision, so a second revert redoes. `revert to=default` applies Slate.
- **Shortcut.** Ctrl+Alt+0 (⌘⌥0 on macOS) applies the default in this browser at once, even with no hub reachable. Then it writes the revert to every reachable hub. The command palette also offers "Appearance · Default theme", for phones and for keyboards that swallow the shortcut.
- **History** keeps the last 10 applied themes, de-duplicated by content hash. Any entry can be applied again from the Appearance sheet or with `set history_id`.
- **Appearance sheet.** It opens from the palette and from the header menu. It shows the scheme, the built-in colourways, the current custom theme with its author, the history, Revert, Default, the mood toggle and Hand back. Its brief is written with cas-ui-craft before it is built.

## 9. Refused, on purpose

- CSS text, selectors, at-rules, `url()`, images and backgrounds: no sanitizer is needed when there is no input to sanitize.
- Fonts, type scale, spacing, layout sizes, and the 999px pill.
- Status colours, machine accents, and amber or orange accents.
- Gradients, blur, glow, a second shadow and left-edge bars, which Strata's lint already forbids.
- Keyframes, new animations, durations over 200 ms, and any way to turn reduced motion off.
- An agent `set` without a preview; worker sets; mood sets without opt-in, faster than every 5 minutes, or while the operator holds the theme.
- An agent writing another machine's hub, or another person's Commander.

## Alternatives rejected

1. **Keep T3's free CSS with a stronger sanitizer.** That breaks Strata's lint guarantees, and the sanitizer is the attack surface.
2. **Solve in the browser.** The agent couldn't get a contrast report without a browser, and every client would have to agree on the solver version. Solving once in Rust, and having clients apply stored values, removes both problems.
3. **Store themes on the hosted origin.** It is static by design. Machine hubs already hold per-operator state and push events.

## Build order

1. Theme core and hub state.
2. Commander apply, sync and Appearance, and captures, in parallel.
3. The MCP tool and CLI.
4. The skill and discoverability, landing with step 3.

Task acceptance criteria live on the epic's children.
