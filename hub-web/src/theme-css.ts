/**
 * A theme's own CSS and background image (docs/design/hub-web/agent-themes.md §4).
 * The hub checked the text before it solved the theme (cas-cli/src/theme/css.rs:
 * nothing that loads a file, nothing that moves inside an image). It goes into
 * one adopted sheet, after the app's styles and unlayered, so it can restyle
 * anything except the rails in the first cascade layer of tokens.css and
 * styles.css. Commander and the preview specimen both paint through here.
 */
import { PHONE_MEDIA_QUERY } from "./viewport";

export interface ThemeLook { css: string; /** Motion pace "still": the rails hold every animation. */ still: boolean }

const COMPOSITED = new Set(["transform", "translate", "rotate", "scale", "opacity", "animation-timing-function"]);
let sheet: CSSStyleSheet | undefined;
let backgroundUrl: string | undefined;

/** Battery on a phone: keyframes that animate anything the compositor cannot run alone are dropped. */
function dropCostlyKeyframes(owner: CSSStyleSheet | CSSGroupingRule): void {
  for (let index = owner.cssRules.length - 1; index >= 0; index--) {
    const rule = owner.cssRules[index];
    if (rule instanceof CSSKeyframesRule) {
      if ([...rule.cssRules].some(frame => [...(frame as CSSKeyframeRule).style].some(name => !COMPOSITED.has(name)))) owner.deleteRule(index);
    } else if (rule instanceof CSSGroupingRule) dropCostlyKeyframes(rule);
  }
}

/** Paint a theme's CSS, or clear it with undefined. */
export function paintThemeCss(look: ThemeLook | undefined): void {
  const root = document.documentElement;
  if (typeof CSSStyleSheet !== "function" || !("adoptedStyleSheets" in document) || (!look && !sheet)) return;
  if (!sheet) {
    sheet = new CSSStyleSheet();
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    const hidden = () => root.toggleAttribute("data-theme-hidden", document.hidden);
    document.addEventListener("visibilitychange", hidden);
    hidden();
  }
  sheet.replaceSync(look?.css ?? "");
  if (look && matchMedia(PHONE_MEDIA_QUERY).matches) dropCostlyKeyframes(sheet);
  root.toggleAttribute("data-theme-css", look !== undefined);
  if (look?.still) root.dataset.themePace = "still";
  else delete root.dataset.themePace;
}

/** Point `--theme-background-image` at an image, or clear it. A blob: address is released when replaced. */
export function paintThemeBackground(url: string | undefined): void {
  const style = document.documentElement.style;
  if (backgroundUrl?.startsWith("blob:")) URL.revokeObjectURL(backgroundUrl);
  backgroundUrl = url;
  if (url) style.setProperty("--theme-background-image", `url("${url}")`);
  else style.removeProperty("--theme-background-image");
}
