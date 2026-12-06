import "../src/styles.css";
import { COLOURWAYS } from "../src/scheme";
import { applyTheme, parseSolvedTheme } from "../src/theme-apply";
import { renderConversationFixture } from "./conversations";

/**
 * The page an agent's preview is photographed from (cas-5c55): the real
 * conversation list, thread, ask, composer and paired-machines dialog, composed
 * by the existing fixture renderer so it cannot drift from the app.
 *
 * Query: `scheme=light|dark` (the capture sets the scheme here, so no media
 * emulation is needed), `colourway=<key>` for a built-in colourway, and
 * `theme=<solved theme JSON>`, re-checked by theme-apply before any property is
 * written. A bad theme paints nothing: the page says so and the capture fails
 * loudly instead of showing Slate as if it were the theme.
 */
export function renderThemeSpecimen(app: HTMLElement, search = window.location.search): void {
  const params = new URLSearchParams(search);
  const root = document.documentElement;
  const scheme = params.get("scheme");
  if (scheme === "light" || scheme === "dark") root.dataset.scheme = scheme;
  const colourway = params.get("colourway");
  if (COLOURWAYS.some(({ key }) => key === colourway) && colourway !== COLOURWAYS[0].key) root.dataset.colourway = colourway!;
  const theme = params.get("theme");
  if (theme) {
    try {
      applyTheme(root, parseSolvedTheme(JSON.parse(theme)));
    } catch (error) {
      app.textContent = `Theme refused: ${error instanceof Error ? error.message : String(error)}`;
      root.dataset.themeSpecimen = "refused";
      return;
    }
  }
  renderConversationFixture(app, "theme-specimen");
  // A short dialog leaves the thread's bubbles and code frame visible above and
  // below it, so one capture shows every role instead of a dialog hiding them.
  app.querySelector<HTMLElement>("#paired-machines-dialog")?.style.setProperty("max-height", "min(46dvh, 340px)");
  root.dataset.themeSpecimen = "ready";
}
