import { PHONE_MEDIA_QUERY } from "./viewport";

export interface ThemeLook { css: string; still: boolean }

const COMPOSITED = new Set(["transform", "translate", "rotate", "scale", "opacity", "animation-timing-function"]);
let sheet: CSSStyleSheet | undefined;
let backgroundUrl: string | undefined;

function dropCostlyKeyframes(owner: CSSStyleSheet | CSSGroupingRule): void {
  for (let index = owner.cssRules.length - 1; index >= 0; index--) {
    const rule = owner.cssRules[index];
    if (rule instanceof CSSKeyframesRule) {
      if ([...rule.cssRules].some(frame => [...(frame as CSSKeyframeRule).style].some(name => !COMPOSITED.has(name)))) owner.deleteRule(index);
    } else if (rule instanceof CSSGroupingRule) dropCostlyKeyframes(rule);
  }
}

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

export function paintThemeBackground(url: string | undefined): void {
  const style = document.documentElement.style;
  if (backgroundUrl?.startsWith("blob:")) URL.revokeObjectURL(backgroundUrl);
  backgroundUrl = url;
  if (url) style.setProperty("--theme-background-image", `url("${url}")`);
  else style.removeProperty("--theme-background-image");
}
