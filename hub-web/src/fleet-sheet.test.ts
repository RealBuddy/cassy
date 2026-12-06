// @vitest-environment jsdom
import { beforeAll, expect, it, vi } from "vitest";
import { presentFleetSheet } from "./fleet-sheet";

// jsdom has no modal dialog: the stubs open and close it and fire `close` as a browser does.
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { if (!this.open) return; this.open = false; this.dispatchEvent(new Event("close")); };
});

function present(content: string) {
  document.body.innerHTML = `<div id="rail">${content}</div>`;
  const dismiss = vi.fn();
  presentFleetSheet(document.getElementById("rail")!, dismiss);
  return { dialog: document.querySelector("dialog")!, dismiss };
}

it("leaves a phone fleet sheet through the shared close, then hands the panel state back once", () => {
  const ways: Array<[string, (dialog: HTMLDialogElement) => void]> = [
    ["close button", (dialog) => dialog.querySelector<HTMLButtonElement>(".fleet-sheet-close")!.click()],
    ["cancel", (dialog) => { dialog.dispatchEvent(new Event("cancel", { cancelable: true })); }],
    ["Escape in a menu", (dialog) => { dialog.querySelector("button")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); }],
  ];
  for (const [way, leave] of ways) {
    const { dialog, dismiss } = present('<div class="fleet-ops-menu"><button type="button">Stop</button></div>');
    expect(dialog.open, way).toBe(true);
    leave(dialog);
    expect(dialog.open, way).toBe(false);
    expect(dismiss, way).toHaveBeenCalledTimes(1);
  }
});
