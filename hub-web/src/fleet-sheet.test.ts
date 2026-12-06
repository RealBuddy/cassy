// @vitest-environment jsdom
import { beforeAll, expect, it, vi } from "vitest";
import { presentFleetSheet } from "./fleet-sheet";
import { closeModal } from "./modal";

// jsdom has no modal dialog: the stubs open and close it and fire `close` as a browser does.
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { if (!this.open) return; this.open = false; this.dispatchEvent(new Event("close")); };
});

function present(content = '<div class="fleet-ops-menu"><button type="button">Stop</button></div>') {
  document.body.innerHTML = `<div id="rail"><button type="button" data-fleet-focus="agent:otter:trigger">⋯</button>${content}</div>`;
  const focusAtLeave: Array<Element | null> = [];
  const leave = vi.fn(() => { focusAtLeave.push(document.activeElement); });
  presentFleetSheet(document.getElementById("rail")!, { leave, returnTo: "agent:otter:trigger" });
  return { dialog: document.querySelector("dialog")!, leave, focusAtLeave, trigger: document.querySelector<HTMLElement>("[data-fleet-focus]")! };
}

it("leaves a phone fleet sheet through the shared close: focus is back on its opener, then the panel state resets once", () => {
  const ways: Array<[string, (dialog: HTMLDialogElement) => void]> = [
    ["close button", (dialog) => dialog.querySelector<HTMLButtonElement>(".fleet-sheet-close")!.click()],
    ["Escape", (dialog) => { dialog.dispatchEvent(new Event("cancel", { cancelable: true })); }],
    ["Escape in a search field", (dialog) => { dialog.querySelector("input")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); }],
  ];
  for (const [way, leaveBy] of ways) {
    const { dialog, leave, focusAtLeave, trigger } = present('<div class="fleet-ops-picker"><input type="search" value="absent"></div>');
    expect(dialog.open, way).toBe(true);
    leaveBy(dialog);
    expect(dialog.open, way).toBe(false);
    expect(leave, way).toHaveBeenCalledTimes(1);
    expect(focusAtLeave, way).toEqual([trigger]);
  }
});

it("rebuilding a sheet in place closes it without resetting the panel state", () => {
  const { dialog, leave } = present();
  closeModal(dialog, { restoreFocus: false });
  expect(dialog.open).toBe(false);
  expect(leave).not.toHaveBeenCalled();
});

it("titles a confirmation sheet by its question, as a heading", () => {
  const { dialog } = present('<div class="fleet-ops-confirm" role="group" aria-label="Stop otter?"><p class="fleet-ops-question">Stop otter?</p><button type="button">Stop</button></div>');
  const title = document.getElementById(dialog.getAttribute("aria-labelledby")!)!;
  expect(title.tagName).toBe("H2");
  expect(title.textContent).toBe("Stop otter?");
});
