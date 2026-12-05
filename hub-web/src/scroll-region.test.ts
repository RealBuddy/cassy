// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";
import { createCodeFrame } from "./code-frame";
import { ConversationHistory } from "./conversation-history";
import { ConversationView } from "./conversation-view";
import { scrollRegion } from "./scroll-region";
import { workEventsPage } from "./work-events";
import { renderWork } from "./work-rows-view";

/** jsdom performs no layout, so how far a box overflows is stated explicitly. */
function overflow(box: HTMLElement, pixels: { x?: number; y?: number }): void {
  const sizes = { scrollWidth: 100 + (pixels.x ?? 0), clientWidth: 100, scrollHeight: 100 + (pixels.y ?? 0), clientHeight: 100 };
  for (const [name, value] of Object.entries(sizes)) Object.defineProperty(box, name, { configurable: true, value });
}

const frame = () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));

afterEach(() => vi.restoreAllMocks());

describe("scrollRegion", () => {
  it("is a named Tab stop only while the content overflows", () => {
    const box = document.createElement("div");
    const region = scrollRegion(box, { role: "region", name: "Build log" });
    expect(box.getAttribute("tabindex")).toBe("-1");
    expect(box.hasAttribute("role") || box.hasAttribute("aria-label")).toBe(false);

    overflow(box, { y: 40 });
    region.refresh();
    expect([box.getAttribute("tabindex"), box.getAttribute("role"), box.getAttribute("aria-label")]).toEqual(["0", "region", "Build log"]);

    // Sub-pixel layout rounds the sizes a pixel apart without anything to scroll.
    overflow(box, { x: 1 });
    region.refresh();
    expect([box.getAttribute("tabindex"), box.hasAttribute("role"), box.hasAttribute("aria-label")]).toEqual(["-1", false, false]);
  });

  it("leaves a role and name the box already has to its owner", () => {
    const log = document.createElement("div");
    log.setAttribute("role", "log");
    log.setAttribute("aria-label", "Raw output");
    overflow(log, { y: 40 });
    scrollRegion(log);
    expect([log.getAttribute("role"), log.getAttribute("aria-label"), log.getAttribute("tabindex")]).toEqual(["log", "Raw output", "0"]);
  });

  it("measures again when content grows inside a box that keeps its size", async () => {
    const box = document.createElement("div");
    document.body.append(box);
    scrollRegion(box, { role: "region", name: "Diagram" });
    overflow(box, { x: 400 });
    box.append(document.createElement("p"));
    await new Promise((resolve) => setTimeout(resolve));
    await frame();
    expect(box.getAttribute("tabindex")).toBe("0");
    box.remove();
  });
});

describe("the reader's scrolling boxes", () => {
  it("name themselves as Tab stops only while they scroll", () => {
    const history = new ConversationHistory();
    const thread = new ConversationView(document, history, "sup");
    const code = createCodeFrame(document, { source: "const answer = 42;", filename: "answer.ts" });
    const detail = { state: "ready" as const, text: "ok", truncated: false };
    const context = { detail: () => detail, requestDetail: vi.fn(), isOpen: () => true, setOpen: vi.fn() };
    const events = workEventsPage({ request_id: "x", events: [
      { id: "run", kind: "tool", session: "s", at: "2026-10-27T12:00:01Z", label: "npm test", has_detail: true },
    ] })!.events;
    const node = document.createElement("div");
    document.body.append(thread.element, code.frame, node);
    renderWork(node, { type: "work", key: "work:run", events }, context, "sup");
    const boxes = [thread.element, code.content, code.pre, node.querySelector<HTMLElement>(".work-detail")!];

    expect(boxes.map((box) => box.getAttribute("tabindex"))).toEqual(["-1", "-1", "-1", "-1"]);
    expect(boxes.some((box) => box.hasAttribute("role") || box.hasAttribute("aria-label"))).toBe(false);

    vi.spyOn(Element.prototype, "scrollHeight", "get").mockReturnValue(500);
    for (const box of boxes) box.append(document.createTextNode(""));
    return new Promise<void>((resolve) => setTimeout(resolve)).then(frame).then(() => {
      expect(boxes.map((box) => [box.getAttribute("tabindex"), box.getAttribute("role")])).toEqual(Array(4).fill(["0", "region"]));
      expect(boxes.map((box) => box.getAttribute("aria-label"))).toEqual([
        "Conversation with sup", "answer.ts", "answer.ts source", "Detail of npm test",
      ]);
      thread.dispose();
    });
  });
});
