# Commander's visual language: what today's look gets wrong, and what it gets right

Audience: the operator, then whoever builds the replacement.
Captured headless from production code at tree `edf362f15b` on December 5, 2026, at 1280×800 and 390×844, in light and dark, against the fixture site. Counts come from [the token inventory](2026-12-05-visual-language-inventory.md). The three replacements are drawn in [the concepts page](2026-12-05-visual-language-concepts.html) and compared in [the comparison](2026-12-05-visual-language-comparison.md).

**Verdict:** Commander has two channels for meaning besides words, colour and shape, and today's look spends both on decoration. A third to a half of a phone screen is coloured before anything asks for the operator, and round is the shape of almost everything, so neither can say "this needs you" or "press this".

**Was:** on a phone with one blocker and one question, 35% of the screen is colour in light and 46% in dark, and amber is 41% and 30% of that colour. One thread view draws eight corner radii, and 30 of its 54 painted boxes are pills or circles. **Now, in the pick:** 18% of the same screen is colour in both themes, and amber is 85% and 88% of it. Each concept has at most four radii, each with a named use.

On the operator's point about left highlights: I agree, and the bar is the smallest part of the problem. A coloured bar on the left edge is what a generated interface reaches for when it wants a box to look important and has no better idea. Commander has 23 of them and they mean four different things (finding 6). The same habit shows in the glass, the gradients, the pills and the glow: each is a default that looks finished and says nothing. Glass was a fair pick in October and it is consistent with itself. It is also the look every generated dashboard has had since.

Paths are relative to `hub-web/src/`. `css` is `styles.css`, `glass` is `glass.css`, `tok` is `tokens.css`. The numbers 1 to 14 are stable; the comparison refers to them.

## Colour is spent before anything needs you

### 1. A third to a half of the screen is colour at rest

Every pixel of the phone conversation was sorted by hue. A pixel counts as colour when its OKLCH chroma is 0.05 or more.

| Screen | Colour | Red | Amber | Violet | Blue | Teal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Today, light | 35% | 15% | 14% | 3% | 0.3% | 2% |
| Today, dark | 46% | 4% | 14% | 20% | 5% | 3% |
| The pick, light | 18% | 0.5% | 16% | 0.1% | 0.7% | 0.9% |
| The pick, dark | 18% | 0.4% | 16% | 0% | 0.5% | 0.9% |

In light the spender is the red blocker. In dark it is the wallpaper: a violet, teal and pink aurora behind every panel. Amber covers about the same area in all four rows. What changes is how much else competes with it.

Where: the aurora is built from `glass:60-67` (light) and `glass:138-144` (dark) and painted at `glass:333`.

<img src="2026-12-05-visual-language/today/today-conversation-ask-phone-light.png" alt="Phone, light. A red blocker card, an orange gradient question card with two white buttons on a dark orange tray, an amber Waiting on you banner, a red stop button in the header and a violet send button, over a pale violet, teal and pink wallpaper." width="390">

<img src="2026-12-05-visual-language/today/today-conversation-ask-phone-dark.png" alt="Phone, dark. The same thread. The wallpaper is deep violet at the top left and teal at the top right. The blocker is a dark red-brown card with a red left edge." width="390">

### 2. A blocker is a red flood in light, and a different card in dark

In light the blocker card is filled with `#B3261E`, the same red as an error. It is louder than the question under it. In dark the same card is a dark tint with a 4px red bar on its left edge. One card has two designs, and the dark one is the left-bar pattern.

Today's rule is that amber means "needs you" and nothing else is an alarm. A blocker that wants a reply is a "needs you", and it is the reddest thing in the product.

Where: `css:2290-2291`; `--crit-tint` is `#B3261E` in light (`tok:112`) and `#3A1F1E` in dark (`tok:236`); `--crit-edge` is transparent in light and `#EF7B72` in dark (`tok:114`, `tok:238`).

<img src="2026-12-05-visual-language/today/today-conversation-blocker-desktop-dark.png" alt="Desktop, dark. The blocker in the thread is a dark red-brown bubble with a coral bar down its left edge. The context rail on the right says Waiting on you and Blocker in amber text." width="640">

### 3. One question is drawn twice in the thread and five ways in the rail

In the thread the question is an amber-to-coral gradient card, and directly under it an amber "Waiting on you" banner repeats its first words. The two ambers are different: the card is a gradient from `#FFD983` to coral, the banner is flat `#FFC46E`.

In the rail the same single question is marked by a "Needs you" filter pill with an outline and a count, a "NEEDS YOU" heading, a row with an outline, a thicker left edge and a second count, and then, in the project's own card, an amber time and an amber dot.

Where: `glass:396-399` (card), `css:3594-3600` (filter and row), `css:3482` (dot).

<img src="2026-12-05-visual-language/today/today-conversations-list-phone-light.png" alt="Phone, light. The list has a Needs you pill with a count of 1, a Needs you heading, an outlined row with a thicker left edge and another count of 1, and lower down the cas-src card with a brown time and a brown dot." width="390">

### 4. In light, amber is brown

Amber cannot be read as text or as a thin mark on white, so the light theme sets `--state-warn` and `--warn-text` to `#7F5504`, a brown. They are read 59 times. The dot, the time and the outline in the capture under 3 are brown, while the count badge and the question card beside them are amber. "Needs you" is two colours on one screen.

Where: `tok:75`, `tok:91`.

### 5. Violet means six things

`#5B3FE0` has six token names and is read 115 times. It is the link colour, the focus ring, the selected row, the operator's bubble, the filled button and the eyebrow over a heading. A colour that marks everything that is not a state cannot also mark the one action. The New session sheet shows two filled violet buttons at once, Attach and Start, and the record says there is one action colour (`hub-web/DESIGN.md:216`).

Where: `glass:102` and the duplicates table in the inventory; filled buttons at `glass:425`.

<img src="2026-12-05-visual-language/today/today-launch-form-desktop-light.png" alt="Desktop, light. The New session sheet. A serif title, a violet tinted project row, a violet tinted Claude tile and account row, a filled violet Attach button in the list and a filled violet Start button in the bar. The app behind the sheet is blurred." width="640">

## Shape says nothing

### 6. Left-edge bars: 23 rules, four meanings, and one drawn by accident

The style sheets hold 35 rules that draw on an element's left edge. 5 are one-pixel dividers, 2 are forced-colours fallbacks and 5 switch a bar off. The other 23 are accent bars:

| Colour | Rules | Means | Where |
| --- | ---: | --- | --- |
| Red | 8 | An error, or blocked | `css:2110`, `2290`, `2291`, `2924`, `2928`, `3755`, `3780`; `glass:536` |
| Amber | 7 | A warning, or a question | `css:430`, `2109`, `2285`, `2286`, `2334`, `3600`; `glass:535` |
| Grey or the text colour | 5 | A quotation, a note, a preview | `css:824`, `2103`, `2121`, `2461`, `3233` |
| Violet | 3 | "Next", a jump link, a critical notice | `css:270`, `578`; `accounts-panel.css:34` |

A bar that means an error, a warning, a question, a quotation and "next" tells the reader only that the box is special. One of the three violet bars marks a notice the code calls critical (`css:578`), in the colour used for links.

The look already retreated from the pattern once: Glass hides the bar on the selected row (`glass:318`) and sets the question card's bar to transparent (`glass:119`).

That transparent bar still shows. The card's gradient repeats under the 4px transparent border, so the left edge shows the far end of the gradient. In the light capture under 1 the four pixels at the card's left edge are `#FFAB7D`, the colour of its right edge, beside `#FFD280` where the gradient starts. In dark they are `#FF9B69` beside `#FFC76F`. The question card has a coral left bar that no rule asked for.

<img src="2026-12-05-visual-language/today/today-launch-error-desktop-light.png" alt="Desktop, light. The New session sheet after a refusal. A white box with a red bar down its left edge says Claude isn't logged in on Atlas. The only filled button says Back." width="640">

### 7. Nearly everything is a pill

The style sheets have 98 pill and circle sites. Sorted by selector, 48 are buttons, 27 are dots, avatars and meters, and 23 are things that are not pressed: tags, counts, a search field, dividers, status words. (Glass then gives the search field 16px corners, `glass:383`.) In the thread view 30 of 54 painted boxes are pills or circles.

When a count, a tag, a filter, a field and a button are all the same capsule, round stops meaning "press". The capture under 8 shows the Needs you filter, its count, four header buttons, the banner, the composer field and Send, all capsules.

### 8. Eight corner radii in one view

What each view draws, measured in the browser at 1280×800 in light. Boxes behind an open dialog are counted.

| View | Painted boxes | Corner radii, px | Pills and circles | Blurred panels | Shadows | Type families |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| List | 25 | 12, 16, 22 | 16 | 1 | 1 | Inter, serif, mono |
| Thread | 54 | 7, 12, 16, 20, 22, 23, 26, 28 | 30 | 4 | 7 | Inter, mono |
| Thread with a question | 55 | 8, 12, 16, 20, 22, 23, 26, 28 | 30 | 4 | 6 | Inter, mono |
| New session | 58 | 12, 16, 22, 24 | 30 | 2 | 3 | Inter, serif, mono |
| Pair a machine | 30 | 12, 16, 22, 24 | 17 | 2 | 3 | Inter, serif, mono |
| Accounts | 45 | 12, 16, 22, 24 | 32 | 2 | 2 | Inter, serif, mono |

The thread has eight radii and the capsules. A bubble is `28px 28px 28px 9px`, the composer field is 23px, the panel behind it is 22px, a card is 16px, a tile is 12px. No step in that list means anything. In the style sheets 64 of 243 radius declarations are literal numbers in 25 different values, and two of the eight radius tokens are never read.

Where: `css:2278-2280` (bubble), `css:2505` (composer), `glass:29` (panel); the full list is in the inventory.

<img src="2026-12-05-visual-language/today/today-conversation-thread-desktop-light.png" alt="Desktop, light. Three frosted panels over a pastel wallpaper. The thread has a violet gradient bubble, a grey bubble, an orange gradient question, an amber banner, a capsule composer field, three round icon buttons and a violet gradient Send." width="640">

### 9. Boxes inside boxes

The list is a frosted panel with 22px corners. Inside it each project is a card with 16px corners. Inside the card the selected supervisor is a row with its own outline and 12px corners, and inside the row is a round avatar with a round dot on its corner. That is four nested rounded shapes to show one name. The left panel of the capture under 8 shows it, at the cas-src card.

## Surfaces and depth

### 10. Frosted glass over a wallpaper

There are 11 `backdrop-filter` declarations, and the thread view has 4 blurred panels on screen. The chrome is 60% white, or 54% indigo, over the aurora, so the same header is lilac at the left of the window and mint at the right. Behind every dialog the whole app is drawn again, blurred.

The blur has a cost that is already on record: the radius was cut from 26px to 16px because it slowed timing-sensitive journeys (`glass:31`). I did not measure frame times.

Where: `glass:343`, `412`, `446`, `451`, `462`; `--look-glass` at `glass:69` and `146`.

<img src="2026-12-05-visual-language/today/today-pairing-step-1-desktop-dark.png" alt="Desktop, dark. The Pair a machine dialog over a blurred copy of the app. The title Cassy Cloud is in a serif. A field with rounded corners, a capsule Close and a violet gradient Create pairing code." width="640">

### 11. Gradients and glows on the things that are pressed

There are 45 gradient calls, 37 of them inside Glass's tokens. Send, Start, Attach and every other primary button are a violet-to-blue gradient with a violet glow under them. The operator's bubble is a second violet gradient with a second glow. The question card and its tray are two more gradients. The thread view casts 7 different shadows.

A filled button is already the loudest control on a sheet. The gradient and the glow add nothing the fill does not say.

Where: `glass:76-80`, `glass:388`, `glass:397-399`, `glass:425`.

### 12. Control outlines are under 3:1

The outline of a field or a quiet button is `--line-strong`, read 67 times. Glass sets it to a 42% violet. Over white that is `#ADA8CA`, 2.3:1. In dark it is `#605A83` over `#1A1830`, 2.7:1. The outline of a control needs 3:1. The house value that Glass replaced, `#8F8371`, is 3.7:1 on white.

This is the one contrast failure I found. Text passes: secondary text is 8.87:1 on white, the brown amber 6.56:1, white on the violet 6.50:1.

Where: `glass:93`, `glass:170`; `tok:71`. The search field, the composer and the dialog fields are at `css:1800`, `2505`, `3145`.

## Type

### 13. A serif on form titles, in a face that is not shipped

"New session", "Cassy Cloud", the welcome line and seven other titles are set in `--font-display`, a serif stack that starts with Iowan Old Style. Commander ships Inter and JetBrains Mono only (`fonts.css:10`, `fonts.css:19`), so the serif is whatever the machine has: Iowan on a Mac, Palatino or Georgia elsewhere, a different fallback on Linux. A title in a book face over a form of capsules reads as borrowed, and it is the only place the face appears.

Where: `css:328`, `1728`, `1888`, `2588`, `2757`, `2817`, `2926`, `3231`; `quality-panel.css:7`, `13`; the stack is `tok:15`.

## The system under the look

### 14. Two token layers, and the second re-colours the first

There are 152 tokens. `tokens.css` is generated from the house design tokens: warm stone lines, an indigo action colour, 4px cards. `glass.css` then gives 51 of them new values and adds 33 of its own. A reader looking for the action colour finds `#2E3A9F` in the generated file (`tok:80`) and has to know that `glass:102` replaces it.

33 tokens are read once and 6 never. This is also the good news: colour is almost entirely in tokens, so a new palette is a change of values. Shape is not in tokens, and that is where the work is.

## Every template tell, and what replaces it

The tells named in the request, checked against the code, with what each concept does instead.

| Tell | Today | A · Paper | B · Blueprint | C · Strata |
| --- | --- | --- | --- | --- |
| Left accent bar | 23 rules, 4 meanings (6) | A state is a word with a dot; a question is an amber highlight over its label | A state is a shaped mark and an uppercase word; a question has an amber outline | A state is a word with a dot; a question is a whole flat amber card |
| Glass blur | 11 declarations (10) | Flat opaque paper | Opaque panels on a drafting grid | Opaque steps of tone |
| Wallpaper | A three-hue aurora (1) | None | An 8px grid in the field's own hue | Soft bands in the page's own hue |
| Gradient buttons | 45 gradient calls (11) | One flat ink button | One flat cobalt button | One flat teal button |
| Violet glow | 2 glow tokens, 7 shadows in a view (11) | No shadow at all | No shadow at all | One shadow, for a sheet or dialog |
| Everything a pill | 98 sites (7) | Nothing round but state dots | Nothing round at all | Only buttons are round |
| Uniform rounded cards, nested | 4 levels in the list (9) | No card box: a ruled section | One outline per card | One tone step per card, no border |
| Many radii | 8 in one view (8) | 0, 4px and 2px | 0 | 16, 10 and 6px, and the button pill |
| Serif title on a form | 10 uses (13) | Inter, with mono small capitals for labels | Mono uppercase | Inter throughout |
| Red flood for a blocker | 1 card, light only (2) | A red "Blocked" label on a plain row | A red triangle and label on an outlined card | A red "Blocked" label on a neutral card |
| Brown standing in for amber | 59 reads (4) | Amber is a fill with dark text | Amber is a fill, or text on cobalt | Amber is a fill with dark text |
| One accent for everything | 6 names, 115 reads (5) | Ink is the accent; hue is for states only | One blue for the field; amber against it | Teal on one button and on links |
| Emoji as icons | Not found | | | |

On the last row: the chrome uses line icons and the providers' own marks. Emoji appear only in the emoji picker's data and in text the supervisors write. That one is not a problem today.

## What is already right

- **Amber as the one attention colour, and "needs you" first in the list.** The idea is right. The execution dilutes it (1, 3, 4).
- **The fallbacks.** Glass turns opaque and unblurred under more contrast, reduced transparency and forced colours (`glass:295`, `307`, `579`), and adds no motion. Any replacement should keep that discipline.
- **Text contrast.** Every text pair I computed passes 4.5:1. Reading surfaces were kept nearly opaque on purpose.
- **Colour is tokenised.** Only 2 literal colours are written in rules, and a test fails when the tokens and the record drift (`tokens.test.ts`).
- **The provider marks, the crown and the density of the rail.** All three concepts keep them.
- **Inter and JetBrains Mono, bundled.** The pair works; the serif is the odd one.

## Limits

- Captures are from the fixture site with fixture data, not a live hub. Ten views were captured; the Team tab, the operator inbox and the raw-output drawer were not.
- The pixel count is of one screen, the phone conversation with a blocker and a question. Anti-aliased text adds about one point of red, blue and pink to every row. The pick's screen is a drawing of the thread and does not redraw today's tabs, header buttons and composer tools, so a small part of the drop is chrome that is not there. In light, the pale wallpaper falls under the chroma floor and counts as neutral.
- The per-view table counts what the browser computed at rest, in light, on desktop. It includes boxes behind an open dialog.
- Contrast is computed from token values, with translucent colours flattened over the surface named. Text over the aurora itself was not measured.
- Hover, focus, motion and forced-colours rendering were read in the code and not captured.
