// @vitest-environment jsdom
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";
import { field } from "./field";

it("names the control with its label and describes it with a hint kept outside that name", () => {
  const { root, control } = field(document, { kind: "identifier", label: "Folder", name: "path", enter: "go", required: true, hint: "Outside the worktree." });
  const label = root.querySelector("label")!;
  const hint = root.querySelector(".field-hint")!;
  expect(label.htmlFor).toBe(control.id);
  expect(label.contains(hint)).toBe(false);
  expect(control.getAttribute("aria-describedby")).toBe(hint.id);
  expect([control.name, control.required]).toEqual(["path", true]);
});

it("lets a phone keyboard correct prose but never an exact value", () => {
  const hints = (kind: "identifier" | "prose") => {
    const { control } = field(document, { kind, label: "Value", name: "value", enter: "done" });
    return ["autocapitalize", "autocorrect", "spellcheck", "enterkeyhint"].map(name => control.getAttribute(name));
  };
  expect(hints("identifier")).toEqual(["none", "off", "false", "done"]);
  expect(hints("prose")).toEqual([null, null, null, "done"]);
});

it("shows a secret only while its reveal button is pressed", () => {
  const { root, control } = field(document, { kind: "secret", label: "Value", name: "value", enter: "done" });
  const reveal = root.querySelector<HTMLButtonElement>("button")!;
  expect([control.type, reveal.getAttribute("aria-pressed")]).toEqual(["password", "false"]);
  reveal.click();
  expect([control.type, reveal.getAttribute("aria-pressed")]).toEqual(["text", "true"]);
  reveal.click();
  expect(control.type).toBe("password");
});

// Ratchet: a control built outside field.ts can only be removed. What is left
// is choice rows (radios and checkboxes with their own row layout), the hidden
// file input, and the conversation list search on the project card.
const RAW_CONTROLS: Record<string, number> = { "composer-markup.ts": 1, "conversation-shell.ts": 1, "launch-session.ts": 6, "pair-dialog-markup.ts": 3 };

it("no file but field.ts gains a hand-built input, select or textarea", () => {
  const src = dirname(fileURLToPath(import.meta.url));
  for (const file of readdirSync(src, { recursive: true }) as string[]) {
    if (!/\.ts$/.test(file) || /\.(test|d)\.ts$/.test(file) || file === "field.ts") continue;
    const controls = readFileSync(join(src, file), "utf8").match(/<(?:input|select|textarea)\b|\b(?:createElement|el)\(["'](?:input|select|textarea)["']/g)?.length ?? 0;
    expect(controls, `${file} builds a control without field.ts`).toBeLessThanOrEqual(RAW_CONTROLS[file] ?? 0);
  }
});
