// @vitest-environment jsdom
import { afterEach, describe, expect, it } from "vitest";
import { bindTablist, markSelectedTab } from "./tabs";

function strip(activation: "automatic" | "manual", hideLast = false) {
  document.body.innerHTML = `<div role="tablist"><button role="tab" id="a" aria-selected="true">A</button><button role="tab" id="b" aria-selected="false" tabindex="-1">B</button><button role="tab" id="c" aria-selected="false" tabindex="-1"${hideLast ? " hidden" : ""}>C</button></div>`;
  const list = document.querySelector<HTMLElement>("[role=tablist]")!;
  const chosen: string[] = [];
  bindTablist(list, activation, (tab) => { chosen.push(tab.id); markSelectedTab(list, tab); });
  const press = (id: string, key: string) => {
    const tab = document.getElementById(id)!;
    tab.focus();
    const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
    tab.dispatchEvent(event);
    return event;
  };
  return { list, chosen, press };
}

afterEach(() => { document.body.innerHTML = ""; });

describe("one tablist", () => {
  it("manual: arrows, Home and End move focus and never select; a click selects", () => {
    const { chosen, press } = strip("manual");
    expect(press("a", "ArrowRight").defaultPrevented).toBe(true);
    expect(document.activeElement?.id).toBe("b");
    press("b", "End"); expect(document.activeElement?.id).toBe("c");
    press("c", "ArrowRight"); expect(document.activeElement?.id).toBe("a");
    press("a", "ArrowLeft"); expect(document.activeElement?.id).toBe("c");
    press("c", "Home"); expect(document.activeElement?.id).toBe("a");
    expect(chosen).toEqual([]);
    expect(document.getElementById("a")!.getAttribute("aria-selected")).toBe("true");
    document.getElementById("b")!.click();
    expect(chosen).toEqual(["b"]);
    expect(document.activeElement?.id).toBe("b");
  });

  it("automatic: focus arriving on another tab selects it", () => {
    const { chosen, press } = strip("automatic");
    press("a", "ArrowRight");
    press("b", "End");
    expect(chosen).toEqual(["b", "c"]);
    const { chosen: again, press: pressAgain } = strip("automatic");
    pressAgain("a", "Home");
    expect(again).toEqual([]);
  });

  it("skips hidden tabs and leaves modified keys to the browser", () => {
    const { press, chosen } = strip("manual", true);
    press("b", "ArrowRight"); expect(document.activeElement?.id).toBe("a");
    const event = new KeyboardEvent("keydown", { key: "ArrowRight", altKey: true, bubbles: true, cancelable: true });
    document.getElementById("a")!.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(false);
    expect(chosen).toEqual([]);
  });

  it("markSelectedTab leaves exactly one tab stop", () => {
    const { list } = strip("manual");
    markSelectedTab(list, document.getElementById("c")!);
    expect([...list.children].map((tab) => [tab.getAttribute("aria-selected"), (tab as HTMLElement).tabIndex])).toEqual([["false", -1], ["false", -1], ["true", 0]]);
  });
});
