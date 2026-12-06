import { expect, it } from "vitest";
import { parseSolvedTheme, SHADOW_PRESETS, THEME_ROLES, themeProperties } from "./theme-apply";

const roles = (hex: string) => Object.fromEntries(THEME_ROLES.map((role) => [role, hex]));
const solved = () => ({ solver: 1, name: "Forest night", light: roles("#E5E9EF"), dark: roles("#161A20"), radius: { container: 14, control: 8, tag: 4 }, shadow: "soft" });

it("writes only allow-listed names, from a theme whose shape it has checked", () => {
  const names = themeProperties(parseSolvedTheme(solved())).map(([name]) => name);
  const allowed = [
    ...["light", "dark"].flatMap((scheme) => THEME_ROLES.map((role) => `--${scheme}-${role}`)),
    "--radius-container", "--radius-control", "--radius-tag", "--shadow-overlay", "--overlay-backdrop",
  ];
  expect(names.toSorted()).toEqual(allowed.toSorted());
  const values = new Map(themeProperties(parseSolvedTheme(solved())));
  expect(values.get("--radius-control")).toBe("8px");
  expect(values.get("--shadow-overlay")).toBe(SHADOW_PRESETS.soft.overlay);
});

it("refuses a value that is not hex, a whole px or a preset", () => {
  const bad = (change: (theme: ReturnType<typeof solved>) => void) => { const theme = solved(); change(theme); return () => parseSolvedTheme(theme); };
  expect(bad((theme) => { theme.light.link = "red; background: url(x)"; })).toThrow("theme.light.link");
  expect(bad((theme) => { delete (theme.dark as Record<string, string>)["on-you"]; })).toThrow("theme.dark.on-you");
  expect(bad((theme) => { theme.radius.tag = 4.5; })).toThrow("theme.radius.tag");
  expect(bad((theme) => { theme.shadow = "glow"; })).toThrow("theme.shadow");
});
