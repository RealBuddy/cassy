// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";
import { announce, announceTo } from "./live-region";

/** Records every text the region holds, as a screen reader would hear it. */
function observed(region: HTMLElement): { heard: string[]; flush(): Promise<void> } {
  const heard: string[] = [];
  const observer = new MutationObserver(() => { if (region.textContent) heard.push(region.textContent); });
  observer.observe(region, { childList: true, characterData: true, subtree: true });
  return { heard, flush: () => new Promise((resolve) => setTimeout(resolve, 0)) };
}

describe("live-region announcements (cas-1380)", () => {
  it("announces a first result once and a repeated identical refusal again", async () => {
    const region = document.createElement("p");
    document.body.append(region);
    const frames: (() => void)[] = [];
    const nextFrame = (run: () => void) => { frames.push(run); };
    const { heard, flush } = observed(region);

    announceTo(region, "Enter the folder to grant.", { repeat: true }, nextFrame);
    await flush();
    expect(heard).toEqual(["Enter the folder to grant."]);
    expect(frames).toHaveLength(0);

    // The same refusal again: cleared now, set again on the next frame.
    announceTo(region, "Enter the folder to grant.", { repeat: true }, nextFrame);
    await flush();
    expect(region.textContent).toBe("");
    frames.splice(0).forEach((run) => run());
    await flush();
    expect(heard).toEqual(["Enter the folder to grant.", "Enter the folder to grant."]);
  });

  it("keeps the old no-repeat behaviour and never overwrites a newer announcement", async () => {
    const region = document.createElement("p");
    const frames: (() => void)[] = [];
    const nextFrame = (run: () => void) => { frames.push(run); };
    announceTo(region, "swift-lark-3 stopped.", {}, nextFrame);
    announceTo(region, "swift-lark-3 stopped.", {}, nextFrame);
    expect(frames).toHaveLength(0);
    expect(region.textContent).toBe("swift-lark-3 stopped.");

    announceTo(region, "swift-lark-3 stopped.", { repeat: true }, nextFrame);
    announceTo(region, "Write access granted.", {}, nextFrame);
    frames.splice(0).forEach((run) => run());
    expect(region.textContent).toBe("Write access granted.");
    // An empty text never schedules a repeat.
    announceTo(region, "", { repeat: true }, nextFrame);
    announceTo(region, "", { repeat: true }, nextFrame);
    expect(frames).toHaveLength(0);
  });
});

describe("announce: one announcer that works inside modal dialogs (cas-5e11)", () => {
  afterEach(() => { document.body.innerHTML = ""; vi.restoreAllMocks(); });
  const frames: (() => void)[] = [];
  const nextFrame = (run: () => void) => { frames.push(run); };
  const flush = () => frames.splice(0).forEach((run) => run());
  /** jsdom cannot match :modal; this is the dialog the browser would report. */
  function modalDialog(): HTMLDialogElement {
    const dialog = document.createElement("dialog");
    dialog.open = true;
    document.body.append(dialog);
    const all = document.querySelectorAll.bind(document);
    vi.spyOn(document, "querySelectorAll").mockImplementation(((selector: string) => selector === "dialog:modal" ? [dialog] : all(selector)) as unknown as typeof document.querySelectorAll);
    return dialog;
  }
  const region = (host: ParentNode, tone: string) => host.querySelector<HTMLElement>(`[data-announcer="${tone}"]`);

  it("says it inside the open dialog, in a region that exists empty before its first text", () => {
    const dialog = modalDialog();
    announce("Command copied", {}, nextFrame);
    const polite = region(dialog, "polite")!;
    expect(polite.getAttribute("role")).toBe("status");
    expect(polite.textContent).toBe("");
    announce("Copied twice", {}, nextFrame);
    flush();
    // The newest text wins, in the one region.
    expect(polite.textContent).toBe("Copied twice");
    expect(dialog.querySelectorAll("[data-announcer]")).toHaveLength(1);
  });

  it("speaks a failure assertively, once per tone, and says the same failure again", () => {
    const dialog = modalDialog();
    announce("Command copied", {}, nextFrame); flush();
    announce("Copy failed", { assertive: true, repeat: true }, nextFrame); flush();
    const alert = region(dialog, "assertive")!;
    expect(alert.getAttribute("role")).toBe("alert");
    expect(alert.textContent).toBe("Copy failed");
    expect(region(dialog, "polite")!.textContent).toBe("");

    announce("Copy failed", { assertive: true, repeat: true }, nextFrame);
    expect(alert.textContent).toBe("");
    flush();
    expect(alert.textContent).toBe("Copy failed");
  });

  it("uses the page when no modal dialog is open and creates nothing to clear", () => {
    announce("", {}, nextFrame);
    expect(region(document.body, "polite")).toBeNull();
    announce("Saved", {}, nextFrame); flush();
    expect(region(document.body, "polite")!.textContent).toBe("Saved");
    announce("", {}, nextFrame);
    expect(region(document.body, "polite")!.textContent).toBe("");
  });
});
