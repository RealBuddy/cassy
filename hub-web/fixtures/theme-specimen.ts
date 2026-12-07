import "../src/styles.css";
import { COLOURWAYS } from "../src/scheme";
import { applyTheme, parseSolvedTheme } from "../src/theme-apply";
import { paintThemeBackground, paintThemeCss } from "../src/theme-css";
import { renderConversationFixture } from "./conversations";

/**
 * The page an agent's preview is photographed from (cas-5c55): the real
 * conversation list, thread, ask, composer and paired-machines dialog, composed
 * by the existing fixture renderer so it cannot drift from the app.
 *
 * Query: `scheme=light|dark` (the capture sets the scheme here, so no media
 * emulation is needed), `colourway=<key>` for a built-in colourway, and
 * `theme=served` for the solved theme the capture serves beside this page as
 * `preview-theme.json` (and its image as `preview-background`), re-checked by
 * theme-apply before any property is written. A bad theme paints nothing: the
 * page says so and the capture fails loudly instead of showing Slate as if it
 * were the theme.
 *
 * `check=ink|ground` is the pair the rendered contrast check compares
 * (cas-cli/src/theme/render.rs): both close the dialog, whose scrim would dim
 * what is measured, wait for the page to stop moving and list where the text
 * is in `data-theme-probes`; `ground` then hides every glyph. `look=plain`
 * leaves the theme's CSS and image off: the same theme as the solver left it,
 * which is what the check holds the CSS against.
 */
export async function renderThemeSpecimen(app: HTMLElement, search = window.location.search): Promise<void> {
  const params = new URLSearchParams(search);
  const root = document.documentElement;
  const scheme = params.get("scheme");
  if (scheme === "light" || scheme === "dark") root.dataset.scheme = scheme;
  const colourway = params.get("colourway");
  if (COLOURWAYS.some(({ key }) => key === colourway) && colourway !== COLOURWAYS[0].key) root.dataset.colourway = colourway!;
  if (params.get("theme") === "served") {
    try {
      const served = await (await fetch("preview-theme.json", { cache: "no-store" })).json();
      applyTheme(root, parseSolvedTheme(served));
      const plain = params.get("look") === "plain";
      if (!plain && typeof served.css === "string") paintThemeCss({ css: served.css, still: served.motion?.pace === "still" });
      if (!plain && served.background) paintThemeBackground(new URL("preview-background", window.location.href).href);
    } catch (error) {
      app.textContent = `Theme refused: ${error instanceof Error ? error.message : String(error)}`;
      root.dataset.themeSpecimen = "refused";
      return;
    }
  }
  renderConversationFixture(app, "theme-specimen");
  const dialog = app.querySelector<HTMLDialogElement>("#paired-machines-dialog");
  // A short dialog leaves the thread's bubbles and code frame visible above and
  // below it, so one capture shows every role instead of a dialog hiding them.
  dialog?.style.setProperty("max-height", "min(46dvh, 340px)");
  const check = params.get("check");
  if (check) {
    dialog?.close();
    await document.fonts.ready;
    root.dataset.themeProbes = await settledProbes(app);
    if (check === "ground") root.dataset.themeInk = "hidden";
  }
  root.dataset.themeSpecimen = "ready";
}

/**
 * The thread pins itself to its newest message a frame or two after it renders,
 * which moves every line. The capture's listener answers `preview-settle` after
 * a tenth of a second, and the browser's virtual clock waits for a request, so
 * each round lets real frames pass; the probes are the first two rounds that agree.
 */
async function settledProbes(app: HTMLElement): Promise<string> {
  let probes = textProbes(app);
  for (let rounds = 0; rounds < 20; rounds++) {
    await fetch("preview-settle", { cache: "no-store" }).catch(() => undefined);
    const next = textProbes(app);
    if (next === probes) break;
    probes = next;
  }
  return probes;
}

/**
 * Where the text is: the viewport size, then one `left top width height floor
 * node label` per visible line of text, `|` between them. The floor is WCAG's
 * 4.5, or 3 for large text; `node` counts the page's text nodes in order, so a
 * line can be found again in a capture laid out differently. Disabled controls are exempt, as WCAG exempts them, and
 * a line something else covers is not measured.
 */
function textProbes(app: HTMLElement): string {
  // The space left hanging where a line wraps has a box of its own, a few pixels wide and empty.
  const MIN_PROBE_WIDTH = 8;
  const probes = [`${window.innerWidth} ${window.innerHeight}`];
  const walker = document.createTreeWalker(app, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  let index = -1;
  for (let node = walker.nextNode(); node && probes.length <= 400; node = walker.nextNode()) {
    index++;
    const text = node.nodeValue ?? "", parent = node.parentElement;
    if (!parent || !/[\p{L}\p{N}]{2}/u.test(text) || parent.closest(":disabled, [aria-disabled='true'], [inert]")) continue;
    if (!parent.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const style = getComputedStyle(parent), size = parseFloat(style.fontSize);
    const floor = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700) ? 3 : 4.5;
    const label = `${parent.tagName.toLowerCase()}${parent.classList[0] ? `.${parent.classList[0]}` : ""} ${text.trim().slice(0, 24)}`.replace(/[^A-Za-z0-9._ -]/g, "").replace(/ +/g, " ").trim();
    range.selectNodeContents(node);
    for (const rect of range.getClientRects()) {
      const left = Math.max(0, Math.floor(rect.left)), top = Math.max(0, Math.floor(rect.top));
      const width = Math.min(window.innerWidth, Math.ceil(rect.right)) - left, height = Math.min(window.innerHeight, Math.ceil(rect.bottom)) - top;
      if (width < MIN_PROBE_WIDTH || height < 4 || document.elementFromPoint(left + width / 2, top + height / 2) !== parent) continue;
      probes.push(`${left} ${top} ${width} ${height} ${floor} ${index} ${label}`);
    }
  }
  return probes.join("|");
}
