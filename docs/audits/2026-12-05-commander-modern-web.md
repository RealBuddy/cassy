# Commander against the Modern Web Guidance references

Audit of Commander (`hub-web`) at `28e18bc6da` against the 16 guides in `cas-cli/src/builtins/skills/cas-frontend-engineering/references/web-platform/`, 5 December 2026. Read-only: no product code changed. Paths in the tables are relative to `hub-web/`.

## Summary

Commander meets the guides in 248 of 445 graded rows; 159 are partial and 38 fail. After removing 6 rows that repeat another row, 10 rows on the project card (routed to its rebuild) and 42 rows with no visible effect, 139 findings have a user-visible effect. 14 shared fixes retire all of them, and the first 6 retire 115.

- **Most user-visible findings:** accessibility.md (35), forms.md (29), menu.md (26), dialog.md (10). The four forms guides hold 24 of the 38 fails.
- **No user-visible finding:** declarative-dialog-popover-control.md, light-dismiss-a-dialog.md, prevent-page-scroll-under-modal-dialog.md.
- **Reproduced headless:** 14 findings or finding groups, on desktop light and phone dark where the surface exists on both. Artifacts are listed under [Reproduced headless](#reproduced-headless).
- **Needs an operator decision:** the browser floor (next section).

## Browser target (index.md)

At audit time, `hub-web/DESIGN.md` stated no browser target. The effective floor in `src/browser-support.ts` was Chrome and Edge 110, Firefox 115, Safari 16.4.

Seven findings (ten rows) came from relying on features newer than that floor: popover (MENU-03, MENU-09), `:has()` (MENU-34, MENU-36, A11Y-25, A11Y-26), and custom properties on `::backdrop` (DARK-17). The original findings were derived from CSS, not reproduced on an old engine.

Outcome (December 5, 2026): the supervisor recorded the decision, communicated to the operator, to raise the floor rather than ship fallbacks. [Commander’s design](../../hub-web/DESIGN.md#browser-support) now specifies Chrome and Edge 122+, Firefox 125+, and Safari 17.4+ on macOS (18.3+ on iOS and iPadOS for outside-tap dismissal). The capability checks cover all three requirements; the seven findings and their duplicate rows are retired by the new support policy. The rows below preserve the original audit evidence.

## Coverage per guide

| Guide | Patterns found and checked | Rows | Pass | Partial | Fail |
| --- | --- | --- | --- | --- | --- |
| index.md | Routing index, not a pattern guide. Its one applicable instruction (browser target from `DESIGN.md`) was checked: no target is stated | 1 | 0 | 0 | 1 |
| accessibility.md | 1,156 occurrences found in 20 pattern classes. Checked in full: buttons (168 of 168), click targets (157), `tabindex` (46), `aria-hidden` (77), roles (84), images (5), headings (39), links (12), outline resets (6), tables (4), hover-only reveals (1), `touch-action` (2), iframe (1). Sampled: `aria-label` 15 of 207, live regions about 40 of 102, `svg` 14 of 25, `title` 20 of 70, `:focus-visible` rules about 21 of 92, reduced-motion 6 of 17, forced-colors 5 of 41 | 71 | 25 | 39 | 7 |
| accessible-error-announcement.md | 16 occurrences found, 16 checked | 16 | 6 | 5 | 5 |
| animate-to-from-top-layer.md | 8 occurrences found, 8 checked (one row groups 11 dialogs, one groups 3 layers) | 8 | 6 | 2 | 0 |
| dark-mode.md | 37 occurrences found, 37 checked | 37 | 27 | 9 | 1 |
| declarative-dialog-popover-control.md | 20 occurrences found, 20 checked | 20 | 18 | 0 | 2 |
| dialog.md | 40 occurrences found, 40 checked across 26 overlay surfaces (13 native modal dialogs, 8 hand-rolled, 2 popovers, 3 inline confirmations) | 40 | 25 | 15 | 0 |
| forms.md | 90 occurrences found, 90 checked across 32 controls or control groups, 5 form elements and 11 submit paths | 90 | 46 | 32 | 12 |
| light-dismiss-a-dialog.md | 7 occurrences found, 7 checked (one row groups all 13 native dialogs) | 7 | 7 | 0 | 0 |
| menu.md | 20 menu-pattern surfaces found, 20 checked | 47 | 19 | 24 | 4 |
| optimize-image-priority.md | 13 occurrences found, 13 checked (every `img` site) | 13 | 12 | 1 | 0 |
| prevent-page-scroll-under-modal-dialog.md | 16 occurrences found, 16 checked | 16 | 4 | 12 | 0 |
| required-field-feedback.md | 15 occurrences found, 15 checked | 15 | 7 | 5 | 3 |
| sanitize-untrusted-html.md | 101 occurrences found, 101 checked: 79 HTML-string sinks, 16 data-derived URL sinks, 1 DOMPurify call, 1 iframe, 2 CSSOM style sites, the escape helpers and the served policy | 29 | 22 | 7 | 0 |
| tabs.md | 10 tab-pattern surfaces found, 10 checked (2 real tablists, 8 switchers confirmed as correctly not tabs) | 21 | 15 | 6 | 0 |
| validate-input-after-interaction.md | 15 occurrences found, 15 checked | 15 | 9 | 2 | 4 |

A row is one graded occurrence or one group of identical occurrences. Test files were excluded. The `index.md` row is the browser-target finding above and is not in the row totals.

Each row quotes the code it graded. The quotes were matched mechanically against the cited lines: 415 of 441 single-site rows match within 3 lines. The other 26 elide part of the quote, cite several sites, or quote a term that is absent by design; the 4 partial or fail rows among them were confirmed by hand, the 22 passing ones were not rechecked.

## Reproduced headless

Each run drove the built app at the audited commit in headless Chromium through the hub protocol double. Artifacts are in `~/.cas/artifacts/cassy-bbb8e75581403d3edc2689512df64eaf37780d70a032cb0d79850218dfada14a/cas-f06d/evidence/`; the probes are in `probe/` beside it.

| Finding | Runs | Result | Artifacts |
| --- | --- | --- | --- |
| FORM-61, VAL-11, ERR-11, REQ-06, FORM-45: accounts typed confirmation | desktop light, phone dark | Remove asks for `claude:work`. With `Claude:work` typed (what a phone keyboard's auto-capitalisation gives; the field has no `autocapitalize` attribute) Confirm stays disabled. Enter changes nothing: 0 DOM mutations, no request, no `aria-invalid`, no `aria-describedby`, no alert or status text. The soft keyboard itself was not emulated; the capitalised text was typed directly | `form-61-accounts-confirm-mismatch-desktop-light.json`, `.png`; `form-61-accounts-confirm-mismatch-phone-dark.json`, `.png` |
| ERR-06, VAL-06: New session Workers error not tied to the field | desktop light, phone dark | Workers set to 99, then Start: focus lands on the Workers field and "Workers must be a whole number from 0 to 16." appears in a `role=alert` paragraph with no id. The field has no `aria-invalid` and its `aria-describedby` is still only the hint, so its accessible description stays "Up to 16. None starts the supervisor alone." | `err-06-launch-workers-invalid-desktop-light.json`, `.png`; `err-06-launch-workers-invalid-phone-dark.json`, `.png` |
| MENU-31, MENU-30: command palette arrow keys | desktop, light and dark | After the first ArrowDown, ArrowDown, ArrowUp, Home and End leave focus on `#palette-command-0`; only Tab moves. `aria-activedescendant` on a `type=search` input points at a plain button, and there is no listbox | `menu-31-palette.json`, `menu-31-palette-dark.json`, `menu-31-palette-desktop.png`, `menu-31-palette-desktop-dark.png` |
| MENU-32 (= DLG-07): palette focus return | desktop, light and dark | Opened from the search field and closed with the close button: focus lands on `#command-palette-toggle`, not on the field that opened it | `menu-32-palette-restore.json`, `menu-32-palette-restore-dark.json` |
| MENU-14, MENU-15, MENU-16: header Commands dropdown | desktop, light and dark | No `aria-haspopup` or `aria-expanded` before the first open. Home and End do nothing. Tab past the last of 8 commands goes to the page and wraps while the panel stays open with `aria-expanded=true` | `menu-16-commands-dropdown.json`, `menu-16-commands-dropdown-dark.json`, `menu-16-commands-open-after-tab-desktop.png`, `menu-16-commands-open-after-tab-desktop-dark.png` |
| MENU-01, MENU-02: phone overflow menu | phone 390x844, light and dark | Enter opens it and focus stays on the trigger. Arrows, Home and End do nothing. The popup's role is `group` | `menu-02-phone-overflow.json`, `menu-02-phone-overflow.png`, `menu-02-phone-overflow-dark.json`, `menu-02-phone-overflow-dark.png` |
| TAB-10: New session tabs | desktop, light and dark | An arrow key on the tabs clears the chosen project and switches to Browse | `tab-10-launch-tabs.json`, `tab-10-launch-tabs-dark.json`, `tab-10-launch-open-desktop.png`, `tab-10-launch-after-arrows-desktop.png` and the two `-dark` shots |
| DARK-01: no `color-scheme` meta | desktop, dark OS | With every stylesheet held back the root resolves light (text `rgb(0, 0, 0)`, `color-scheme: normal`). With the meta injected the same moment resolves `rgb(255, 255, 255)`. No pixel was captured: a screenshot cannot complete while CSS blocks rendering | `dark-01-canvas-before-css.json` |
| DARK-05: stored Light on a dark OS | desktop | With `app.js` held back the page paints `rgb(14, 12, 32)`; after the script runs it is `rgb(237, 244, 252)` | `dark-05-override-flip.json`, `dark-05-light-override-before-script.png`, `dark-05-light-override-after-script.png` |
| DARK-33: print from the dark scheme | desktop | Reply text prints as `rgb(184, 179, 217)`, 2.0:1 on white paper, against 8.87:1 when printed from light. The header title is nearly invisible in the PDF | `dark-33-print.json`, `dark-33-print-dark.pdf`, `dark-33-print-light.pdf`, `dark-33-print-dark-page-1.png`, `dark-33-print-light-page-1.png` |
| SAN-11: markup through a number field | desktop light and phone dark with the hub's served policy; desktop light with no policy | Markup sent as `team_accounts` renders in the Accounts sheet's Home gateway block (a broken image and bold text). With the served policy (`cas-cli/src/hub/server.rs:537`, `script-src 'self'`) the `onerror` handler is blocked as a `script-src-attr` violation. With no policy the handler ran. SAN-15 and SAN-16 are the same class and were not run | `san-11-gateway-markup-desktop-light.json`, `.png`; `san-11-gateway-markup-phone-dark.json`, `.png`; `san-11-gateway-markup-desktop-light-no-csp.json`, `.png` |
| IMG-04: reply image shifts the thread | desktop light, phone dark | The 66x50 placeholder grows to 325x183 on desktop (+133px; the line after it moves from y 333 to 466) and to 277x157 on the phone (+107px) | `img-04-reply-image-shift-desktop-light.json`, `img-04-reply-image-shift-phone-dark.json`, `img-04-placeholder-*.png`, `img-04-loaded-*.png` |
| A11Y-27 (= DLG-35): toast under a modal dialog | desktop light, phone dark | The "Command copied" toast is a child of `body`, outside the modal pair dialog. The accessibility tree marks it ignored (reason `activeModalDialog`). On the phone the dialog covers it completely. No status text appears inside the dialog | `dlg-35-toast-under-pair-dialog-desktop-light.json`, `.png`; `dlg-35-toast-under-pair-dialog-phone-dark.json`, `.png` |
| A11Y-43: two level-1 headings | desktop light, phone dark | Desktop with a conversation open has two `h1` ("Conversations" and the project name). The phone shows one | `a11y-43-headings-desktop.json`, `a11y-43-headings-phone-dark.json` |
| Accessibility-tree survey (used to check A11Y-67) | desktop light, phone dark | Snapshots of the conversation list and an open thread. The message group's name carries the time, so A11Y-67 is a pass | `survey-desktop-list.aria.yml`, `survey-desktop-thread.aria.yml`, `survey-phone-dark-list.aria.yml`, `survey-phone-dark-thread.aria.yml` and three `.png` |

Not reproduced:

- **Browser-floor findings** (MENU-03, MENU-09, MENU-34, MENU-36, A11Y-25, A11Y-26, DARK-17): no engine at the floor was available. They follow from the CSS cascade.
- **iOS zoom findings** (FORM-67, FORM-68): no iOS device run. The Safari-only findings (DARK-14, DARK-32) were checked in headless WebKit 27.2 on December 6, 2026, not in Safari; see mechanism 11.
- **A11Y-31** (raw-output diagram tab stops): needs live terminal frames in the fixture.
- **A11Y-28, A11Y-29, A11Y-30** (visible text missing from the accessible name): the static reading is unambiguous.
- **DLG-05, DLG-24** (focus after a dialog reopens, focus before the first inbox render): not run.
- **The remaining forms findings**, including REQ-13 and ERR-14 (empty inbox reply does nothing) and FORM-79 (palette runs a command during IME composition): not run. FORM-79 needs an input method editor.
- **Screen-reader speech**: no screen reader was run. Announcement findings rest on the accessibility tree and the source.

## Fixes by mechanism

Ranked by the number of user-visible findings each fix retires. Duplicates and project-card rows are not counted. "Also covers" lists rows with no visible effect that the same fix would close.

| Rank | Mechanism | Findings retired | Fails | Code sites | Fix task | Guides |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | One shared form submit and validation path | 27 | 17 | 24 | cas-5882 | accessible-error-announcement.md, forms.md, required-field-feedback.md, validate-input-after-interaction.md |
| 2 | One shared field helper | 22 | 6 | 20 | cas-29a9 | forms.md, required-field-feedback.md |
| 3 | One shared menu primitive | 22 | 2 | 21 | cas-4cfb5 | menu.md |
| 4 | Names and structure sweep, held by a markup lint | 20 | 3 | 19 | cas-52b5 | accessibility.md |
| 5 | One announcer that works inside modal dialogs | 12 | 1 | 11 | cas-5e11 | accessibility.md, accessible-error-announcement.md, forms.md |
| 6 | One shared dialog primitive with shared top-layer CSS | 12 | 0 | 12 | cas-eb70 | animate-to-from-top-layer.md, dialog.md |
| 7 | Browser floor decision | 7 | 4 | 7 | cas-7cbc | accessibility.md, dark-mode.md, menu.md |
| 8 | Pre-paint scheme bootstrap in index.html | 5 | 1 | 5 | cas-1c37 | dark-mode.md |
| 9 | One shared scroll-region helper | 5 | 1 | 5 | cas-a595 | accessibility.md |
| 10 | One shared tabs primitive | 2 | 0 | 2 | cas-7cae | tabs.md |
| 11 | Safari-only scheme gaps | 2 | 0 | 2 | cas-56ad | dark-mode.md |
| 12 | One safe-HTML helper | 1 | 0 | 1 | cas-492e | sanitize-untrusted-html.md |
| 13 | Print stylesheet forces the light roles | 1 | 0 | 1 | cas-66a2 | dark-mode.md |
| 14 | Shared img helper reserves the box | 1 | 0 | 1 | cas-b8a0 | optimize-image-priority.md |

### 1. One shared form submit and validation path

Every form-like flow is a real form with a submit button. One helper shows the error beside the field, sets `aria-invalid` and `aria-describedby`, announces it, focuses the first invalid field, clears it on input and ignores Enter during IME composition.

- **Retires (27):** FORM-02, FORM-05, FORM-07, FORM-41, FORM-61, FORM-79, FORM-80, VAL-02, VAL-03, VAL-06, VAL-09, VAL-10, VAL-11, REQ-03, REQ-05, REQ-06, REQ-07, REQ-12, REQ-13, ERR-01, ERR-04, ERR-06, ERR-07, ERR-09, ERR-11, ERR-12, ERR-14
- **Also covers, no visible effect (4):** FORM-03, FORM-06, FORM-08, FORM-81
- **FORM-06 deliberate exception (cas-5882):** Secret entry stays out of a native form so browsers and password managers are not prompted to save a secret. It uses the shared field feedback and composition guard.
- **Pairing (ERR-01):** Update field validity on submit, not blur. Inserting an error above Technical details on blur moves the disclosure during a click or tap. Fields start with `aria-invalid="false"` and link the error on a failed submit.

### 2. One shared field helper

One helper emits the visible label, hint slot and required marker, the input hints (`autocomplete`, `autocapitalize`, `autocorrect`, `spellcheck`, `enterkeyhint`, `name`) and the control type token (16px minimum).

- **Retires (22):** FORM-26, FORM-29, FORM-30, FORM-32, FORM-33, FORM-35, FORM-36, FORM-44, FORM-45, FORM-47, FORM-49, FORM-50, FORM-51, FORM-52, FORM-55, FORM-57, FORM-67, FORM-68, FORM-71, FORM-87, REQ-02, REQ-10
- **Also covers, no visible effect (7):** FORM-13, FORM-14, FORM-15, FORM-16, FORM-18, FORM-25, FORM-59

Outcome (December 5, 2026, cas-29a9): `hub-web/src/field.ts` adds `field` and `fieldMarkup`. A call names a kind (`prose`, `person`, `identifier`, `count`, `search`, `url`, `email`, `secret`, `select`, `radios`, `checkboxes`), a label, a `name` and, for a text control, what Enter does; the kind sets `type`, `autocomplete`, `autocapitalize`, `autocorrect`, `spellcheck` and `inputmode`, and a call cannot override them. The helper writes the `<label for>`, the "(required)" or "(optional)" mark, the hint under the control linked by `aria-describedby`, a `<search>` wrapper around a search field and the Show value button on a secret. The 20 listed sites are built by it; their own label and attribute code is deleted. `src/field.test.ts` holds every other file at its current count of hand-built `input`, `select` and `textarea` (11 in 4 files: choice rows with their own layout, the hidden file input and the conversation list search), so no file can gain one.

- **Size floor (FORM-67, FORM-68, FORM-71):** every `.field-control` is at least 16px and 48px tall at `max-width: 53rem` or on a coarse pointer, with `!important` so no surface rule can undercut it. A wide window with a mouse keeps its 13 to 15px controls; iOS and Android are always inside the rule. The conversation list search (FORM-69), the one text control still written by hand, takes the same 16px text there and keeps its 44px height. Not run on a device: that iOS Safari no longer zooms.
- **FORM-26 deliberate exception:** the composer's label ("Your message") stays hidden from sight. The composer is the only field in a conversation, the header above it names the supervisor and the Send button names who receives the message; a visible label would add a row to the bar that sits above a phone keyboard.
- **FORM-55 deliberate exception:** a secret still cannot be filled from a password manager; paste works. The value is written once to the machine and never read back, so offering to save or fill it would leave a copy in the browser. The decision lives in the `secret` kind.
- **Emoji search (not a listed finding):** its label is hidden from sight as well. The tray is titled "Emoji" and the field sits directly under that title.
- **Renamed:** the pairing field "Your name (shown on the machine)" is "Your name" with the hint "Shown on the machine."; the fleet picker search is labelled "Search" in sight, where it was named "Search <action>" for screen readers only.

### 3. One shared menu primitive

One menu-button module: popup state exposed from the first render, menu roles, roving focus with arrows, Home and End, close on Escape and when focus leaves, focus back on the trigger.

- **Retires (22):** MENU-01, MENU-02, MENU-08, MENU-12, MENU-13, MENU-14, MENU-15, MENU-16, MENU-19, MENU-20, MENU-21, MENU-24, MENU-25, MENU-26, MENU-27, MENU-29, MENU-30, MENU-31, MENU-32, MENU-33, MENU-37, MENU-38
- **Also covers, no visible effect (2):** MENU-22, MENU-28

### 4. Names and structure sweep, held by a markup lint

Fix the listed names, headings, landmarks, table headers and alt text, then add lint rules that keep them fixed: `aria-label` contains the visible text, `aria-label` needs a role, no information in `title` only, no unlabelled section, heading outline, no repeated control name in one view, no state word in a pressed label.

- **Retires (20):** A11Y-28, A11Y-29, A11Y-30, A11Y-32, A11Y-38, A11Y-43, A11Y-44, A11Y-46, A11Y-47, A11Y-48, A11Y-49, A11Y-50, A11Y-58, A11Y-59, A11Y-60, A11Y-61, A11Y-64, A11Y-68, A11Y-69, A11Y-70
- **Also covers, no visible effect (2):** A11Y-39, A11Y-42
- **Same defect under another guide:** A11Y-45 = DLG-20

### 5. One announcer that works inside modal dialogs

One persistent live-region helper. Status text changes in a node that already exists; while a modal dialog is open the message is written inside that dialog, and interstitial "Loading" text is not a live region.

- **Retires (12):** FORM-85, FORM-86, ERR-13, ERR-15, A11Y-27, A11Y-51, A11Y-52, A11Y-53, A11Y-54, A11Y-55, A11Y-56, A11Y-57
- **Same defect under another guide:** DLG-35 = A11Y-27
- **Status:** fixed (cas-5e11): all 12 rows. Deliberate exceptions, each outside the 12 and unchanged: the pair dialog's `.pair-command-status` and `.pair-share-status` (a confirmation inside the dialog already, pinned by journeys), the fleet-ops announcer, the quality panel's failure alert and the accounts panel's loading and unavailable notes (not audited). A11Y-57 keeps a failure until dismissed for every toast that reports a failed attempt (Interrupt control refused, a command not sent, a file that would not open); the toasts that say why a control is unavailable (Show work, Interrupt, Raw output) and the blocked-pop-up prompt stay polite, expire, and are retired when the state they name changes.

### 6. One shared dialog primitive with shared top-layer CSS

One open and close module for every modal: heading title, initial focus on a control, focus back on the opener, one cancel path, entry and exit transitions from one stylesheet block.

- **Retires (12):** DLG-02, DLG-05, DLG-09, DLG-15, DLG-20, DLG-22, DLG-24, DLG-26, DLG-29, DLG-30, DLG-84, DLG-85
- **Also covers, no visible effect (3):** DLG-11, DLG-18, DLG-25
- **Same defect under another guide:** DLG-07 = MENU-32
- **Status:** fixed (cas-eb70): 11 of the 12 rows, plus DLG-11, DLG-18, DLG-25 (no visible effect), A11Y-45 (= DLG-20) and DLG-07 (= MENU-32, retired by the palette change). `hub-web/src/modal.ts` is the one open, close, cancel and focus-return path (`openModal`, `dismissModal`, `closeModal`, `bindModal`): the pair dialog, command palette, Paired machines, connection log, raw output, worker timeline, New session, image viewer, installation inventory, operator inbox, quality panel, accounts panel, fleet sheet and the supervisor command confirmation all use it, and one block in `styles.css` gives every `dialog` its fade in, and its fade out where the engine keeps a closed dialog in the top layer (`overlay`; Chromium today, any other closes at once, so the page is never held behind a fading dialog). Deliberate exceptions: DLG-26 (the phone Attention and Tasks sheets are the context rail laid over the thread, rebuilt with every shell redraw; hosting it in a native dialog is its own change, so it keeps its hand-rolled inert, Tab cycle and Escape for now and is filed as a follow-up); DLG-30 is fixed as the row proposes (`aria-describedby` on the confirmation names the task and folder) and the confirmation stays an inline step of the write-access form, not a modal; DLG-25 stays at level 2 (A11Y-45 asks for h2 and the page owns the h1); the emoji picker and slash menus are non-modal and not among the 12. DLG-05 and DLG-24 were fixed by construction and are not browser-run: the batched UI walk confirms them. Escape and Cancel are the confirmation's only dismissals; an outside press no longer dismisses it, as it cannot reach the page behind a modal.

### 7. Browser floor decision

Resolved by raising the supported floor; see [Browser target](#browser-target-indexmd) for the decision and versions.

- **Retires (7):** MENU-03, MENU-09, MENU-34, MENU-36, A11Y-25, A11Y-26, DARK-17
- **Same defect under another guide:** DLG-42 = MENU-09, DLG-44 = MENU-03, FORM-72 = A11Y-25

### 8. Pre-paint scheme bootstrap in index.html

`<meta name="color-scheme">` in the head, the stored Appearance applied by a small same-origin render-blocking script before the stylesheet, static theme-color metas per scheme, one splash colour in the manifest.

- **Retires (5):** DARK-01, DARK-05, DARK-08, DARK-09, DARK-10

### 9. One shared scroll-region helper

One helper for scrollable boxes: focusable only while it overflows, with a role and a name; consecutive diagram lines share one tab stop.

- **Retires (5):** A11Y-31, A11Y-33, A11Y-34, A11Y-35, A11Y-36

Outcome (December 5, 2026, cas-a595): `hub-web/src/scroll-region.ts` (`scrollRegion`) is the one helper. A box it manages is a Tab stop (`tabindex="0"`) only while its content overflows, and carries its role and name only then; a box that fits keeps `tabindex="-1"`, so a repaint can still hand it focus back. A change to the box or its content re-measures it. Closed by it: A11Y-31 (consecutive box-drawing lines in Raw output share one `transcript-diagram` well named "Terminal diagram", so a 20-row diagram is one stop, and the lines inside carry no label), A11Y-33 (the thread is a `region` named "Conversation with <supervisor>" while it scrolls), A11Y-34 (a code frame's `.code-frame-content` and its `pre` are each a region named for the filename while they scroll; the content box is covered too because its 18rem cap is what scrolls a tall block), A11Y-35 and A11Y-36 (an opened detail is a region named for its file or its row while it scrolls). The evidence-table scroller moved onto the helper as well. A11Y-32 (the diagram line's `aria-label` on a paragraph) is gone with A11Y-31, since the paragraphs are no longer labelled; mechanism 4 has nothing left to do for it. Left as is: the Raw output log itself is named by its owner (`aria-label="Raw output"` in `main.ts`), so the helper manages only its Tab stop, and the image viewer's canvas, which pans and zooms rather than scrolls.

### 10. One shared tabs primitive

One tablist module: arrows move focus, Enter, Space or click selects, each panel keeps its own selection, one selected-tab style with the forced-colors rule.

- **Retires (2):** TAB-10, TAB-12
- **Also covers, no visible effect (4):** TAB-01, TAB-05, TAB-08, TAB-11

Outcome (December 5, 2026, cas-7cae): `hub-web/src/tabs.ts` is the one tablist module (`bindTablist`, `markSelectedTab`), and `styles.css` holds one selected-tab rule with its forced-colors rule on `[role="tablist"] [role="tab"]`. Conversation / Team binds it with automatic activation (an arrow selects, as before); New session binds it with manual activation. Closed by it: TAB-10 (arrows move focus only, so the chosen project survives; click, Enter or Space picks the tab), TAB-12 (the weight change is gone and the strip has the forced-colors rule), TAB-01 and TAB-08 (`aria-controls` dropped from all four tabs), TAB-11 (Home and End work on both strips). Left as is: TAB-05, because no tab panel here uses `hidden="until-found"`; move the Team panel's padding and background into a wrapper if one ever does.

### 11. Safari-only scheme gaps

Scrollbar fallback block as the guide gives it; an explicit scheme parameter on the embedded visual reply page. Check on Safari first: neither was run.

- **Retires (2):** DARK-14, DARK-32

Outcome (December 6, 2026, cas-56ad): checked in headless Playwright WebKit 27.2 on a Linux host, not in Safari. Safari cannot run on this host, and a run on the Mac would open a visible browser, which a standing operator rule forbids; the supervisor decided that headless WebKit stands in for Safari for both findings. The device scheme was emulated. DARK-32 reproduced: with the device light and Commander dark, a visual reply page that declares `light dark` showed its light set in a dark sheet, and the reverse with the device dark; a page that declares no scheme kept its own background. That includes a real release report built on the shared tokens (`docs/release-reports/v4.74.1.html`), which selects its colours through `@media screen and (prefers-color-scheme: dark)`, so setting `color-scheme` alone left it unchanged; its `html[data-scheme]` rules are for a page that sets the attribute itself, and a sandboxed frame has no script to do that. Fixed: the frame's URL carries `?theme=light|dark` (`framedPageUrl` in `attachment-sheet.ts`) and the hub (`visual_pages.rs`, `declare_scheme`) rewrites a whole-page response that declares both schemes. It adds, after the doctype, a screen-only `color-scheme` rule for `light-dark()`, and it rewrites each `@media` query in the page's own `<style>` elements that tests `prefers-color-scheme`, so that on screen the query answers for the frame's scheme and in print it is the query as the page wrote it: `screen and (prefers-color-scheme: dark)` becomes `screen` under dark and `not all` under light, and a bare `(prefers-color-scheme: dark)` becomes `screen, print and (prefers-color-scheme: dark)` under dark and `print and (prefers-color-scheme: dark)` under light. Nothing is injected into the page's own tokens, so every report keeps its own print palette under either scheme. A query shape it does not read (`or`, `not`, nesting), a page over 4 MiB, a ranged read, a sub-asset, a page that declares one scheme or none, and a tab opened from the card stay as stored. Checked in headless WebKit over all 150 committed reports in `docs/release-reports`, served through a JavaScript port of `with_scheme` because the Rust was not built locally: print media, both `?theme` values on both device schemes, full page, against the same report without the rewrite (what `main` serves), 600 comparisons, all 0 pixels differ; screen, the forced dark scheme on a light device equals the same report on a dark device, and the forced light scheme on a dark device equals the report on a light device, 300 comparisons, all 0 pixels differ. The control that the screen check can fail: the report in its native light and native dark renders differs by 629,046 to 630,000 pixels for every one of the 150. The Rust path is covered by its unit tests and branch CI. Limits: only `<style>` elements are rewritten, not `<link media>`, `<source media>` or CSS fetched as a sub-asset; and the 72 reports without `html[data-scheme]` rules (all from v3.x) follow the scheme through `prefers-color-scheme` alone, as they do on `main`. DARK-14 did not reproduce as written: WebKit 27.2 supports `scrollbar-color`, so the window (scrollbar-width without scrollbar-color) cannot run. The mechanism was measured instead with `scrollbar-color` stripped and the `@supports` condition forced true: the old rules left no gutter and no designed thumb (`thin` switched the `::-webkit-scrollbar` rules off), the fixed rules gave an 8px gutter with the designed thumb (#c4132b in the probe), and the fixed rules on the real engine are unchanged. The scrollbar fallback is accepted on conformance to the guide plus these captures; it is not exercised on Safari 18.2 to 26.1.

### 12. One safe-HTML helper

A tagged template that escapes every interpolation by default, used at every HTML-string sink, so a value typed as a number cannot carry markup.

- **Retires (1):** SAN-11
- **Also covers, no visible effect (5):** SAN-15, SAN-16, SAN-19, SAN-20, SAN-21

Outcome (December 5, 2026, cas-492e): `hub-web/src/html.ts` adds `html` (escapes every interpolation), `trustedHtml` (the marked exception) and `setHtml` (the one way to put `html` into an element). Closed by it: SAN-11 (the Accounts Home gateway section is built with `html`, so a string in `team_accounts`, `recent_requests`, `recent_failed` or `recent_minutes` shows as text), SAN-15 and SAN-16 (every builder and sink in `quality-panel.ts`), SAN-19 and SAN-20 (the footer refresh moves the parsed nodes with `replaceChildren`), SAN-21 (`main.ts` uses the `escapeHtml` that `cloud-brand.ts` re-exports from `html.ts`; its two local copies are deleted). Not migrated: the other raw `innerHTML`, `outerHTML` and `insertAdjacentHTML` sinks, 72 in 14 files, still escape by hand and were not retired as a class; `src/html.test.ts` holds each file at its current count, so no file can gain one and a migrated file lowers its own.

### 13. Print stylesheet forces the light roles

In `@media print`, reset to the light colour roles and `color-scheme: light`.

- **Retires (1):** DARK-33

### 14. Shared img helper reserves the box

Reply images get their box reserved before the bytes arrive (fixed placeholder height or `aspect-ratio` from artifact metadata).

- **Retires (1):** IMG-04

## Findings

All 197 rows graded partial or fail. Status: **visible** is counted above; **duplicate** repeats the named row; **card** is on the project card and goes to its rebuild; **no visible effect** is listed and not filed.

| ID | Guide: section | Surface | file:line | Grade | User-visible effect | Fix | Mechanism | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| MENU-01 | menu.md: Commands, links, and what makes a menu | Phone header "More conversation actions" (⋯) overflow | src/conversation-shell.ts:151 | partial | Screen reader hears a plain button and a group, never "menu"; four commands (Commands, Show work, Attention, Tasks & progress) are not menu items; Show work is an `aria-pressed` toggle inside the popup instead of a checkable item, and the popup closes before its new state can be seen | Build it on the shared menu primitive: `aria-haspopup="menu"` on the trigger, menu/menuitem roles in the fallback, Show work as `menuitemcheckbox` | 3. One shared menu primitive | visible |
| MENU-02 | menu.md: Keyboard and focus | Phone header "More conversation actions" (⋯) overflow | src/main.ts:6178 | partial | At 848px wide or narrower with a keyboard: Enter opens the popup but focus stays on ⋯; ArrowDown, ArrowUp, Home and End do nothing; each action is reached with Tab. Escape and focus return work natively | Add the shared key handling: ArrowDown opens and enters, arrows/Home/End move, keyboard open focuses the first item | 3. One shared menu primitive | visible |
| MENU-03 | menu.md: Fallbacks & browser support for Popover | Phone header "More conversation actions" (⋯) overflow | src/styles.css:2657 | fail | Chrome/Edge 110-115, Firefox 115-124, Safari 16.4-16.6: the `:popover-open` rule is dropped as invalid, so all four actions stay inline in the phone header and the ⋯ button is shown but does nothing | Load `@oddbird/popover-polyfill` behind a feature test and write the open state as `:is(:popover-open, .\:popover-open)`; or raise the stated browser floor | 7. Browser floor decision | visible |
| MENU-08 | menu.md: Open and position the menu | App switcher (Commander / Explorer) | src/conversation-shell.ts:372 | partial | Popover is not the trigger's next sibling, so browsers add an implicit `aria-details` link and a screen reader may announce "has details" on the Cassy Cloud button | Emit the `<nav popover>` directly after `#app-switcher-toggle` | 3. One shared menu primitive | visible |
| MENU-09 | menu.md: Fallbacks & browser support for Popover | App switcher (Commander / Explorer) | src/styles.css:1769 | fail | Chrome/Edge 110-115, Firefox 115-124, Safari 16.4-16.6: nothing hides the `<nav>`, so the switcher card is permanently painted, fixed, over the conversation-list header, and the Cassy Cloud button cannot open or close it | Add the popover polyfill behind a feature test plus `@supports not selector(:popover-open) { [popover]:not(.\:popover-open) { display: none; } }` | 7. Browser floor decision | visible |
| MENU-12 | menu.md: Commands, links, and what makes a menu | Composer slash-command picker (type "/") | src/supervisor-commands.ts:61 | partial | Arrow-key composite with no menu or listbox roles and no expanded state on the textarea: a screen reader user typing "/" is not told a command list appeared | Give the picker the shared menu primitive's fallback roles and an open-state announcement | 3. One shared menu primitive | visible |
| MENU-13 | menu.md: Keyboard and focus | Composer slash-command picker (type "/") | src/supervisor-commands.ts:104 | partial | ArrowDown/ArrowUp enter and wrap, Escape returns to the textarea (good); Home and End do nothing; Shift+Tab from the textarea walks back through every command | Add Home/End and one tab stop (roving tabindex) via the shared primitive | 3. One shared menu primitive | visible |
| MENU-14 | menu.md: Open and position the menu | Header "Commands" dropdown (supervisor commands) | src/conversation-shell.ts:151 | partial | Before first use a screen reader hears only "Supervisor commands, button": no popup hint and no collapsed state; on a phone the expanded state is set on the hidden button, not on the visible ⋯ | Render `aria-haspopup="menu" aria-expanded="false"` in the markup and keep it in sync from one place | 3. One shared menu primitive | visible |
| MENU-15 | menu.md: Keyboard and focus | Header "Commands" dropdown (supervisor commands) | src/supervisor-commands.ts:126 | partial | Arrows wrap and Escape returns focus to the trigger (good). Home and End do nothing; a mouse click on Commands moves focus into the list instead of leaving it on the trigger | Enter the menu only on keyboard open; add Home/End and roving tabindex | 3. One shared menu primitive | visible |
| MENU-16 | menu.md: Implementing the interaction | Header "Commands" dropdown (supervisor commands) | src/supervisor-commands.ts:144 | fail | Keyboard: Tab from the last command leaves the page (the panel is the last element in `<body>`) while the dropdown stays open with `aria-expanded="true"`; Shift+Tab from the first command lands on unrelated content before it. Focus never returns to the trigger unless Escape is pressed | Close on outside focus (`focusin`) and on Tab, restoring focus to the trigger; mount the panel next to its trigger | 3. One shared menu primitive | visible |
| MENU-19 | menu.md: Commands, links, and what makes a menu | Fleet agent row "⋯ Actions for <worker>" menu (desktop rail) | src/fleet-ops-view.ts:172 | partial | Announced as a menu but not one tab stop: Tab walks every item; the permission reason line sits inside `role="menu"` as a stray child | Roving tabindex (one tab stop) and move the reason line outside the menu container | 3. One shared menu primitive | visible |
| MENU-20 | menu.md: Keyboard and focus | Fleet agent row "⋯ Actions for <worker>" menu (desktop rail) | src/fleet-ops-view.ts:201 | partial | Arrows wrap, Escape closes and returns focus to ⋯ (main.ts:5892-5904, good). Home and End do nothing; ArrowDown on the closed trigger does not open it; a mouse click on ⋯ moves focus onto the first item | Add Home/End and ArrowDown-to-open; enter the menu only on keyboard open | 3. One shared menu primitive | visible |
| MENU-21 | menu.md: Implementing the interaction | Fleet agent row "⋯ Actions for <worker>" menu (desktop rail) | src/main.ts:5892 | partial | Tabbing or clicking away leaves the menu open and its trigger `aria-expanded="true"` | Close on outside focus and outside press, restoring focus to the trigger | 3. One shared menu primitive | visible |
| MENU-22 | menu.md: Separators and checkable items | Fleet agent row "⋯ Actions for <worker>" menu (desktop rail) | src/fleet-ops-view.ts:181 | partial | none visible (theoretical): the guide asks for `<hr>`, never a styled div | Use `<hr>` for the divider | 3. One shared menu primitive | no visible effect |
| MENU-24 | menu.md: Keyboard and focus | Fleet task row "Assign…" worker menu (desktop rail) | src/fleet-ops-view.ts:330 | partial | Same as MENU-19 to MENU-21: no Home/End, every worker is a tab stop, stays open when focus leaves | Move to the shared menu primitive | 3. One shared menu primitive | visible |
| MENU-25 | menu.md: Open and position the menu | Fleet header "Focus epic…" menu (desktop rail) | src/fleet-ops-view.ts:385 | partial | The same kind of menu is announced as a popup menu on Assign… but as a plain expandable button on Focus epic… | Add `aria-haspopup="menu"` (one trigger helper for every fleet menu) | 3. One shared menu primitive | visible |
| MENU-26 | menu.md: Keyboard and focus | Fleet header "Focus epic…" menu (desktop rail) | src/fleet-ops-view.ts:439 | partial | Same as MENU-20 and MENU-21: no Home/End, every epic a tab stop, no outside dismissal; a long epic list (scrolls at 20rem, styles.css:818) has no jump keys | Move to the shared menu primitive | 3. One shared menu primitive | visible |
| MENU-27 | menu.md: Commands, links, and what makes a menu | Phone fleet agent action sheet (⋯ on a worker row) | src/fleet-sheet.ts:16 | partial | A menu nested in a dialog where both Tab and the arrows move between the same items: two navigation models at once, and "menu" semantics with more than one tab stop | Inside the sheet either drop the menu roles (plain button list in a dialog) or keep the menu and make it one tab stop | 3. One shared menu primitive | visible |
| MENU-28 | menu.md: Commands, links, and what makes a menu | Phone fleet task action sheet (⋯ on a task row) | src/fleet-ops-view.ts:283 | partial | none visible (theoretical): a one-item "menu" inside a dialog; the role adds an announcement without any menu behaviour | Render the single action as a plain button in the sheet | 3. One shared menu primitive | no visible effect |
| MENU-29 | menu.md: Commands, links, and what makes a menu | Phone fleet picker sheet (Assign to / Focus epic with search) | src/fleet-ops-view.ts:237 | partial | A search field driving a `role="menu"` is a filterable choice list, not a menu: screen readers get "menu" for what behaves as a filtered list | Model it as a labelled list of buttons (or listbox) under the search field; keep the existing "No matches" status | 3. One shared menu primitive | visible |
| MENU-30 | menu.md: Commands, links, and what makes a menu | Command palette ("Appearance & commands", Ctrl/Cmd+K) | src/main.ts:6317 | partial | The active-descendant points at a button the field neither owns nor controls, so the "Enter runs this" row is likely not announced; commands are a flat run of buttons | Either make the field a combobox over a listbox, or give the list the shared menu primitive and drop `aria-activedescendant` | 3. One shared menu primitive | visible |
| MENU-31 | menu.md: Keyboard and focus | Command palette ("Appearance & commands", Ctrl/Cmd+K) | src/main.ts:6323 | fail | ArrowDown in the filter moves focus onto the first command, then the arrow keys stop: ArrowDown, ArrowUp, Home and End do nothing and ArrowUp cannot return to the filter; every further command needs Tab | Arrow/Home/End movement across visible commands, ArrowUp from the first back to the filter | 3. One shared menu primitive | visible |
| MENU-32 | menu.md: Keyboard and focus | Command palette ("Appearance & commands", Ctrl/Cmd+K) | src/main.ts:6248 | partial | Opened with Ctrl/Cmd+K from the list search, then closed with × or an Appearance choice: focus jumps to the Appearance & commands button instead of returning to where it was. Escape restores correctly (native) | Restore focus to the element that had it before opening; fall back to the toggle only when that element is gone | 3. One shared menu primitive | visible |
| MENU-33 | menu.md: Separators and checkable items | Command palette Appearance rows (System / Light / Dark) | src/main.ts:4815 | partial | One-of-three choice exposed as "current" instead of checked/not checked; the check mark is a separate element rather than drawn from the state attribute | `menuitemradio` + `aria-checked` in a labelled group, check drawn from `[aria-checked="true"]::before` | 3. One shared menu primitive | visible |
| MENU-34 | menu.md: Fallbacks & browser support for `:has()` | Command palette Enter-target highlight | src/styles.css:3106 | partial | Firefox 115-120 (inside the floor): the highlighted row and its "Enter ↵" hint never appear, so nothing shows which command Enter will run | Toggle a class on the dialog from the field's focus/blur and select on it | 7. Browser floor decision | visible |
| MENU-36 | menu.md: Fallbacks & browser support for `:has()` | Conversation list search Enter-target highlight | src/styles.css:3107 | partial | Firefox 115-120: the row Enter will open is not marked and shows no "Enter ↵" hint while typing a search | Toggle a class on the sidebar from the field's focus/blur and select on it | 7. Browser floor decision | visible |
| MENU-37 | menu.md: Commands, links, and what makes a menu | Accounts sheet per-account "⋯ More actions" | src/accounts-panel.ts:302 | partial | Looks like an overflow menu button but is a disclosure that expands a wrapped row of buttons in place: the expectation of a menu (arrows, closes on choice or outside press) is not met | Either restyle as a visible disclosure ("Actions ▾") or build it on the shared menu primitive | 3. One shared menu primitive | visible |
| MENU-38 | menu.md: Keyboard and focus | Accounts sheet per-account "⋯ More actions" | src/accounts-panel.ts:143 | partial | With an account's actions open, Escape closes the whole Accounts sheet instead of the open actions; nothing closes them on outside press, and several rows can be open at once | Escape closes the open actions first and returns focus to its ⋯; opening one row closes the others | 3. One shared menu primitive | visible |
| TAB-01 | tabs.md: Basic markup | Conversation / Team tabs | src/conversation-shell.ts:380 | partial | none visible (theoretical): roles, name, `aria-selected`, `type=button` and the initial state are right; the guide says not to add `aria-controls` to tabs | Drop `aria-controls` from both tabs | 10. One shared tabs primitive | no visible effect |
| TAB-05 | tabs.md: Styling | Conversation / Team tab panels | src/styles.css:1885 | partial | none visible (theoretical) while the panel is hidden with boolean `hidden`; the padding and background on the panel element would show as an empty strip if it moved to `hidden="until-found"` | Move padding and background to a wrapper inside the panel | 10. One shared tabs primitive | no visible effect |
| TAB-08 | tabs.md: Basic markup | New session "Known projects / Browse" tabs | src/launch-session.ts:337 | partial | none visible (theoretical): roles, name (`aria-label="How to find the project"`), `aria-selected` and initial state are right; `aria-controls` should not be on tabs | Drop `aria-controls` from both tabs | 10. One shared tabs primitive | no visible effect |
| TAB-10 | tabs.md: Keyboard interaction | New session "Known projects / Browse" tabs | src/launch-session.ts:510 | partial | Pick a project, move focus back to the tabs and press an arrow: the chosen project is silently cleared ("Choose a project" returns, Start disables) and Browse starts loading a folder listing. The guide asks for selection by activation when selecting has side effects or fetches | Arrow keys move focus only; Enter/Space/click selects (manual activation), or keep each mode's selection across switches | 10. One shared tabs primitive | visible |
| TAB-11 | tabs.md: Keyboard interaction | New session "Known projects / Browse" tabs | src/launch-session.ts:507 | partial | none visible (theoretical): with two tabs Home/End reach the same places as the arrows; the app's two tab strips answer different keys | Add Home/End via the shared key handler | 10. One shared tabs primitive | no visible effect |
| TAB-12 | tabs.md: Indicating the selected tab | New session "Known projects / Browse" tabs | src/styles.css:2828 | partial | The selected tab changes font weight, so the labels shift sideways on every switch; there is also no forced-colors rule for this strip, unlike the Conversation/Team tabs (see Not sure 6) | Remove the weight change; reuse the Conversation/Team underline and forced-colors rule | 10. One shared tabs primitive | visible |
| DLG-02 | dialog.md: Accessible name and initial focus | Pair machine dialog (code and cleanup steps) | src/pair-dialog-markup.ts:196 | partial | Keyboard: focus lands on the non-interactive flow container, not a control; a first Tab is needed. The form step (:172-173) correctly autofocuses the first empty field | Put autofocus on the primary control (Copy or Close) | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-05 | dialog.md: Opening | Paired machines dialog (shell rebuild while open) | src/main.ts:4829 | partial | On every shell rebuild while the register is open, the dialog is closed and re-shown: a close event fires and focus restarts in the dialog; the comment at :5446-5456 records focus used to fall to the page | Keep the dialog on document.body outside #app (as launch, inbox and raw output do) so a rebuild never re-opens it | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-07 | dialog.md: Accessible name and initial focus | Command palette close button | src/main.ts:6248 | partial | Keyboard: opened with Ctrl+K from the composer, Esc returns focus to the composer, but the x button sends focus to the toolbar toggle; two close paths, two focus destinations | Drop the manual focus call and let the browser return focus to the invoker | 6. One shared dialog primitive with shared top-layer CSS | duplicate of MENU-32 |
| DLG-09 | dialog.md: Accessible name and initial focus | New session sheet focus return | src/launch-session.ts:472 | partial | Keyboard: on close, focus is always forced to the New session toggle, even when the sheet was opened from another control | Restore by hand only when the browser's own restoration lost focus (the guarded pattern at src/main.ts:2793) | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-11 | dialog.md: Accessible name and initial focus | Connection log dialog | src/main.ts:2139 | partial | none visible (theoretical) | Give the h2 an id and use aria-labelledby | 6. One shared dialog primitive with shared top-layer CSS | no visible effect |
| DLG-15 | dialog.md: Accessibility | Image viewer (lightbox) | src/image-viewer.ts:118 | partial | Keyboard: Tab can never leave the dialog to browser UI; Escape is handled twice. No breakage seen in code | Delete the keydown Escape branch and the Tab wrap; keep only the cancel listener | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-18 | dialog.md: Accessible name and initial focus | Accounts panel focus handling | src/accounts-panel.ts:121 | partial | none visible (theoretical): focus is forced to the Accounts toggle on every close regardless of invoker | Guard the manual restore; use autofocus on the close button | 6. One shared dialog primitive with shared top-layer CSS | no visible effect |
| DLG-20 | dialog.md: Accessibility | Quality panel title and focus | src/quality-panel.ts:118 | partial | Screen reader: the dialog has no heading to navigate to; focus is forced by script on close | Make the title a heading and guard the manual focus restore | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-22 | dialog.md: Accessibility | Fleet action sheet (phone) | src/fleet-sheet.ts:31 | partial | Keyboard: Tab is re-implemented in script over native containment; no breakage seen in code | Remove the manual Tab cycle from the native dialog | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-24 | dialog.md: Accessible name and initial focus | Operator inbox dialog (first open) | src/inbox/inbox-view.ts:113 | partial | First open: the modal is shown before any content exists, so aria-labelledby points at a missing id and there is no control to take focus until the snapshot resolves | Render the heading and close button before showModal | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-25 | dialog.md: Accessibility | All modal dialog titles | src/launch-session.ts:330 | partial | none visible (theoretical): level is consistent (h2) but the guide asks for level 1 in a modal; the palette has no heading | One level-1 title component for every modal | 6. One shared dialog primitive with shared top-layer CSS | no visible effect |
| DLG-26 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Attention sheet and Tasks sheet (phone) | src/attention-sheet.ts:35 | partial | Hand-rolled modal rebuilding inert, focus trap, Escape and focus return. Works by reading, but it is not in the top layer (z-index 20, src/styles.css:2677), so the toast (z-index 30) and emoji tray (z-index 100) paint over it; only siblings inside .conversation-shell are made inert | Present the sheet in a native dialog with showModal() | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-29 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Supervisor command confirmation | src/supervisor-commands.ts:243 | partial | Screen reader hears an alert dialog, but the page behind is not inert: virtual cursor and pointer can leave it while Tab is trapped on two buttons | Use a native modal dialog for the confirmation, autofocus on Cancel | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-30 | dialog.md: Accessible name and initial focus | Write access confirmation (grant or revoke) | src/write-grant-view.ts:79 | partial | Screen reader: announces "Confirm write access" then the focused button; the question itself (which task, which folder) is not part of the announcement. Not modal either | Reference the question with aria-describedby, or move to a native confirm dialog | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-35 | dialog.md: Rule 3: The overlay is not a dialog | Toast | src/main.ts:3108 | partial | A toast raised while a modal dialog is open is painted under the dialog and backdrop and sits in the inert page, so it is neither seen nor announced; the code works around it per dialog (src/main.ts:6416-6417: "a toast outside a modal dialog is not read") | Make the toast a popover=manual element (top layer) with a fallback, or host it inside the open dialog | 5. One announcer that works inside modal dialogs | duplicate of A11Y-27 |
| DLG-42 | declarative-dialog-popover-control.md: Fallbacks & browser support for Popover | App switcher (floor browsers) | src/styles.css:1769 | fail | Chrome/Edge 110-113, Firefox 115-124, Safari 16.4-16.x (all inside the declared floor): the popover attribute is unknown, so the nav is always rendered in the list header and the toggle does nothing. Only where an Explorer link is configured (src/conversation-shell.ts:372) | Conditionally load the popover polyfill with the guide's `:is(:popover-open, .\:popover-open)` and hide-before-load rules, or raise the floor | 7. Browser floor decision | duplicate of MENU-09 |
| DLG-44 | declarative-dialog-popover-control.md: Fallbacks & browser support for Popover | Conversation "More" menu (floor browsers, phone) | src/styles.css:2657 | fail | Same floor browsers on a phone: the rule is dropped as an invalid selector, so the menu falls back to `display: contents` (:1969) and every action sits inline in the header beside a More button that does nothing; each tap on one of those actions also throws a SyntaxError from the capture listener | Same popover fallback as DLG-42, and guard the matches() call | 7. Browser floor decision | duplicate of MENU-03 |
| DLG-68 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | All native modal dialogs (base rule) | src/styles.css:1201 | partial | none visible (theoretical) unless the document itself scrolls behind the dialog; see Not sure | Add `dialog:modal { overscroll-behavior: contain; }` once | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-69 | prevent-page-scroll-under-modal-dialog.md: 2. Turn `::backdrop` into a scroll container and contain its scroll | All dialog backdrops | src/styles.css:1204 | partial | none visible (theoretical): wheel or touch over the dimmed area can chain to the page if the page scrolls | Add `dialog::backdrop { overflow: hidden; overscroll-behavior: contain; }` once | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-72 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Pair dialog outer scroller | src/styles.css:2780 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-74 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Accounts panel | src/accounts-panel.css:4 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-75 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Quality panel | src/quality-panel.css:3 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-76 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Paired machines dialog | src/styles.css:2756 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-77 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Connection log dialog | src/styles.css:1115 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-78 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Fleet action sheet (phone) | src/styles.css:3137 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-79 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Command palette list | src/styles.css:1224 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-80 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Raw output drawer and worker timeline transcript | src/styles.css:3187 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-81 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Browser installations dialog body | src/styles.css:3208 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-82 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Operator inbox body | src/styles.css:3229 | partial | none visible (theoretical) | Covered by the one shared rule | Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal) | no visible effect |
| DLG-84 | animate-to-from-top-layer.md: 3. Entry Animations with `@starting-style` | Raw output drawer | src/styles.css:3195 | partial | The drawer fades in but disappears instantly on close, and its backdrop pops in and out. Reduced motion is respected (no animation) | Use the guide's @starting-style entry plus the data-closing exit fallback | 6. One shared dialog primitive with shared top-layer CSS | visible |
| DLG-85 | animate-to-from-top-layer.md: 3. Entry Animations with `@starting-style` | Worker timeline drawer | src/worker-timeline.ts:36 | partial | Same as DLG-84: fade in, hard cut out | Same shared rule | 6. One shared dialog primitive with shared top-layer CSS | visible |
| FORM-02 | forms.md: 1. Semantic Structure and Form Element | Pair create step (email + Create pairing code) | src/pair-dialog-markup.ts:196 | fail | Enter in the email field does nothing; the email constraint is never evaluated (see VAL-03) | Wrap the step in a form with a submit button | 1. One shared form submit and validation path (real form element and submit button) | visible |
| FORM-03 | forms.md: 1. Semantic Structure and Form Element | Message composer | src/composer-markup.ts:11 | partial | none visible on desktop (Enter is hand-rolled at src/main.ts:3572); no native submit semantics for the phone keyboard (see FORM-57) | Make the composer a form; Send becomes type=submit | 1. One shared form submit and validation path (real form element and submit button) | no visible effect |
| FORM-05 | forms.md: 1. Semantic Structure and Form Element | New session sheet | src/launch-session.ts:356 | fail | Enter in the Workers field or project filter does not start the session; keyboard users must Tab to Start | Wrap the form view in a form; Start becomes type=submit | 1. One shared form submit and validation path (real form element and submit button) | visible |
| FORM-06 | forms.md: 1. Semantic Structure and Form Element | Secret entry (ask for a secret) | src/attention-objects.ts:213 | partial | none visible (theoretical): Enter is hand-rolled at :259 | Keep the div if password-save prompts must stay off; record it as the one exception | 1. One shared form submit and validation path (real form element and submit button) | no visible effect |
| FORM-07 | forms.md: 1. Semantic Structure and Form Element | Write-access grant panel | src/write-grant-view.ts:142 | fail | Enter in Folder or Reason does nothing; keyboard user must Tab to Review grant | Build the panel as a form with a submit button | 1. One shared form submit and validation path (real form element and submit button) | visible |
| FORM-08 | forms.md: 1. Semantic Structure and Form Element | Add workers panel | src/fleet-ops-view.ts:421 | partial | none visible (theoretical): two selects and a button, no text field | Use a form element for consistency | 1. One shared form submit and validation path (real form element and submit button) | no visible effect |
| FORM-13 | forms.md: 1. Semantic Structure and Form Element | New session project filter | src/launch-session.ts:341 | partial | none visible (theoretical): filter is not listed as a search landmark | Wrap in role=search | 2. One shared field helper (visible label, hint slot, required marker) | no visible effect |
| FORM-14 | forms.md: 1. Semantic Structure and Form Element | Command palette filter | src/main.ts:4799 | partial | none visible (theoretical) | Wrap in role=search | 2. One shared field helper (visible label, hint slot, required marker) | no visible effect |
| FORM-15 | forms.md: 1. Semantic Structure and Form Element | Fleet picker search | src/fleet-ops-view.ts:224 | partial | none visible (theoretical) | Wrap in role=search | 2. One shared field helper (visible label, hint slot, required marker) | no visible effect |
| FORM-16 | forms.md: 1. Semantic Structure and Form Element | Emoji picker search | src/emoji-picker.ts:28 | partial | none visible (theoretical) | Wrap in role=search | 2. One shared field helper (visible label, hint slot, required marker) | no visible effect |
| FORM-18 | forms.md: 1. Semantic Structure and Form Element | Name attributes: inbox sign-in name and reply | src/inbox/inbox-view.ts:227 | partial | none visible (theoretical): values are read from the element | Add name to both controls | 2. One shared field helper (input hints) | no visible effect |
| FORM-25 | forms.md: Selection Control Decision Matrix | Add workers "How many" | src/fleet-ops-view.ts:426 | partial | none visible (theoretical): four exclusive options hidden behind a select | Use four radios | 2. One shared field helper (visible label, hint slot, required marker) | no visible effect |
| FORM-26 | forms.md: 2. Accessible Labeling and State | Message composer label | src/conversation-shell.ts:185 | partial | Sighted users get only the placeholder as the label; it disappears once they type | Keep a visible label or persistent hint | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-29 | forms.md: 2. Accessible Labeling and State | New session Workers field | src/launch-session.ts:352 | partial | Screen reader hears the hint twice: once in the name (it is inside the label), once as the description | Move the hint outside the label | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-30 | forms.md: 2. Accessible Labeling and State | New session project filter | src/launch-session.ts:341 | partial | No visible label once text is typed | Visible label, or icon plus persistent label | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-31 | forms.md: 2. Accessible Labeling and State | Conversation list search | src/conversation-shell.ts:89 | partial | No visible label once text is typed (icon only) | Visible label, or keep as a recorded exception | 2. One shared field helper (visible label, hint slot, required marker) | card |
| FORM-32 | forms.md: 2. Accessible Labeling and State | Command palette filter | src/main.ts:4799 | partial | Accessible name and visible placeholder say different things; no visible label | Visible label matching the name | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-33 | forms.md: 2. Accessible Labeling and State | Fleet picker search | src/fleet-ops-view.ts:226 | partial | No visible label | Visible label | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-35 | forms.md: 2. Accessible Labeling and State | Secret value field and "after saving" select | src/attention-objects.ts:219 | partial | Neither control has a visible label; the select shows only its current option | Visible labels | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-36 | forms.md: 2. Accessible Labeling and State | Write-grant Folder field | src/write-grant-view.ts:102 | partial | Format rule vanishes when typing starts | Put the rule in persistent hint text linked by aria-describedby | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| FORM-41 | forms.md: 2. Accessible Labeling and State | Every custom-validated field (pair browser name, composer, Workers, write-grant, secret) | src/main.ts:1652 | fail | A failed field is never exposed as invalid to assistive tech | Set and clear aria-invalid in one shared path | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| FORM-44 | forms.md: 3. Autofill and Input Hints | Pair hub address, machine name, browser name | src/pair-dialog-markup.ts:179 | partial | Phone may autocorrect or capitalize a hostname or label; Enter key shows a generic label | Add identifier hints and enterkeyhint | 2. One shared field helper (input hints) | visible |
| FORM-45 | forms.md: 3. Autofill and Input Hints | Accounts typed confirmation | src/accounts-panel.ts:118 | fail | On a phone the keyboard capitalizes or autocorrects the typed key ("Clean up"); it never matches, Confirm stays disabled and nothing says why | Add autocapitalize="none" autocorrect="off" | 2. One shared field helper (input hints) | visible |
| FORM-47 | forms.md: 3. Autofill and Input Hints | New session project filter | src/launch-session.ts:341 | partial | Phone autocorrects project names while filtering | Add identifier hints | 2. One shared field helper (input hints) | visible |
| FORM-48 | forms.md: 3. Autofill and Input Hints | Conversation list search | src/conversation-shell.ts:89 | partial | iOS may autocorrect or capitalize a project name | Add autocapitalize="none" autocorrect="off" | 2. One shared field helper (input hints) | card |
| FORM-49 | forms.md: 3. Autofill and Input Hints | Command palette filter | src/main.ts:4799 | partial | Autocorrect on command words; Enter key unlabeled though it runs a command | Add identifier hints and enterkeyhint="go" | 2. One shared field helper (input hints) | visible |
| FORM-50 | forms.md: 3. Autofill and Input Hints | Fleet picker search | src/fleet-ops-view.ts:225 | partial | Autocorrect on task ids and worker names | Add identifier hints | 2. One shared field helper (input hints) | visible |
| FORM-51 | forms.md: 3. Autofill and Input Hints | Emoji picker search | src/emoji-picker.ts:28 | partial | Autocorrect may rewrite a search word | Add autocorrect and spellcheck off | 2. One shared field helper (input hints) | visible |
| FORM-52 | forms.md: 3. Autofill and Input Hints | Write-grant Folder | src/write-grant-view.ts:103 | partial | iOS autocorrect can rewrite a path segment | Add autocorrect="off" | 2. One shared field helper (input hints) | visible |
| FORM-55 | forms.md: 3. Autofill and Input Hints | Secret value autofill | src/attention-objects.ts:216 | partial | A key kept in a password manager cannot be filled, only pasted (deliberate, comment at :210) | Decide once whether fill should be allowed; keep paste | 2. One shared field helper (input hints) | visible |
| FORM-57 | forms.md: 3. Autofill and Input Hints | Message composer Enter key | src/composer-markup.ts:11 | fail | Phone keyboard shows a "return" key that actually sends the message | Add enterkeyhint="send" | 2. One shared field helper (input hints) | visible |
| FORM-59 | forms.md: 3. Autofill and Input Hints | Inbox "Name this browser" | src/inbox/inbox-view.ts:227 | partial | none visible (theoretical): no autocomplete or enterkeyhint | Add autocomplete="off" enterkeyhint="go" | 2. One shared field helper (input hints) | no visible effect |
| FORM-61 | forms.md: 4. Constraints and Validation | Accounts Confirm button | src/accounts-panel.ts:170 | fail | Confirm is dead until the text matches exactly; Enter does nothing; no message explains the mismatch | Keep Confirm enabled; on submit show the mismatch beside the field | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| FORM-67 | forms.md: 5. Responsive Design and Typography | Message composer font size | src/styles.css:2505 | fail | Under the guide's 16px floor; iOS Safari is expected to zoom the page on focus | Controls at max(1rem, 1em) | 2. One shared field helper (16px control type and 48px targets) | visible |
| FORM-68 | forms.md: 5. Responsive Design and Typography | Dialog inputs (pair, accounts, new session) | src/styles.css:1330 | fail | Inputs render at 13 to 14px; iOS Safari is expected to zoom on focus | Controls at max(1rem, 1em) | 2. One shared field helper (16px control type and 48px targets) | visible |
| FORM-69 | forms.md: 5. Responsive Design and Typography | Conversation list search font size | src/styles.css:1800 | partial | 1px short of the 16px floor | Controls at max(1rem, 1em) | 2. One shared field helper (16px control type and 48px targets) | card |
| FORM-71 | forms.md: 5. Responsive Design and Typography | Input heights | src/styles.css:1223 | partial | Targets are 40 to 44px, under the guide's 48px | Raise control height token on coarse pointers | 2. One shared field helper (16px control type and 48px targets) | visible |
| FORM-72 | forms.md: 6. Styling Form Controls | New session radios focus ring | src/styles.css:2845 | fail | Firefox 115 to 120 (no :has) shows no focus indicator on project, account and CLI radios | Use :focus-within or keep the input outline as fallback | 7. Browser floor decision (focus ring without `:has()`) | duplicate of A11Y-25 |
| FORM-79 | forms.md: 7. JavaScript and AJAX | Command palette Enter | src/main.ts:6323 | fail | Typing Japanese or Pinyin in the palette: the Enter that commits the candidate runs the first command | Check isComposing first | 1. One shared form submit and validation path (Enter-key guard during IME composition) | visible |
| FORM-80 | forms.md: 7. JavaScript and AJAX | Fleet picker search Enter / ArrowDown | src/fleet-ops-view.ts:242 | partial | Committing an IME candidate throws focus out of the field | Check isComposing first | 1. One shared form submit and validation path (Enter-key guard during IME composition) | visible |
| FORM-81 | forms.md: 7. JavaScript and AJAX | Secret value Enter | src/attention-objects.ts:259 | partial | none visible (theoretical): password fields rarely use an IME | Check isComposing first | 1. One shared form submit and validation path (Enter-key guard during IME composition) | no visible effect |
| FORM-85 | forms.md: 7. JavaScript and AJAX | Inbox action status | src/inbox/inbox-view.ts:194 | partial | The region is created already filled, inside a full dialog rebuild; announcement is unreliable | Keep one persistent status node and change its text | 5. One announcer that works inside modal dialogs (persistent status region) | visible |
| FORM-86 | forms.md: 7. JavaScript and AJAX | Composer attachment status and errors | src/composer-uploads.ts:125 | partial | Upload error region is created already filled; may not be announced | Persistent status node | 5. One announcer that works inside modal dialogs (persistent status region) | visible |
| FORM-87 | forms.md: 8. Identity, Payments, and Advanced Security | Secret value field | src/attention-objects.ts:215 | fail | No way to reveal and check the pasted secret before it is saved on the machine | Add a show/hide button with aria-pressed | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| VAL-02 | validate-input-after-interaction.md: Implementation Strategy (5. Error Text) | Pair form native errors | src/pair-dialog-markup.ts:188 | partial | The only feedback is the browser bubble, which vanishes; no persistent text, no field styling | Inline error text per field | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| VAL-03 | validate-input-after-interaction.md: Implementation Strategy (1. HTML Constraint) | Pair email | src/main.ts:6473 | fail | A mistyped address ("me@") gets no client-side feedback | Put the field in a form or call reportValidity before creating the code | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| VAL-06 | validate-input-after-interaction.md: Implementation Strategy (6. Error Link) | New session Workers error link | src/launch-session.ts:963 | fail | Returning to the field, a screen reader does not read the error with it | Add the error id to aria-describedby while invalid | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| VAL-09 | validate-input-after-interaction.md: Implementation Strategy (4. Graceful Recovery) | Write-grant error line | src/main.ts:5710 | partial | The error line stays on screen after the field is fixed, until Review grant is pressed again | Clear the result on input | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| VAL-10 | validate-input-after-interaction.md: Implementation Strategy (6. Error Link) | Write-grant fields | src/write-grant-view.ts:148 | fail | The error is not read with the field that caused it | Link the message to the offending field | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| VAL-11 | validate-input-after-interaction.md: Implementation Strategy (5. Error Text) | Accounts typed confirmation | src/accounts-panel.ts:140 | fail | A wrong or mis-cased entry gets no message at all | Show "Type X exactly" on submit | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| REQ-02 | required-field-feedback.md: Other Considerations (1. Asterisks) | Pair form required marker | src/pair-dialog-markup.ts:188 | partial | Sighted users cannot tell which fields are required before submitting | Mark required, or state "all fields are required" | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| REQ-03 | required-field-feedback.md: Implementation Strategy (4. Error Text) | Pair form empty required field | src/pair-dialog-markup.ts:179 | partial | Only the browser's transient bubble; no persistent "required" text or styling | Inline required message | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| REQ-05 | required-field-feedback.md: Implementation Strategy (4. Error Text) | Composer: empty message | src/main.ts:4516 | partial | Clear text under the field and focus returns, but the message stays after the user starts typing (`composer.oninput` at :3560 never clears it) and the field has no required state | Clear on input; aria-required | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| REQ-06 | required-field-feedback.md: Other Considerations (2. Submit Buttons) | Accounts Confirm | src/accounts-panel.ts:170 | fail | Empty or wrong confirmation: button dead, no message, no focus guidance | Keep enabled; validate on submit | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| REQ-07 | required-field-feedback.md: Implementation Strategy (4. Error Text) | New session: project required | src/launch-session.ts:956 | partial | Message appears above the buttons but focus stays on Start; the project group is not marked required | Move focus to the project list; aria-required on the radiogroup | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| REQ-10 | required-field-feedback.md: Implementation Strategy (1. HTML Constraint) | Write-grant Task, Folder, Reason, Allow | src/write-grant-view.ts:99 | fail | Nothing says the four inputs are required until Review grant refuses, one at a time | required + visible marker | 2. One shared field helper (visible label, hint slot, required marker) | visible |
| REQ-12 | required-field-feedback.md: Implementation Strategy (4. Error Text) | Secret value empty | src/attention-objects.ts:254 | partial | Message and focus are right, but the field is not marked required and the message is never cleared while typing (no input handler) | required state; clear on input | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| REQ-13 | required-field-feedback.md: Implementation Strategy (4. Error Text) | Inbox reply empty | src/inbox/inbox-view.ts:516 | fail | Pressing "Queue reply" on an empty box does nothing at all: no message, no focus move | Add required, or show "Write a reply first" | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-01 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | Pair form required fields | src/pair-dialog-markup.ts:188 | fail | Per the guide: Firefox and Safari announce the empty required field as invalid on first focus; Chromium never exposes it as invalid after a failed submit | aria-invalid="false" at render, synced on blur/invalid | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-04 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | Composer refused send | src/main.ts:3636 | partial | Announced and read with the field; the textarea is not marked invalid | Set aria-invalid while the refusal is about the text | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-06 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | New session Workers | src/launch-session.ts:355 | fail | Focus lands on a field that reads as valid with only its hint; the error depends on a one-off alert | id + describedby + aria-invalid while invalid | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-07 | accessible-error-announcement.md: Implementation Strategy (4. Focus on Submit) | New session: no project chosen | src/launch-session.ts:954 | partial | Alert text appears; focus stays on Start, not on the project list | Focus the filter or first project | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-09 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | Write-grant fields | src/write-grant-view.ts:152 | fail | The focused field does not carry its error; re-reading the field gives no error | aria-invalid + describedby on the offending control | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-11 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | Accounts confirmation mismatch | src/accounts-panel.ts:345 | fail | Nothing is shown or announced for a mismatch; a screen reader user hears only a dimmed Confirm | Error text + announce on submit | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-12 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | Secret value empty | src/attention-objects.ts:231 | partial | Announced from a pre-existing region and focus returns, but no aria-invalid and no describedby link to the field | Link status to the field while invalid | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-13 | accessible-error-announcement.md: Implementation Guide (3. JavaScript) | Inbox action failure | src/inbox/inbox-view.ts:194 | partial | Not one persistent live region; announcement depends on the browser reading an inserted alert | Persistent region, change its text | 5. One announcer that works inside modal dialogs (persistent status region) | visible |
| ERR-14 | accessible-error-announcement.md: Implementation Strategy (4. Focus on Submit) | Inbox reply empty | src/inbox/inbox-view.ts:516 | fail | No error exists to announce and focus is not moved | Announce and focus the textarea | 1. One shared form submit and validation path (error text, `aria-invalid`, `aria-describedby`, announce, focus the first invalid field, clear on input) | visible |
| ERR-15 | accessible-error-announcement.md: Implementation Guide (3. JavaScript) | Composer attachment error | src/composer-uploads.ts:127 | partial | Region is shown already filled rather than changed | Persistent region | 5. One announcer that works inside modal dialogs (persistent status region) | visible |
| A11Y-25 | accessibility.md: Focus indicators | Launch session: project radios | src/styles.css:2845 | fail | On Firefox 115-120 a keyboard user arrowing through projects sees no focus ring | Keep the input's own outline unless `@supports selector(:has(*))`, or use `:focus-within` on the label | 7. Browser floor decision | visible |
| A11Y-26 | accessibility.md: Focus indicators | Launch session: model-traffic radios | src/styles.css:2878 | fail | Same as A11Y-25 for the "Workers' model traffic" options | Same as A11Y-25 | 7. Browser floor decision | visible |
| A11Y-27 | accessibility.md: Managing announcements | Pairing dialog: Copy command | src/main.ts:6434 | fail | Copy gives no spoken and no clearly visible confirmation, or failure (`toast("Copy failed — type the command shown above")` at 6435), while the dialog is open | Announce inside the dialog (it already has `.pair-command-status` for the other copy button) | 5. One announcer that works inside modal dialogs | visible |
| A11Y-28 | accessibility.md: Choosing the name | Image viewer | src/image-viewer.ts:26 | fail | Visible text "Try again" is not contained in the name; voice control "click Try again" misses (2.5.3) | `aria-label="Try again: image"` or drop the label | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-29 | accessibility.md: Choosing the name | Thread: unconfirmed message | src/conversation-view.ts:1769 | fail | Same label-in-name break as A11Y-28 | `"Send again: this message"` | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-30 | accessibility.md: Choosing the name | Thread: unconfirmed review | src/conversation-view.ts:1804 | fail | Visible "Show less" absent from the name; the button already has `aria-expanded` | Remove the aria-label; keep "Show less" + aria-expanded | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-31 | accessibility.md: Tab order and focusability | Raw output transcript | src/transcript-view.ts:79 | fail | A 20-row terminal box adds 20 consecutive Tab stops, each with the same sentence, before the next control | Wrap consecutive diagram lines in one scroll container with one tab stop | 9. One shared scroll-region helper | visible |
| A11Y-32 | accessibility.md: Naming mechanisms | Raw output transcript | src/transcript-view.ts:80 | partial | aria-label on a paragraph is unsupported naming: some screen readers ignore it, others read it instead of the line's text | Give the wrapper `role="group"` plus the label, leave the text readable | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-33 | accessibility.md: Naming mechanisms | Conversation thread scroller | src/conversation-view.ts:567 | partial | Tab stop is announced inconsistently (name on a generic) | Add `role="region"` or `group` to the focusable scroller | 9. One shared scroll-region helper | visible |
| A11Y-34 | accessibility.md: Tab order and focusability | Code frames | src/code-frame.ts:96 | partial | Every code block is an extra unnamed Tab stop | Make it focusable only while it overflows, and name it (`role="region"`, label = filename) | 9. One shared scroll-region helper | visible |
| A11Y-35 | accessibility.md: Tab order and focusability | Work rows: changed-file detail | src/work-rows-view.ts:126 | partial | Opened detail is an unnamed static Tab stop | Same as A11Y-34 | 9. One shared scroll-region helper | visible |
| A11Y-36 | accessibility.md: Tab order and focusability | Work rows: tool detail | src/work-rows-view.ts:284 | partial | Same as A11Y-35 | Same as A11Y-34 | 9. One shared scroll-region helper | visible |
| A11Y-37 | accessibility.md: Tab order and focusability | Conversation list: Reload Cassy | src/conversation-list.ts:507 | partial | Two visible buttons cannot be reached with Tab; a keyboard user must know the `/reload-cassy` command instead (src/supervisor-commands.ts:16) | Leave them in the tab order, or move them into a named menu | 4. Names and structure sweep, held by a markup lint | card |
| A11Y-38 | accessibility.md: Naming mechanisms | Attention cards: severity dot | src/attention-view.ts:70 | partial | The dot's meaning rests on colour; the label on a generic span is not reliably read | `role="img"` on the dot, or visible/sr-only severity text | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-39 | accessibility.md: Naming mechanisms | Sidebar footer badges | src/conversation-shell.ts:377 | partial | none visible (theoretical): label ignored | `role="group"` or drop the label | 4. Names and structure sweep, held by a markup lint | no visible effect |
| A11Y-40 | accessibility.md: Naming mechanisms | Conversation row unread count | src/conversation-list.ts:315 | partial | none visible (theoretical): the row button has its own aria-label | Drop the label or use sr-only text | 4. Names and structure sweep, held by a markup lint | card |
| A11Y-41 | accessibility.md: Naming mechanisms | Needs-you shortcut badge | src/project-navigation.ts:157 | partial | Screen reader may hear a bare number without "waiting" | sr-only " waiting" text instead of aria-label | 4. Names and structure sweep, held by a markup lint | card |
| A11Y-42 | accessibility.md: Naming mechanisms | Pairing dialog code | src/pair-dialog-markup.ts:164 | partial | none visible (theoretical) | `role="group"` or a visible/sr-only label | 4. Names and structure sweep, held by a markup lint | no visible effect |
| A11Y-43 | accessibility.md: Headings | App shell with a thread open | src/conversation-shell.ts:160 | partial | Two h1s on one page on desktop; the main heading is ambiguous | Make the sidebar heading h2 when a thread is open | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-44 | accessibility.md: Headings | Command palette | src/main.ts:4798 | partial | Fake heading and a skipped level inside the dialog | `<h2>Commands</h2>` | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-45 | accessibility.md: Headings | Quality panel | src/quality-panel.ts:118 | partial | Dialog title is not a heading; outline starts at h3 | Make the title an `<h2>` | 4. Names and structure sweep, held by a markup lint | duplicate of DLG-20 |
| A11Y-46 | accessibility.md: Headings | Emoji picker | src/emoji-picker.ts:28 | partial | Fake heading | `<h2>Emoji</h2>` | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-47 | accessibility.md: Landmarks | Accounts panel | src/accounts-panel.ts:108 | partial | Landmark list fills with regions | Use the headings already present and drop the labels | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-48 | accessibility.md: Landmarks | Quality panel | src/quality-panel.ts:79 | partial | Same as A11Y-47 | Same as A11Y-47 | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-49 | accessibility.md: Landmarks | Launch session | src/launch-session.ts:333 | partial | Region landmark that is also a live region | A plain div with the polite region inside | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-50 | accessibility.md: Landmarks | Command palette groups | src/main.ts:4801 | partial | Three region landmarks inside one dialog | `role="group"` or plain div under the h3 | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-51 | accessibility.md: When to announce | Launch session | src/launch-session.ts:890 | partial | Interstitial "Loading" spoken on every folder step | Drop the role on interstitial text; announce the result only | 5. One announcer that works inside modal dialogs | visible |
| A11Y-52 | accessibility.md: When to announce | Installation inventory | src/installation-inventory.ts:55 | partial | Same as A11Y-51 | Same as A11Y-51 | 5. One announcer that works inside modal dialogs | visible |
| A11Y-53 | accessibility.md: When to announce | Quality panel | src/quality-panel.ts:100 | partial | Same as A11Y-51 | Same as A11Y-51 | 5. One announcer that works inside modal dialogs | visible |
| A11Y-54 | accessibility.md: When to announce | Operator inbox | src/inbox/inbox-view.ts:276 | partial | Same as A11Y-51 | Same as A11Y-51 | 5. One announcer that works inside modal dialogs | visible |
| A11Y-55 | accessibility.md: When to announce | Conversation list skeleton | src/conversation-shell.ts:328 | partial | Same as A11Y-51 | Same as A11Y-51 | 5. One announcer that works inside modal dialogs | visible |
| A11Y-56 | accessibility.md: Managing announcements | All surfaces | src/launch-session.ts:907 | partial | A status node inserted with its text in place is not reliably announced; behaviour differs per site | One announcer (the `announceTo` helper in src/live-region.ts already exists) fed by every surface | 5. One announcer that works inside modal dialogs | visible |
| A11Y-57 | accessibility.md: Live Region Urgency Table | Toasts | src/main.ts:3121 | partial | Error text disappears after 3.2 s with no way to re-read it | Keep failures until dismissed and send them through the assertive region | 5. One announcer that works inside modal dialogs | visible |
| A11Y-58 | accessibility.md: Choosing the name | Composer mic | src/composer-markup.ts:101 | partial | Heard as "Stop listening, pressed": state is encoded twice and reads inverted | One stable name ("Voice input") with aria-pressed, or a changing name without aria-pressed | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-59 | accessibility.md: Choosing the name | Thread header back button | src/conversation-shell.ts:160 | partial | The decorative glyph is part of the spoken name | Mark the glyph span aria-hidden and remove the aria-label | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-60 | accessibility.md: Choosing the name | Accounts panel: per-machine retry | src/accounts-panel.ts:225 | partial | Several buttons all named "Try again" in one dialog | Add the machine to the name (sr-only text) | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-61 | accessibility.md: Choosing the name | Tasks & progress: preview links | src/main.ts:6092 | partial | Link list reads "Preview this delivery" repeatedly for different targets | Append the task title as sr-only text | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-62 | accessibility.md: Naming mechanisms | Conversation row: Standby pill | src/conversation-list.ts:319 | partial | The explanation exists only as a mouse tooltip; keyboard and touch users never get it | Put the sentence in visible or sr-only text | 4. Names and structure sweep, held by a markup lint | card |
| A11Y-63 | accessibility.md: Naming mechanisms | Conversation row: loaded-build pill | src/conversation-list.ts:328 | partial | Load time reachable by mouse hover only | Same as A11Y-62 | 4. Names and structure sweep, held by a markup lint | card |
| A11Y-64 | accessibility.md: Naming mechanisms | Context rail resize grip | src/context-resize.ts:24 | partial | Keyboard instructions are shown only to a mouse user | `aria-description` or a visible hint on focus | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-65 | accessibility.md: Lists | Conversation list | src/conversation-shell.ts:373 | partial | No "list, N items" for a long repeated list | Render rows as `ul > li > button` | Project card rebuild | card |
| A11Y-66 | accessibility.md: Content Visibility Decision Matrix | Project card group heading | src/project-navigation.ts:176 | partial | none visible (theoretical): hidden from sight and from assistive tech at once, so it does nothing | Pick one intent, or delete the node | Project card rebuild | card |
| A11Y-68 | accessibility.md: Tables | Quality panel: serious friction | src/quality-panel.ts:83 | partial | Columns (severity, title, state) have no headers | Add a visually hidden `thead` with `th scope="col"` | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-69 | accessibility.md: Naming mechanisms | Thread evidence table | src/conversation-view.ts:2084 | partial | Several tables in one reply are indistinguishable by name | Use a caption, or no name | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-70 | accessibility.md: Images | Rich media preview and image viewer | src/rich-media.ts:108 | partial | Alt text is a file name such as `screen_shot_3.png` | Prefer the supervisor's caption when one exists; keep the name as fallback | 4. Names and structure sweep, held by a markup lint | visible |
| A11Y-71 | accessibility.md: Focus indicators | Thread: Load earlier | src/styles.css:2058 | partial | none visible (theoretical): ring also shows after a mouse click | Keep, or move to `:focus-visible` once contrast on the aurora is solved | One focus-ring rule | no visible effect |
| DARK-01 | dark-mode.md: 1. Declare supported schemes in HTML | Document head, before any CSS | index.html:6 | fail | On a dark-OS device the canvas is the browser's light default until `app.css` arrives: white flash on a cold or slow load | Add `<meta name="color-scheme" content="light dark">` to the head | 8. Pre-paint scheme bootstrap in index.html | visible |
| DARK-05 | dark-mode.md: OPTIONAL: Implementing a color-scheme toggle | Appearance override at boot | src/main.ts:107, src/scheme.ts:37 | partial | With Appearance set to Light on a dark-OS device (or the reverse) the first paint can use the OS scheme and then flip (timing not measured) | Set `data-scheme` from storage in a tiny same-origin render-blocking script before the stylesheet (CSP forbids inline) | 8. Pre-paint scheme bootstrap in index.html | visible |
| DARK-08 | dark-mode.md: 1. Declare supported schemes in HTML (nearest; theme-color is not covered by the guide) | Browser / OS chrome colour | index.html:6, src/scheme.ts:28-30 | partial | Address bar / title bar keeps the default colour until the module runs; no `media` variants | Ship two static metas with `media="(prefers-color-scheme: …)"`, keep the JS write for the override | 8. Pre-paint scheme bootstrap in index.html | visible |
| DARK-09 | dark-mode.md: 1. Declare supported schemes in HTML (nearest; manifest not covered) | Installed-app splash | public/manifest.webmanifest:8-9 | partial | Light-scheme users get a dark launch splash, then the light app | Pick one splash colour that suits both schemes and align `theme_color` with the runtime meta | 8. Pre-paint scheme bootstrap in index.html | visible |
| DARK-10 | dark-mode.md: 1. Declare supported schemes in HTML (nearest; not covered) | iOS home-screen status bar | index.html:16 | partial | Likely white status-bar text over the pale light canvas (`--bg-root: #EFECFB`) in iOS standalone mode; not verified on a device | Use `default`, or confirm on a device and document | 8. Pre-paint scheme bootstrap in index.html | visible |
| DARK-14 | dark-mode.md: Fallbacks & browser support for scrollbar-color | Thread and context-rail scrollbars | src/styles.css:3455-3457 | partial | Safari 18.2 to 26.1 (has `scrollbar-width`, lacks `scrollbar-color`): `thin` disables the legacy pseudo-elements, so the designed thumb never shows (default scrollbar, still scheme-correct). None elsewhere | Move the `::-webkit-scrollbar` rules into `@supports not (scrollbar-color: auto)` and reset `scrollbar-width: auto` there | 11. Safari-only scheme gaps | visible |
| DARK-17 | dark-mode.md: Fallback strategies (nearest; ::backdrop not covered) | Scrim behind every modal dialog | src/styles.css:1204, src/styles.css:3138, src/styles.css:3180, src/glass.css:451 | partial | On the floor engines (Chrome 110-121, Firefox 115-119, Safari 16.4-17.3) `::backdrop` does not inherit custom properties, so the scrim resolves to nothing: no dim behind dialogs. Current engines are correct in both schemes. Not run on old engines | Give each `var()` a literal fallback, or declare the scrim roles on `::backdrop` too | 7. Browser floor decision | visible |
| DARK-22 | dark-mode.md: Fallbacks & browser support for color-scheme | Code frame syntax colours (9 literals) | src/code-frame.css:86-101 | partial | none visible (theoretical) | Move the four syntax roles into the generated token source | Tokenize stray colour literals | no visible effect |
| DARK-32 | dark-mode.md: Issues to be aware of when using color-scheme | Visual reply page (sandboxed iframe) | src/attachment-sheet.ts:229-234, src/styles.css:2445-2447 | partial | Safari does not pass the embedder's scheme: with an Appearance override that differs from the OS, the framed page renders in the OS scheme inside an opposite-scheme sheet | Carry the scheme on the page URL the machine mints (`?theme=`) and have the served wrapper set `color-scheme`; a script-less page cannot use postMessage | 11. Safari-only scheme gaps | visible |
| DARK-33 | dark-mode.md: n/a (print is not covered by the guide; task-requested check) | Printing a conversation | src/styles.css:1714-1724, src/scheme.ts:27 | partial | Printing from the dark scheme likely gives pale ink (`--ink: #EEEBFF`) on white paper, since backgrounds are not printed by default; not checked in print preview | In `@media print`, reset to the light roles and `color-scheme: light` | 13. Print stylesheet forces the light roles | visible |
| IMG-04 | optimize-image-priority.md: Example code | Inline image in a supervisor reply | src/reply-images.ts:37-38, src/styles.css:3824-3825 | partial | The thread below a reply jumps when a screenshot arrives (64x48 placeholder grows to as much as 24rem) | Reserve the box: fixed placeholder height or `aspect-ratio` from artifact metadata | 14. Shared img helper reserves the box | visible |
| SAN-11 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Accounts sheet: Home gateway block | src/accounts-panel.ts:193 | partial | Reproduced: markup sent in `team_accounts` renders in the Home gateway block (a broken image and bold text). The hub's served policy blocks the inline handler; with no policy the handler ran. Needs a hostile or buggy paired hub | Coerce with `Number()` or escape every interpolation by default | 12. One safe-HTML helper | visible |
| SAN-15 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Quality sheet: main view | src/quality-panel.ts:107 | partial | none visible (theoretical), as SAN-11 | Coerce numbers or escape by default | 12. One safe-HTML helper | no visible effect |
| SAN-16 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Quality sheet: records behind a release | src/quality-panel.ts:128 | partial | none visible (theoretical), as SAN-11 | Coerce numbers or escape by default | 12. One safe-HTML helper | no visible effect |
| SAN-19 | sanitize-untrusted-html.md: 3. Parsing User Input with `Document.parseHTML()` | Footer badge button refresh | src/main.ts:6710 | partial | none visible (theoretical) | `button.replaceChildren(...nextButton.childNodes)` | 12. One safe-HTML helper | no visible effect |
| SAN-20 | sanitize-untrusted-html.md: 3. Parsing User Input with `Document.parseHTML()` | Footer badge meta refresh | src/main.ts:6713 | partial | none visible (theoretical) | `meta.replaceChildren(...nextMeta.childNodes)` | 12. One safe-HTML helper | no visible effect |
| SAN-21 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Escape helpers (whole app) | src/main.ts:6522-6523 | partial | none visible (theoretical): the main.ts helper is unsafe in any attribute, and its `escapeAttr` in a single-quoted one | Delete the local copies and import the cloud-brand helper | 12. One safe-HTML helper | no visible effect |
| SAN-26 | sanitize-untrusted-html.md: Sanitizing Untrusted HTML | Opening an attachment in a new tab | src/artifact-open.ts:179 | partial | none visible (theoretical): a hub answering with another scheme or host steers the new tab; `javascript:` is refused by the inherited CSP | Parse with `new URL` and allow https (and loopback http) only, as rich-media does | Shared URL allow-list helper | no visible effect |

## Listed, not filed

42 rows have no user-visible effect on any supported browser. They are in the table above and get no fix task.

- **Covered by fix 3 (One shared menu primitive):** MENU-22, MENU-28
- **Covered by fix 10 (One shared tabs primitive):** TAB-01, TAB-05, TAB-08, TAB-11
- **Covered by fix 6 (One shared dialog primitive with shared top-layer CSS):** DLG-11, DLG-18, DLG-25
- **Shared scroll-lock rule (`overscroll-behavior` and `scrollbar-gutter` on every modal):** DLG-68, DLG-69, DLG-72, DLG-74, DLG-75, DLG-76, DLG-77, DLG-78, DLG-79, DLG-80, DLG-81, DLG-82
- **Covered by fix 1 (One shared form submit and validation path):** FORM-03, FORM-06, FORM-08, FORM-81
- **Covered by fix 2 (One shared field helper):** FORM-13, FORM-14, FORM-15, FORM-16, FORM-18, FORM-25, FORM-59
- **Covered by fix 4 (Names and structure sweep, held by a markup lint):** A11Y-39, A11Y-42
- **One focus-ring rule:** A11Y-71
- **Tokenize stray colour literals:** DARK-22
- **Covered by fix 12 (One safe-HTML helper):** SAN-15, SAN-16, SAN-19, SAN-20, SAN-21
- **Shared URL allow-list helper:** SAN-26

## Project card rows

10 partial rows sit on the project card, which is being rebuilt. They were added to that work as notes (cas-b01a) and have no separate fix task: FORM-31, FORM-48, FORM-69, A11Y-37, A11Y-40, A11Y-41, A11Y-62, A11Y-63, A11Y-65, A11Y-66. One more observation went with them: list rows are compared as `node.innerHTML !== markup`, so a row whose text holds an apostrophe is probably rewritten on every render (`src/conversation-list.ts:482`; `src/project-navigation.ts:118`, `161`, `196`, `256`). Not measured.

## Passing rows

The 248 occurrences that meet their guide section.

| ID | Guide: section | Surface | file:line |
| --- | --- | --- | --- |
| MENU-04 | menu.md: Open and position the menu | Phone header "More conversation actions" (⋯) overflow | src/conversation-shell.ts:151 |
| MENU-05 | menu.md: Fallbacks & browser support for Anchor positioning | Phone header "More conversation actions" (⋯) overflow | src/styles.css:2658 |
| MENU-06 | menu.md: Implementing the interaction | Phone header "More conversation actions" (⋯) overflow | src/conversation-shell.ts:625 |
| MENU-07 | menu.md: Commands, links, and what makes a menu | App switcher (Commander / Explorer) | src/app-switcher.ts:50 |
| MENU-10 | menu.md: Fallbacks & browser support for Anchor positioning | App switcher (Commander / Explorer) | src/styles.css:1766 |
| MENU-11 | menu.md: Keyboard and focus | App switcher (Commander / Explorer) | src/app-switcher.ts:70 |
| MENU-17 | menu.md: Pointer handling | Header "Commands" dropdown (supervisor commands) | src/supervisor-commands.ts:120 |
| MENU-18 | menu.md: Fallbacks & browser support for Anchor positioning | Header "Commands" dropdown (supervisor commands) | src/supervisor-commands.ts:166 |
| MENU-23 | menu.md: Open and position the menu | Fleet agent row "⋯ Actions for <worker>" menu (desktop rail) | src/fleet-ops-view.ts:258 |
| MENU-35 | menu.md: Commands, links, and what makes a menu | Conversation list search (filter + Enter target) | src/conversation-shell.ts:89 |
| MENU-39 | menu.md: Commands, links, and what makes a menu | Emoji picker (composer "Insert emoji") | src/emoji-picker.ts:27 |
| MENU-40 | menu.md: Keyboard and focus | Emoji picker (composer "Insert emoji") | src/emoji-picker.ts:110 |
| MENU-41 | menu.md: Fallbacks & browser support for Anchor positioning | Emoji picker (composer "Insert emoji") | src/emoji-picker.ts:117 |
| MENU-42 | menu.md: Commands, links, and what makes a menu | New session: Known projects picker | src/launch-session.ts:342 |
| MENU-43 | menu.md: Commands, links, and what makes a menu | New session: Browse folders picker | src/launch-session.ts:346 |
| MENU-44 | menu.md: Commands, links, and what makes a menu | New session: account/profile picker | src/launch-session.ts:676 |
| MENU-45 | menu.md: Commands, links, and what makes a menu | New session: Machine chooser | src/launch-session.ts:331 |
| MENU-46 | menu.md: Commands, links, and what makes a menu | Fleet "Add workers" count and start-on choosers | src/fleet-ops-view.ts:426 |
| MENU-47 | menu.md: Commands, links, and what makes a menu | Project card expand/collapse toggle | src/project-navigation.ts:184 |
| TAB-02 | tabs.md: Basic markup | Conversation / Team tab panels | src/conversation-shell.ts:380 |
| TAB-03 | tabs.md: Keyboard interaction | Conversation / Team tabs | src/main.ts:5799 |
| TAB-04 | tabs.md: Indicating the selected tab | Conversation / Team tabs | src/styles.css:1882 |
| TAB-06 | tabs.md: Handling tabs that don’t fit | Conversation / Team tabs | src/styles.css:1880 |
| TAB-07 | tabs.md: Fallbacks & browser support for focusgroup | Conversation / Team tabs | src/main.ts:5796 |
| TAB-09 | tabs.md: Basic markup | New session "Known projects / Browse" tab panels | src/launch-session.ts:799 |
| TAB-13 | tabs.md: Handling tabs that don’t fit | New session "Known projects / Browse" tabs | src/styles.css:2826 |
| TAB-14 | tabs.md: Basic markup | Paired machines dialog: "All / <machine>" filter strip | src/project-navigation.ts:85 |
| TAB-15 | tabs.md: Basic markup | Conversation list quick filters ("Needs you", machine chip with ×) | src/project-navigation.ts:120 |
| TAB-16 | tabs.md: Basic markup | Project card machine chips | src/project-navigation.ts:220 |
| TAB-17 | tabs.md: Basic markup | Conversation list rows (switch the open conversation) | src/conversation-list.ts:479 |
| TAB-18 | tabs.md: Basic markup | Context rail sections and their phone sheets (Tasks & progress / Attention / Attachments) | src/context-rail.ts:199 |
| TAB-19 | tabs.md: Basic markup | Rail task list "All tasks / Supervisor tasks" switch | src/main.ts:6074 |
| TAB-20 | tabs.md: Basic markup | Code frame "Source / Preview" switch | src/code-frame.ts:141 |
| TAB-21 | tabs.md: Basic markup | New session supervisor and traffic-route choosers (segmented look) | src/launch-session.ts:327 |
| DLG-01 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Pair machine dialog | src/pair-dialog-markup.ts:164 |
| DLG-03 | dialog.md: Hooking into close | Pair machine dialog | src/pairing-dialog.ts:17 |
| DLG-04 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Paired machines dialog | src/paired-machines.ts:147 |
| DLG-06 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Command palette (Ctrl+K) | src/main.ts:4796 |
| DLG-08 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | New session (launch) sheet | src/launch-session.ts:328 |
| DLG-10 | dialog.md: Closing | Connection log dialog | src/main.ts:2140 |
| DLG-12 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Raw output drawer | src/main.ts:2778 |
| DLG-13 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Worker timeline drawer | src/worker-timeline.ts:34 |
| DLG-14 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Image viewer (lightbox) | src/image-viewer.ts:20 |
| DLG-16 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Browser installations dialog | src/installation-inventory.ts:49 |
| DLG-17 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Accounts panel | src/accounts-panel.ts:116 |
| DLG-19 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Quality panel | src/quality-panel.ts:116 |
| DLG-21 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Fleet action sheet (phone) | src/fleet-sheet.ts:8 |
| DLG-23 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Operator inbox dialog | src/inbox/inbox-view.ts:101 |
| DLG-27 | dialog.md: Rule 2: The user keeps working in the page while the panel is open | Emoji picker tray | src/emoji-picker.ts:27 |
| DLG-28 | dialog.md: Rule 3: The overlay is not a dialog | Supervisor commands panel (slash palette and header dropdown) | src/supervisor-commands.ts:61 |
| DLG-31 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Fleet action inline confirmation | src/fleet-ops-view.ts:154 |
| DLG-32 | dialog.md: Rule 3: The overlay is not a dialog | Fleet actions menu (agent row, task row) | src/fleet-ops-view.ts:172 |
| DLG-33 | dialog.md: Rule 3: The overlay is not a dialog | App switcher (Commander / Explorer) | src/app-switcher.ts:50 |
| DLG-34 | dialog.md: Rule 3: The overlay is not a dialog | Conversation "More" menu (phone header) | src/conversation-shell.ts:151 |
| DLG-36 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | End session inline confirmation (conversation row) | src/conversation-list.ts:782 |
| DLG-37 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Bestow crown inline confirmation (conversation row) | src/conversation-list.ts:910 |
| DLG-38 | dialog.md: Rule 1: The overlay interrupts the user and blocks the page (default) | Reload Cassy inline confirmation (codex row) | src/conversation-list.ts:522 |
| DLG-39 | dialog.md: Backdrop and styling | Base dialog CSS | src/styles.css:1198 |
| DLG-40 | dialog.md: Backdrop and styling | Raw output drawer and worker timeline CSS | src/styles.css:3178 |
| DLG-41 | declarative-dialog-popover-control.md: Implementing Declarative Popovers | App switcher invoker | src/cloud-brand.ts:33 |
| DLG-43 | declarative-dialog-popover-control.md: Implementing Declarative Popovers | Conversation "More" menu invoker | src/conversation-shell.ts:151 |
| DLG-45 | declarative-dialog-popover-control.md: Implementing Declarative Popovers | "More" menu re-open after shell rebuild | src/main.ts:4864 |
| DLG-46 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Pair machine dialog invokers | src/main.ts:6392 |
| DLG-47 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Paired machines invokers | src/main.ts:6761 |
| DLG-48 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Command palette invoker | src/main.ts:6243 |
| DLG-49 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | New session sheet invoker and close | src/launch-session.ts:478 |
| DLG-50 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Connection log invoker | src/main.ts:2177 |
| DLG-51 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Raw output invoker | src/main.ts:2867 |
| DLG-52 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Worker timeline invoker | src/worker-timeline.ts:114 |
| DLG-53 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Image viewer invoker | src/image-viewer.ts:161 |
| DLG-54 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Browser installations invoker | src/installation-inventory.ts:64 |
| DLG-55 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Accounts panel invoker and close | src/accounts-panel.ts:126 |
| DLG-56 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Quality panel invoker and close | src/quality-panel.ts:123 |
| DLG-57 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Fleet action sheet invoker | src/main.ts:6114 |
| DLG-58 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Operator inbox invoker | src/main.ts:6393 |
| DLG-59 | declarative-dialog-popover-control.md: Implementing Declarative Modal Dialogs | Connection log close form | src/main.ts:2140 |
| DLG-60 | declarative-dialog-popover-control.md: Polyfilling Invoker Commands | Whole app | src/main.ts:6392 |
| DLG-61 | light-dismiss-a-dialog.md: Attribute Values | All 13 native modal dialogs | src/styles.css:1204 |
| DLG-62 | light-dismiss-a-dialog.md: Fallback strategies | Emoji picker tray | src/emoji-picker.ts:51 |
| DLG-63 | light-dismiss-a-dialog.md: Fallback strategies | Supervisor commands dropdown (header) | src/supervisor-commands.ts:77 |
| DLG-64 | light-dismiss-a-dialog.md: Implementation | App switcher | src/app-switcher.ts:50 |
| DLG-65 | light-dismiss-a-dialog.md: Implementation | Conversation "More" menu | src/conversation-shell.ts:151 |
| DLG-66 | light-dismiss-a-dialog.md: Constraints & Accessibility | Drawers and bottom sheets with a visible backdrop (raw output, worker timeline, fleet action sheet) | src/styles.css:3180 |
| DLG-67 | light-dismiss-a-dialog.md: Constraints & Accessibility | Whole app (open method) | src/main.ts:908 |
| DLG-70 | prevent-page-scroll-under-modal-dialog.md: Best Practices & Constraints | Whole app (no root lock hack) | src/styles.css:12 |
| DLG-71 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Pair dialog inner scroller | src/styles.css:1303 |
| DLG-73 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | New session sheet scroller | src/styles.css:2813 |
| DLG-83 | prevent-page-scroll-under-modal-dialog.md: 1. Contain scroll chaining on the `<dialog>` | Emoji picker list (non-modal) | src/styles.css:3722 |
| DLG-86 | animate-to-from-top-layer.md: Constraints & Accessibility | The other 11 native dialogs | src/styles.css:1182 |
| DLG-87 | animate-to-from-top-layer.md: 4. Animating the Backdrop | Dialog backdrops | src/glass.css:451 |
| DLG-88 | animate-to-from-top-layer.md: Constraints & Accessibility | Toast | src/styles.css:1664 |
| DLG-89 | animate-to-from-top-layer.md: Constraints & Accessibility | Popovers (app switcher, More menu) | src/styles.css:1769 |
| DLG-90 | animate-to-from-top-layer.md: Constraints & Accessibility | Hand-rolled layers (attention sheet, emoji tray, supervisor commands panel) | src/styles.css:2677 |
| DLG-91 | animate-to-from-top-layer.md: 1. Enable Discrete Transitions | Whole app | src/styles.css:3194 |
| FORM-01 | forms.md: 1. Semantic Structure and Form Element | Pair confirm form | src/pair-dialog-markup.ts:188 |
| FORM-04 | forms.md: 1. Semantic Structure and Form Element | Accounts confirm editor (rename / disable / remove / clean up) | src/accounts-panel.ts:118 |
| FORM-09 | forms.md: 1. Semantic Structure and Form Element | Inbox sign-in | src/inbox/inbox-view.ts:219 |
| FORM-10 | forms.md: 1. Semantic Structure and Form Element | Inbox reply composer | src/inbox/inbox-view.ts:471 |
| FORM-11 | forms.md: 1. Semantic Structure and Form Element | Connection log close | src/main.ts:2140 |
| FORM-12 | forms.md: 1. Semantic Structure and Form Element | Conversation list search | src/conversation-shell.ts:89 |
| FORM-17 | forms.md: 1. Semantic Structure and Form Element | Name attributes: pair form, accounts editor, new session sheet | src/pair-dialog-markup.ts:188 |
| FORM-19 | forms.md: 1. Semantic Structure and Form Element | Pair scope list | src/pair-dialog-markup.ts:182 |
| FORM-20 | forms.md: 1. Semantic Structure and Form Element | Pair hub-administration consent | src/pair-dialog-markup.ts:186 |
| FORM-21 | forms.md: 1. Semantic Structure and Form Element | New session groups (Project :334, Supervisor :350, Account :351, Workers' model traffic :353) | src/launch-session.ts:334 |
| FORM-22 | forms.md: 1. Semantic Structure and Form Element | Write-grant modes | src/write-grant-view.ts:109 |
| FORM-23 | forms.md: 1. Semantic Structure and Form Element | New session: machine select and radios do not auto-submit | src/launch-session.ts:493 |
| FORM-24 | forms.md: 1. Semantic Structure and Form Element | Write-grant task select, mode boxes; secret expiry select; add-workers selects | src/write-grant-view.ts:97 |
| FORM-27 | forms.md: 2. Accessible Labeling and State | Pair form text fields (url, machine name :179; your name, browser name :188; email :196) | src/pair-dialog-markup.ts:188 |
| FORM-28 | forms.md: 2. Accessible Labeling and State | Accounts confirm field | src/accounts-panel.ts:322 |
| FORM-34 | forms.md: 2. Accessible Labeling and State | Emoji picker search | src/emoji-picker.ts:28 |
| FORM-37 | forms.md: 2. Accessible Labeling and State | Checkbox labels: write-grant modes, pair scopes (:206), rotate key (:188) | src/write-grant-view.ts:126 |
| FORM-38 | forms.md: 2. Accessible Labeling and State | New session radios (CLI :327, project :1101 and :1148, account :1133, route :353) | src/launch-session.ts:327 |
| FORM-39 | forms.md: 2. Accessible Labeling and State | Inbox sign-in name and reply | src/inbox/inbox-view.ts:506 |
| FORM-40 | forms.md: 2. Accessible Labeling and State | Document language | index.html:2 |
| FORM-42 | forms.md: 3. Autofill and Input Hints | Pair "Your name" | src/pair-dialog-markup.ts:188 |
| FORM-43 | forms.md: 3. Autofill and Input Hints | Pair email | src/pair-dialog-markup.ts:196 |
| FORM-46 | forms.md: 3. Autofill and Input Hints | New session Workers | src/launch-session.ts:352 |
| FORM-53 | forms.md: 3. Autofill and Input Hints | Write-grant Reason | src/write-grant-view.ts:131 |
| FORM-54 | forms.md: 3. Autofill and Input Hints | Secret value correction hints | src/attention-objects.ts:217 |
| FORM-56 | forms.md: 3. Autofill and Input Hints | Paste handling: composer and secret | src/main.ts:3552 |
| FORM-58 | forms.md: 3. Autofill and Input Hints | Inbox reply textarea | src/inbox/inbox-view.ts:507 |
| FORM-60 | forms.md: 3. Autofill and Input Hints | One-time codes (pairing code, inbox sign-in code) | src/pair-dialog-markup.ts:164 |
| FORM-62 | forms.md: 4. Constraints and Validation | New session Start | src/launch-session.ts:942 |
| FORM-63 | forms.md: 4. Constraints and Validation | Pair and Create pairing code buttons | src/live-regions.ts:108 |
| FORM-64 | forms.md: 4. Constraints and Validation | Composer Send | src/live-regions.ts:62 |
| FORM-65 | forms.md: 4. Constraints and Validation | Pair "Name for this browser" custom message | src/main.ts:1653 |
| FORM-66 | forms.md: 4. Constraints and Validation | Error styling selectors | src/styles.css:1084 |
| FORM-70 | forms.md: 5. Responsive Design and Typography | Emoji search font size | src/styles.css:3718 |
| FORM-73 | forms.md: 6. Styling Form Controls | Composer file picker | src/composer-markup.ts:11 |
| FORM-74 | forms.md: 6. Styling Form Controls | Native radio branding | src/styles.css:2842 |
| FORM-75 | forms.md: 7. JavaScript and AJAX | Composer Enter-to-send IME guard | src/supervisor-message.ts:47 |
| FORM-76 | forms.md: 7. JavaScript and AJAX | Conversation search Enter | src/main.ts:6220 |
| FORM-77 | forms.md: 7. JavaScript and AJAX | Emoji search Enter | src/emoji-picker.ts:86 |
| FORM-78 | forms.md: 7. JavaScript and AJAX | Slash-command palette on the composer | src/supervisor-commands.ts:81 |
| FORM-82 | forms.md: 7. JavaScript and AJAX | AJAX submit handlers (pair :6486, accounts-panel.ts:139, inbox :233 and :514) | src/main.ts:6486 |
| FORM-83 | forms.md: 7. JavaScript and AJAX | Accounts change result | src/accounts-panel.ts:372 |
| FORM-84 | forms.md: 7. JavaScript and AJAX | Composer status, draft note, delivery | src/composer-markup.ts:11 |
| FORM-88 | forms.md: 8. Identity, Payments, and Advanced Security | Values injected into pair markup | src/pair-dialog-markup.ts:179 |
| FORM-89 | forms.md: 11. Multi-Page Forms | New session views (form, grant, starting, error) | src/launch-session.ts:358 |
| FORM-90 | forms.md: 11. Multi-Page Forms | Pair dialog step change | src/pair-dialog-markup.ts:172 |
| VAL-01 | validate-input-after-interaction.md: Implementation Strategy (1. HTML Constraint) | Pair hub address | src/pair-dialog-markup.ts:179 |
| VAL-04 | validate-input-after-interaction.md: The Solution | New session Workers: when validation runs | src/launch-session.ts:960 |
| VAL-05 | validate-input-after-interaction.md: Implementation Strategy (5. Error Text) | New session Workers error wording | src/launch-session.ts:265 |
| VAL-07 | validate-input-after-interaction.md: Implementation Strategy (4. Graceful Recovery) | New session Workers | src/launch-session.ts:502 |
| VAL-08 | validate-input-after-interaction.md: The Solution | Write-grant Folder: when validation runs | src/write-grant.ts:55 |
| VAL-12 | validate-input-after-interaction.md: The Solution | Pair browser name (blank after trim) | src/main.ts:1652 |
| VAL-13 | validate-input-after-interaction.md: Fallbacking & Browser Support | Whole app | src/styles.css:1084 |
| VAL-14 | validate-input-after-interaction.md: The Problem | Search and filter fields (conversation, palette, launch, fleet, emoji) | src/main.ts:6205 |
| VAL-15 | validate-input-after-interaction.md: Other Considerations | New session Workers rule text | src/launch-session.ts:352 |
| REQ-01 | required-field-feedback.md: Implementation Strategy (1. HTML Constraint) | Pair form: hub address, machine name (:179), your name, browser name (:188) | src/pair-dialog-markup.ts:188 |
| REQ-04 | required-field-feedback.md: Other Considerations (2. Submit Buttons) | Pair button | src/pair-dialog-markup.ts:188 |
| REQ-08 | required-field-feedback.md: Other Considerations (1. Asterisks) | New session Workers | src/launch-session.ts:352 |
| REQ-09 | required-field-feedback.md: Other Considerations (1. Asterisks) | Pair email | src/pair-dialog-markup.ts:196 |
| REQ-11 | required-field-feedback.md: Implementation Strategy (4. Error Text) | Write-grant missing value | src/write-grant.ts:56 |
| REQ-14 | required-field-feedback.md: Implementation Strategy (1. HTML Constraint) | Inbox "Name this browser" | src/inbox/inbox-view.ts:234 |
| REQ-15 | required-field-feedback.md: Implementation Strategy (1. HTML Constraint) | Add workers selects | src/fleet-ops-view.ts:428 |
| ERR-02 | accessible-error-announcement.md: Implementation Strategy (4. Focus on Submit) | Pair form failed submit | src/main.ts:6485 |
| ERR-03 | accessible-error-announcement.md: Implementation Strategy (4. Focus on Submit) | Pair exchange failure (server refusal) | src/pairing-dialog.ts:28 |
| ERR-05 | accessible-error-announcement.md: Implementation Strategy (4. Focus on Submit) | New session Workers | src/launch-session.ts:965 |
| ERR-08 | accessible-error-announcement.md: Implementation Strategy (4. Focus on Submit) | Write-grant refusal | src/main.ts:5712 |
| ERR-10 | accessible-error-announcement.md: Implementation Strategy (2. Accessibility Layer) | Accounts change failure | src/accounts-panel.ts:195 |
| ERR-16 | accessible-error-announcement.md: Implementation Guide (3. JavaScript) | Live-region shape across forms | src/live-region.ts:12 |
| A11Y-01 | accessibility.md: Language | App shell | index.html:2 |
| A11Y-02 | accessibility.md: Titles | App shell | src/main.ts:4703 |
| A11Y-03 | accessibility.md: Typography | App shell | index.html:5 |
| A11Y-04 | accessibility.md: Landmarks | App shell | src/conversation-shell.ts:371 |
| A11Y-05 | accessibility.md: Skip links | Conversation list | src/conversation-shell.ts:83 |
| A11Y-06 | accessibility.md: Naming mechanisms | All surfaces: markup buttons | src/conversation-shell.ts:372 |
| A11Y-07 | accessibility.md: Naming mechanisms | All surfaces: created buttons | src/conversation-view.ts:1166 |
| A11Y-08 | accessibility.md: Prefer native HTML | All surfaces: click targets | src/conversation-list.ts:464 |
| A11Y-09 | accessibility.md: Tab order and focusability | All surfaces | src/context-resize.ts:22 |
| A11Y-10 | accessibility.md: ARIA roles and states | Context rail resize grip | src/context-resize.ts:23 |
| A11Y-11 | accessibility.md: ARIA roles and states | Fleet ops gated controls | src/fleet-ops-view.ts:85 |
| A11Y-12 | accessibility.md: ARIA roles and states | Toggles (show work, task filter, code wrap, work rows) | src/main.ts:2643 |
| A11Y-13 | accessibility.md: Inline SVGs | Shell, composer, thread, list icons | src/conversation-shell.ts:165 |
| A11Y-14 | accessibility.md: Images | Composer uploads, PDF preview, reply images | src/rich-pdf.ts:27 |
| A11Y-15 | accessibility.md: Iframes | Attachment page preview | src/attachment-sheet.ts:233 |
| A11Y-16 | accessibility.md: Tables | Quality panel wake table and rubric table | src/quality-panel.ts:48 |
| A11Y-17 | accessibility.md: Focus indicators | All surfaces | src/styles.css:66 |
| A11Y-18 | accessibility.md: Target sizes | Thread and list controls | src/styles.css:2360 |
| A11Y-19 | accessibility.md: Motion and Preferences | Working dots, skeleton, meters, toast | src/styles.css:2263 |
| A11Y-20 | accessibility.md: Color | All surfaces | src/styles.css:2531 |
| A11Y-21 | accessibility.md: Lists | Work rows, context rail, team lanes | src/work-rows-view.ts:300 |
| A11Y-22 | accessibility.md: When to announce | Thread, pairing, launch, accounts errors | src/conversation-view.ts:618 |
| A11Y-23 | accessibility.md: Managing announcements | Header connection chip and working clock | src/main.ts:5219 |
| A11Y-24 | accessibility.md: Focus indicators | Project card toggle (hover reveal) | src/styles.css:3489 |
| A11Y-67 | accessibility.md: Content Visibility Decision Matrix | Thread message time | src/conversation-view.ts:2055 |
| DARK-02 | dark-mode.md: 2. Apply page-wide color scheme to CSS :root or html | Whole page, native scrollbars and controls | src/tokens.css:6, src/tokens.css:254, src/tokens.css:377 |
| DARK-03 | dark-mode.md: Fallbacks & browser support for light-dark() | House tokens (generated) | src/tokens.css:128, src/tokens.css:253, src/tokens.css:376 |
| DARK-04 | dark-mode.md: 3. Define light and dark color tokens | Glass look tokens | src/glass.css:56, src/glass.css:135, src/glass.css:212 |
| DARK-06 | dark-mode.md: JS-based theme detection | System-scheme tracking | src/scheme.ts:43-44 |
| DARK-07 | dark-mode.md: OPTIONAL: Implementing a color-scheme toggle | Appearance commands in the command palette | src/main.ts:4815, src/scheme.ts:67-77 |
| DARK-11 | dark-mode.md: OPTIONAL: Component-specific overrides | Dark wells: raw output transcript, attention payload, connection log | src/tokens.css:661-663 |
| DARK-12 | dark-mode.md: 2. Apply page-wide color scheme to CSS :root or html | Native fields, selects, autofill | src/tokens.css:254, src/tokens.css:377 |
| DARK-13 | dark-mode.md: Setting the accent color | New-session radios, upload progress bar | src/styles.css:2842, src/styles.css:2875, src/composer-uploads.css:15 |
| DARK-15 | dark-mode.md: Issues to be aware of when using scrollbar-color | Scrollbars | src/styles.css:3455, src/styles.css:3459 |
| DARK-16 | dark-mode.md: Further customization | Placeholders | src/styles.css:33-34, src/styles.css:1801, src/styles.css:2506, src/styles.css:3719 |
| DARK-18 | dark-mode.md: Alternative: one custom property per image | Aurora background | src/glass.css:68, src/glass.css:145, src/glass.css:221, src/glass.css:333 |
| DARK-19 | dark-mode.md: 4. Varying images for light and dark mode | Provider marks (inline SVG) | src/provider-mark.ts:25-27 |
| DARK-20 | dark-mode.md: 4. Varying images for light and dark mode | Favicon and Cassy brand mark | public/favicon.svg:3, src/cloud-brand.ts:20 |
| DARK-21 | dark-mode.md: 3. Define light and dark color tokens | glass.css outside its token blocks (2 literals) | src/glass.css:425, src/glass.css:441 |
| DARK-23 | dark-mode.md: 3. Define light and dark color tokens | styles.css (0 literals) | src/styles.css:102, src/styles.css:2191 |
| DARK-24 | dark-mode.md: 3. Define light and dark color tokens | accounts-panel.css (0 literals) | src/accounts-panel.css:1 |
| DARK-25 | dark-mode.md: 3. Define light and dark color tokens | quality-panel.css incl. SVG charts (0 literals) | src/quality-panel.css:21-31 |
| DARK-26 | dark-mode.md: 3. Define light and dark color tokens | image-viewer.css (0 literals) | src/image-viewer.css:11-12 |
| DARK-27 | dark-mode.md: 3. Define light and dark color tokens | composer-uploads.css (0 literals) | src/composer-uploads.css:3 |
| DARK-28 | dark-mode.md: 3. Define light and dark color tokens | rich-content.css incl. Mermaid diagram theme (0 literals) | src/rich-content.css:2-3 |
| DARK-29 | dark-mode.md: OPTIONAL: Component-specific overrides | Raw output text colours (inline styles) | src/transcript-view.ts:93-95, src/raw-output.ts:57-60 |
| DARK-30 | dark-mode.md: 3. Define light and dark color tokens | Forced colours | src/styles.css:54, src/glass.css:323, src/code-frame.css:107, src/accounts-panel.css:103, src/image-viewer.css:31 |
| DARK-31 | dark-mode.md: OPTIONAL: Tailor color pairs to context | More contrast / reduced transparency | src/glass.css:295-314, src/glass.css:513, src/glass.css:579 |
| DARK-34 | dark-mode.md: 4. Varying images for light and dark mode | PDF first-page preview | src/rich-pdf.ts:22-28 |
| DARK-35 | dark-mode.md: 3. Define light and dark color tokens | Machine accents | src/tokens.css:501-658 |
| DARK-36 | dark-mode.md: OPTIONAL: Implementing a color-scheme toggle | Scheme switch frame | src/scheme.ts:13-21, src/styles.css:3303 |
| DARK-37 | dark-mode.md: 3. Define light and dark color tokens | Shared token file for other Cassy pages | public/cassy-tokens.css:9, public/cassy-tokens.css:130, public/cassy-tokens.css:254, public/cassy-tokens.css:376 |
| IMG-01 | optimize-image-priority.md: How to implement | App shell: LCP candidate | src/main.ts:4793, src/conversation-shell.ts:380 |
| IMG-02 | optimize-image-priority.md: Best practices | Whole app: priority hints | index.html:8-12 |
| IMG-03 | optimize-image-priority.md: Example code | Cassy brand mark (list header, thread header, dialogs) | src/cloud-brand.ts:24, src/cloud-brand.ts:33 |
| IMG-05 | optimize-image-priority.md: How to implement | Attachment preview and 48px thumbnail | src/rich-media.ts:108, src/rich-media.ts:48-50 |
| IMG-06 | optimize-image-priority.md: Example code | PDF first-page preview | src/rich-pdf.ts:25-28 |
| IMG-07 | optimize-image-priority.md: How to implement | Image viewer dialog | src/image-viewer.ts:23, src/image-viewer.ts:89 |
| IMG-08 | optimize-image-priority.md: Example code | Composer upload thumbnail | src/composer-uploads.ts:114, src/composer-uploads.css:5 |
| IMG-09 | optimize-image-priority.md: How to implement | Aurora CSS background | src/glass.css:68, src/glass.css:333 |
| IMG-10 | optimize-image-priority.md: How to implement | Attachment video / audio | src/rich-media.ts:110, src/rich-media.ts:119 |
| IMG-11 | optimize-image-priority.md: How to implement | Visual reply iframe | src/attachment-sheet.ts:242-246, src/styles.css:2453 |
| IMG-12 | optimize-image-priority.md: Example code | Favicons and manifest icons | index.html:8-11, public/manifest.webmanifest:10-16 |
| IMG-13 | optimize-image-priority.md: How to implement | Web fonts (affect the text LCP) | src/fonts.css:13, src/fonts.css:22 |
| SAN-01 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Image viewer shell | src/image-viewer.ts:22 |
| SAN-02 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Emoji picker shell | src/emoji-picker.ts:28 |
| SAN-03 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Attention object tick | src/attention-objects.ts:43 |
| SAN-04 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Work rows chevrons | src/work-rows-view.ts:91, 106, 252, 312, 358 |
| SAN-05 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Conversation thread | src/conversation-view.ts:1149, 1166, 1252, 1716, 1733, 1783, 1830, 1907, 1931, 1359, 1370 |
| SAN-06 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Conversation shell and composer | src/conversation-shell.ts:199, 207, 513 |
| SAN-07 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Conversation list rows (inside the project card) | src/conversation-list.ts:482, 507, 543, 761 |
| SAN-08 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Project card, Needs you shortcuts, filters, crown | src/project-navigation.ts:118, 161, 196, 214, 256 |
| SAN-09 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Paired machines register and footer badge | src/paired-machines.ts:161, 175, 211 |
| SAN-10 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Accounts sheet: shell, skeleton, errors | src/accounts-panel.ts:108, 118, 205, 206, 225 |
| SAN-12 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Refresh-usage control | src/account-usage-check.ts:48 |
| SAN-13 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Team tab: crown line and lane avatar | src/team-view.ts:119, 164 |
| SAN-14 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Quality sheet: shell and status lines | src/quality-panel.ts:100, 110, 118 |
| SAN-17 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | New session sheet | src/launch-session.ts:455, 657, 660, 661, 663, 676, 779, 835, 843, 885, 890, 895, 903, 907, 911, 920, 922, 925, 926, 932 |
| SAN-18 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | App shell, palette, dialogs, status rail | src/main.ts:2140, 2783, 4793, 4885, 5205, 5979, 6054, 6706, 6708 |
| SAN-22 | sanitize-untrusted-html.md: Fallbacks & browser support for Sanitizer API | Mermaid diagram (agent-written source to SVG) | src/rich-diagram.ts:27-44 |
| SAN-23 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Markdown in supervisor replies and inbox | src/markdown-renderer.ts:118-127 |
| SAN-24 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Code frames, syntax colour, diffs, raw output, operator inbox | src/rich-syntax.ts:104-107, src/rich-diff.ts:22, src/transcript-view.ts:91-92, src/inbox/inbox-view.ts:35-37 |
| SAN-25 | sanitize-untrusted-html.md: 1. Safely Inserting HTML with `setHTML()` | Visual reply page (agent-written HTML) | src/attachment-sheet.ts:229-234, src/connection.ts:857-858 |
| SAN-27 | sanitize-untrusted-html.md: Sanitizing Untrusted HTML | Other data-derived link and media URLs (15) | src/quality-panel.ts:45, src/app-switcher.ts:48, src/app-switcher.ts:76, src/main.ts:5552, src/main.ts:6091, src/reply-images.ts:54, src/image-viewer.ts:89, src/rich-media.ts:125, src/markdown-renderer.ts:125, src/epic-progress.ts:131, src/epic-progress.ts:189, src/context-rail.ts:156, src/attachment-sheet.ts:166, src/conversation-view.ts:1686, src/conversation-view.ts:2145 |
| SAN-28 | sanitize-untrusted-html.md: Fallbacks & browser support for Sanitizer API | Served policy and Trusted Types | index.html:3 |
| SAN-29 | sanitize-untrusted-html.md: Sanitizing Untrusted HTML | Styles derived from data | src/transcript-view.ts:93-95, src/account-meters.ts:171 |

## Not determined

Open questions the static reading left, as each slice recorded them. Settled since by a headless run: A11Y-67 (the time is in the group name, so it passes), DARK-01 and DARK-05 (the wrong-scheme first paint was measured), DARK-33 (print contrast was measured) and SAN-11 (markup renders; the served policy blocks script).

### Menus and tabs

1. **MENU-09 and MENU-03 were derived from the cascade, not run.** `popover` is an unknown attribute on the floor browsers, the only rule that hides or shows either element depends on `:popover-open`, and that rule is dropped as an invalid selector. I found no polyfill and no `@supports not selector(:popover-open)` guard. A run on Firefox ESR 115 or Safari 16.4 should confirm the exact appearance. It also needs a decision: either the floor in `browser-support.ts` is real (then these are defects) or it should be raised to the popover baseline (Chrome 116, Firefox 125, Safari 17).
2. **MENU-08 tab order.** The popover is confirmed not to be the trigger's next sibling. I could not determine statically whether Tab from the lockup reaches Accounts and Appearance before the Explorer link in each browser, or whether a given screen reader speaks the implicit `aria-details`.
3. **MENU-05 fixed 56px offset.** The phone overflow menu uses `top: calc(56px + env(safe-area-inset-top))`. Whether the header is exactly 56px in every state (two-line identity, landscape phone) is not measurable from the CSS; if it is taller, the popup would overlap it.
4. **`aria-activedescendant` on the two search fields (MENU-35, MENU-30).** Both point a search field at a button it does not own (`main.ts:5057`, `main.ts:6317`). ARIA requires the active descendant to be owned or, for a combobox, controlled. Whether any screen reader announces the target needs a real screen reader pass; I graded the palette partial on structure and left the list search as a pass on the menu question only.
5. **Supervisor commands after a command is chosen.** `reconcile()` replaces the panel's children (`supervisor-commands.ts:184`), which removes the focused command button. A later `returnFocus(origin)` call exists (`main.ts:185`), but I did not trace every path (no-confirm commands, refusals, a shell rebuild in between) to prove focus never drops to `<body>` in the gap.
6. **TAB-12 in forced colors.** The Conversation/Team strip has an explicit forced-colors rule because "a transparent border is painted in a system color here" (comment at `styles.css:1953`). The New session strip uses the same transparent `border-bottom` with no such rule, so both tabs probably show an underline in forced colors, leaving weight as the only cue. Not verified in a forced-colors session.
7. **Toggle buttons that change both label and pressed state.** The tasks filter (`main.ts:6073-6074`) and code frame Source/Preview (`code-frame.ts:140-142`) flip their visible label and `aria-pressed` together ("Preview, pressed"). That is outside both guides, so it is not graded, but it is likely confusing when spoken.
8. **Fleet menus with gated items.** Items the pairing cannot use stay focusable with `aria-disabled="true"` and remain in the arrow order (`fleet-ops-view.ts:83-89`, 199). The guide says "move between enabled items". This looks deliberate (the reason is read on focus), so I did not grade it.
9. **Project card ownership.** I marked Card "yes" for everything in `project-navigation.ts` and for conversation rows. The Paired machines filter strip (TAB-14) is drawn by that file but lives in the Paired machines dialog, so the card rebuild may not touch it.

### Dialog family

- **Scroll chaining (DLG-68 to DLG-82):** I could not tell statically whether the document itself ever scrolls behind a modal. html and body carry `overscroll-behavior: none`, and the shell looks viewport-height with inner scrollers, which would make the missing rules invisible. If the first-run screen or phone list can make the document scroll, these partials become real.
- **Attention/Tasks phone sheet scroll containment:** the open-sheet rule (src/styles.css:2677) sets `overflow-y: auto` with no overscroll-behavior of its own. I did not confirm whether the base `.conversation-context` rule supplies it, so it is not graded under the scroll guide.
- **DLG-05:** which element receives focus after `close(); showModal()`, and whether there is a visible flicker, needs a browser.
- **DLG-24:** on later opens the dialog still holds its previous content, so the gap is first-open only. Where focus sits before the first render, and whether `render()` then moves it onto a control, was not traced.
- **Escape inside the fleet action sheet:** the status container handles Escape on keydown with `event.preventDefault(); event.stopPropagation();` (src/main.ts:5893-5894) while the sheet also has `oncancel` (src/fleet-sheet.ts:27). Whether both fire, and in which order, depends on the browser.
- **Pair dialog:** a second Esc press without user activation may close the dialog in Chrome despite the cancel handler's preventDefault (the guide warns about this); not reproduced.
- **More menu focus:** after `moreMenu.hidePopover()` on an inner button click (src/main.ts:6179) I did not trace where focus lands for each action. The guide asks for focus to return to the trigger.
- **Inline confirmations (DLG-36 to DLG-38):** I did not verify how the question text reaches a screen reader when focus moves to Cancel. No role or aria-describedby appears in the lines read (748-826 and 896-910); the rest of the Bestow block was not read.
- **Fleet menus on desktop:** no outside-click dismissal was found. They are in-flow, so this may be intended.
- **Quality panel:** the host `returnFocus` target was not traced (only the launch and accounts hosts were read, at src/main.ts:1446 and :1459).
- **Emoji tray inside a modal:** whether it can be opened from inside a modal dialog was not traced. It is appended to body at z-index 100, so it would sit under the top layer and be inert.
- **Card column:** DLG-36 to DLG-38 are marked "yes" on the assumption that conversation rows render inside the project card; I did not trace that in src/conversation-list.ts. If they do not, or the rebuild covers only the card header, treat them as "no".

### Forms family

- **FORM-67 / FORM-68 / FORM-69:** the font sizes are verified in CSS, but whether iOS Safari actually zooms was not run. I found no `maximum-scale` in index.html and no phone override raising these controls to 16px, but did not read every media block.
- **Composer textarea height:** `.conversation-composer textarea` sets `resize: none; field-sizing: content; max-height: 25dvh` (src/styles.css:2505). `field-sizing` is newer than the floor. I neither found nor ruled out a JS auto-grow fallback, so the "don't disable textarea resizing" rule is ungraded for it.
- **Launch alerts:** `.launch-invalid`, `.launch-grant-error` and the launch error view are `role="alert"` nodes that exist while `hidden`, then get filled and un-hidden. The guide says a region that is shown rather than changed is not announced reliably; this needs a screen reader run.
- **Pair form whitespace-only values:** only "Name for this browser" is trimmed and re-checked (src/main.ts:1650-1653). A spaces-only "Your name" or "Machine name" passes `required`; what the hub does with it was not traced.
- **Pair email (VAL-03):** the client sends any string. Whether the relay rejects a malformed address, and with what message, was not traced.
- **Secret ask after a failed save (src/attention-objects.ts:249-251):** the controls are disabled while saving, which can drop focus from Save to the body, and the catch does not restore it. This is browser-dependent and not confirmed.
- **Safari and isComposing:** Safari reports `isComposing` as false on the Enter keydown that ends a composition, so the four IME "pass" rows (FORM-75 to FORM-78) may still mis-send there.
- **Secret auto-delete select:** I did not count `SECRET_AUTO_DELETE_CHOICES`, so it is not graded against the selection-control matrix.
- **No-match lines:** whether the conversation list's empty-search text is announced was not traced through conversation-list.ts. The palette's `#palette-no-match` is a pre-existing `role="status"` node (src/main.ts:4821).
- **Select fonts:** `select` is not covered by `button, input, textarea { font: inherit; }` (src/styles.css:28-30), so the write-grant, fleet and secret selects may render in the UA font. Their own rules were only partly read.
- **Wrapped labels without for/id** (pair form, accounts, write grant, inbox sign-in) were graded pass because the association is valid. The guide's literal wording asks for for/id, so a stricter reader could mark them partial.
- **maxlength** on the inbox reply (8000) and browser name (80) truncates a long paste silently, with no counter or hint. It is ungraded because none of the four guides states a rule for it.

### Accessibility basics

- **Phone list to thread focus move.** I did not trace where focus lands when a row is tapped on a phone; the 117 `.focus(` sites were not all read. `skipToConversation` (src/main.ts:2629) covers desktop only, and the skip link is `display: none` under 53rem (src/styles.css:1097).
- **Working line nested in the log.** The "working" line is `role="status"` (src/conversation-view.ts:1484) and the message list is `role="log"` (610). I did not confirm the working turn is appended inside `.msgs`; if it is, a status region is nested in a log and every phase-step change is spoken.
- **`role="log"` on the thread and on Raw output** (src/conversation-view.ts:610, src/transcript-view.ts:43). `log` is an implicit polite live region, so streamed replies and raw terminal frames may be read as they arrive. The comment at transcript-view.ts:41-42 assumes the opposite. This needs a screen-reader run.
- **A11Y-67 message time.** I found no spoken alternative at the two `timeElement` call sites, but did not read every turn-level label; a turn `aria-label` elsewhere could carry the time.
- **A11Y-38 severity.** I did not check whether the attention card also states severity in text; if it does, the dot is decorative and should be `aria-hidden` instead.
- **A11Y-41.** I did not read whether the needs-you shortcut button sets its own `aria-label`, which would make the badge label moot.
- **Paired machines "Remove from this browser"** (src/paired-machines.ts:161) repeats per machine; I did not read whether an `aria-label` with the machine name is added after line 163.
- **Contrast.** No token pair was computed; `src/tokens.css` was not read for ratios. The comment at src/styles.css:2056 records a 1.06-1.19:1 fill on the aurora for one control.
- **Text resize.** `-webkit-text-size-adjust: none` on the raw transcript (src/styles.css:225) and small fixed sizes (`.context-plate` 9px at src/styles.css:2579, the "Enter ↵" hint 10px at 3109) were seen but not tested under 200% zoom or text-spacing overrides.
- **Small inline targets.** `.quality-release { padding: 0; ... }` (src/quality-panel.css:84) and `.project-machine-chip { min-height: 28px }` (src/styles.css:3492) may fall under 24px or crowd neighbours; they need measuring.
- **Links that open a new tab without saying so** (src/markdown-renderer.ts:126, src/main.ts:6092, src/quality-panel.ts:45), versus the app switcher, which adds sr-only "(opens in a new tab)" (src/app-switcher.ts:48). The guide has no rule for this, so it is not graded.
- **Unread remainder.** 11 `<svg` lines and about 50 `title` sites were not individually read.

### Dark mode, images, untrusted HTML

- **DARK-01 and DARK-05:** both mechanisms are verified in the source, but whether a visible frame is painted before the fix-up depends on network and engine timing; not measured.
- **DARK-10:** the fixed `black-translucent` value is verified; the white-on-pale status bar is expected iOS behaviour, not seen on a device.
- **DARK-17:** the missing scrim rests on `::backdrop` not inheriting custom properties before Chrome 122 / Firefox 120 / Safari 17.4; not run on those engines.
- **DARK-33:** whether an engine darkens light text when backgrounds are dropped in print was not checked.
- **DARK-13:** Safari's checkmark / radio-dot contrast against `--color-action` (`#5B3FE0` light, `#A897FF` dark) was not checked; the guide asks for a Safari test in both schemes.
- **DARK-28:** the Mermaid renderer (`pele`) output was not inspected. If it emits literal colours rather than its CSS variables, or if `presentationSvg` (rich-diagram.ts:10-22) moves a `var()` value from `style` into a presentation attribute, diagram colours may not follow the scheme.
- **Floor mismatch seen in passing:** `color-mix()` (src/tokens.css:7-9, src/rich-content.css:9-10) needs Chrome 111, one above the stated Chrome 110 floor. On exactly Chrome 110 the derived `--bg-raised` inside dark wells and the diff add/remove tints would be dropped. Not verified.
- **SAN-28:** only the hub and hosted-deploy policies were read. What Vite dev / preview or any other host sends is unknown, and index.html has no meta fallback, so the "script is refused" limit on SAN-11, 15, 16 and 26 holds only where that header is served.
- **SAN-22:** whether the native Sanitizer's default allow-list keeps the SVG elements these diagrams need (so whether a `setHTML`-first path is workable) was not determined.
- **SAN-11, 15, 16:** an honest hub serialises these fields as numbers; whether any path on the machine can put agent-controlled text there was not traced into the Rust side.
- **Outside the three guides, seen while tracing and not graded:**
  - List rows are compared as `node.innerHTML !== markup` (conversation-list.ts:482; project-navigation.ts:118, 161, 196, 256; paired-machines.ts:175) while `escapeHtml` writes `&#39;` and `&quot;` into text, which the browser serialises back as plain quotes. Any row whose text has an apostrophe (for example the "Can't reach …" note) is probably rewritten on every list render.
  - The `querySelector` calls at conversation-view.ts:576 and :1156 build a `[data-key="reply:<id>"]` selector from a notification id without `CSS.escape`, which would throw on an id containing a quote.
