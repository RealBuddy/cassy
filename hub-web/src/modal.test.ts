// @vitest-environment jsdom
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { bindModal, closeModal, openModal } from "./modal";

// jsdom has no modal dialog: the stubs open and close it and fire `close` as a browser does.
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  HTMLDialogElement.prototype.close = function () { if (!this.open) return; this.open = false; this.dispatchEvent(new Event("close")); };
});
afterEach(() => { document.body.innerHTML = ""; });

function page(extra = "") {
  document.body.innerHTML = `<button id="opener">Open</button><button id="other">Other</button>${extra}
    <dialog id="modal" aria-labelledby="title"><div id="flow" tabindex="-1" autofocus><h2 id="title">Title</h2><button id="first">First</button><button id="second">Second</button></div></dialog>`;
  return {
    opener: document.getElementById("opener") as HTMLButtonElement,
    dialog: document.getElementById("modal") as HTMLDialogElement,
    first: document.getElementById("first") as HTMLButtonElement,
  };
}
const escape = (dialog: HTMLDialogElement) => dialog.dispatchEvent(new Event("cancel", { cancelable: true }));

describe("the shared modal path", () => {
  it("opens on a control rather than the autofocus container, and Escape returns focus to the opener", () => {
    const { opener, dialog, first } = page();
    opener.focus();
    openModal(dialog);
    expect(document.activeElement).toBe(first);
    escape(dialog);
    expect(dialog.open).toBe(false);
    expect(document.activeElement).toBe(opener);
  });

  it("finds a rebuilt opener by id, then by the fallback selector", () => {
    const { opener, dialog } = page();
    opener.focus();
    openModal(dialog, { fallbackOpener: "#other" });
    const rebuilt = opener.cloneNode(true) as HTMLButtonElement;
    opener.replaceWith(rebuilt);
    escape(dialog);
    expect(document.activeElement).toBe(rebuilt);

    const anonymous = document.createElement("button");
    document.body.append(anonymous); anonymous.focus();
    openModal(dialog, { fallbackOpener: "#other" });
    anonymous.remove();
    escape(dialog);
    expect(document.activeElement).toBe(document.getElementById("other"));
  });

  it("keeps a dialog open on a veto, and a rebuilt one inherits the opener it replaces", () => {
    const { opener, dialog } = page();
    let allow = false;
    bindModal(dialog, { beforeDismiss: () => allow });
    opener.focus();
    openModal(dialog);
    escape(dialog);
    expect(dialog.open).toBe(true);

    const rebuilt = document.createElement("dialog");
    rebuilt.innerHTML = '<button id="again">Again</button>';
    document.body.append(rebuilt);
    document.getElementById("other")!.focus();
    openModal(rebuilt, { replaces: dialog });
    allow = true;
    closeModal(dialog, { restoreFocus: false });
    escape(rebuilt);
    expect(document.activeElement).toBe(opener);
  });

  it("leaves focus to a hand-off that places it itself", () => {
    const { opener, dialog } = page();
    opener.focus();
    openModal(dialog);
    closeModal(dialog, { restoreFocus: false });
    document.getElementById("other")!.focus();
    expect(dialog.open).toBe(false);
    expect(document.activeElement).toBe(document.getElementById("other"));
  });

  it("takes a closing dialog out of the accessibility tree at once and puts it back on reopen", () => {
    const { opener, dialog } = page();
    opener.focus();
    openModal(dialog);
    expect(dialog.hasAttribute("aria-hidden") || dialog.hasAttribute("inert")).toBe(false);
    closeModal(dialog);
    expect(dialog.getAttribute("aria-hidden")).toBe("true");
    expect(dialog.hasAttribute("inert")).toBe(true);
    openModal(dialog);
    expect(dialog.hasAttribute("aria-hidden") || dialog.hasAttribute("inert")).toBe(false);
  });

  it.each([
    ["New session's footer", (buttons: string) => `<footer class="dialog-actions">${buttons}</footer>`],
    ["a worker's Stop confirmation", (buttons: string) => `<div class="fleet-ops-confirm"><p>Stop?</p><div class="fleet-ops-confirm-actions">${buttons}</div></div>`],
    ["the write-access confirmation", (buttons: string) => `<div class="fleet-ops-confirm write-grant-confirm" role="alertdialog"><p>Grant?</p>${buttons}</div>`],
  ])("moves between the usable buttons of %s with the arrow keys and leaves radios their own", (_name, row) => {
    document.body.innerHTML = `<dialog id="modal"><input type="radio" name="pick" id="pick">${row(`<button id="cancel">Cancel</button><button id="back" hidden>Back</button><button id="next">Next</button><button id="start" disabled>Start</button>`)}</dialog>`;
    const dialog = document.getElementById("modal") as HTMLDialogElement;
    const press = (key: string) => { const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }); document.activeElement!.dispatchEvent(event); return event.defaultPrevented; };
    openModal(dialog, { focus: "#cancel" });
    press("ArrowRight");
    expect(document.activeElement?.id).toBe("next");
    press("ArrowDown");
    expect(document.activeElement?.id).toBe("cancel");
    press("ArrowUp");
    expect(document.activeElement?.id).toBe("next");
    (document.getElementById("pick") as HTMLInputElement).focus();
    expect(press("ArrowDown")).toBe(false);
  });
});
