// A solved agent theme (cas-cli/src/theme, docs/design/hub-web/agent-themes.md)
// is a closed set of values: hex roles, whole-pixel radii and one shadow preset.
// This is the only place those values become CSS custom properties. Every name
// written comes from the lists below and every value is re-checked, so no text
// from the hub ever reaches a stylesheet.

export const THEME_ROLES = ["canvas", "mark", "surface", "sunken", "line", "edge", "ink", "ink2", "off", "action", "on-action", "link", "select", "you", "on-you"] as const;
export type ThemeRole = typeof THEME_ROLES[number];
export type ThemeShadow = "none" | "soft" | "standard" | "firm";

export interface SolvedTheme {
  solver: number;
  name: string;
  light: Record<ThemeRole, string>;
  dark: Record<ThemeRole, string>;
  radius: { container: number; control: number; tag: number };
  shadow: ThemeShadow;
}

/** Strata's one shadow and its scrim, per preset. `standard` is the token value. */
export const SHADOW_PRESETS: Record<ThemeShadow, { overlay: string; backdrop: string }> = {
  none: { overlay: "none", backdrop: "rgb(20 16 10 / 0.1)" },
  soft: { overlay: "0 8px 24px rgb(20 16 10 / 0.16)", backdrop: "rgb(20 16 10 / 0.14)" },
  standard: { overlay: "0 16px 40px rgb(20 16 10 / 0.24)", backdrop: "rgb(20 16 10 / 0.18)" },
  firm: { overlay: "0 24px 56px rgb(20 16 10 / 0.36)", backdrop: "rgb(20 16 10 / 0.28)" },
};

const HEX = /^#[0-9A-Fa-f]{6}$/;
const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);

function roles(value: unknown, scheme: string): Record<ThemeRole, string> {
  if (!isRecord(value)) throw new Error(`theme.${scheme} is not an object`);
  const out = {} as Record<ThemeRole, string>;
  for (const role of THEME_ROLES) {
    const hex = value[role];
    if (typeof hex !== "string" || !HEX.test(hex)) throw new Error(`theme.${scheme}.${role} is not #RRGGBB`);
    out[role] = hex;
  }
  return out;
}

/** Re-check the shape of a theme that came off the wire or a query string. */
export function parseSolvedTheme(value: unknown): SolvedTheme {
  if (!isRecord(value)) throw new Error("theme is not an object");
  const { radius, shadow } = value;
  if (typeof value.solver !== "number" || typeof value.name !== "string") throw new Error("theme has no solver version or name");
  if (!isRecord(radius)) throw new Error("theme.radius is not an object");
  for (const key of ["container", "control", "tag"] as const) {
    if (!Number.isInteger(radius[key]) || (radius[key] as number) < 0 || (radius[key] as number) > 64) throw new Error(`theme.radius.${key} is not a whole px`);
  }
  if (typeof shadow !== "string" || !Object.hasOwn(SHADOW_PRESETS, shadow)) throw new Error("theme.shadow is not a preset");
  return {
    solver: value.solver,
    name: value.name,
    light: roles(value.light, "light"),
    dark: roles(value.dark, "dark"),
    radius: { container: radius.container as number, control: radius.control as number, tag: radius.tag as number },
    shadow: shadow as ThemeShadow,
  };
}

/** The allow-listed property names and their values for one solved theme. */
export function themeProperties(theme: SolvedTheme): [string, string][] {
  const properties: [string, string][] = [];
  for (const scheme of ["light", "dark"] as const) for (const role of THEME_ROLES) properties.push([`--${scheme}-${role}`, theme[scheme][role]]);
  for (const key of ["container", "control", "tag"] as const) properties.push([`--radius-${key}`, `${theme.radius[key]}px`]);
  const preset = SHADOW_PRESETS[theme.shadow];
  properties.push(["--shadow-overlay", preset.overlay], ["--overlay-backdrop", preset.backdrop]);
  return properties;
}

export function applyTheme(root: HTMLElement, theme: SolvedTheme): void {
  for (const [name, value] of themeProperties(theme)) root.style.setProperty(name, value);
}
