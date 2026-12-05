/**
 * The one tablist behaviour in Commander (cas-7cae). Every `role="tablist"`
 * binds here: arrows, Home and End move focus (arrows wrap), and a click,
 * Enter or Space on a tab selects it. Enter and Space are the button's own
 * click, so nothing here listens for them.
 *
 * - `automatic`: focus arriving on a tab also selects it. For tabs that only
 *   show a panel that is already in the page.
 * - `manual`: moving focus selects nothing. For tabs whose selection does work
 *   (a fetch, a cleared choice), so a key press cannot trigger it by passing.
 *
 * The selected look is one CSS rule on `[role="tablist"] [role="tab"]`
 * (styles.css), keyed on the role so a new tablist gets it without a class.
 */
export type TabActivation = "automatic" | "manual";

const MOVES = new Set(["ArrowLeft", "ArrowRight", "Home", "End"]);

/** Bind a tablist. Rebinding the same element replaces the earlier handlers. */
export function bindTablist(list: HTMLElement, activation: TabActivation, select: (tab: HTMLElement) => void): void {
  list.onclick = (event) => {
    const tab = (event.target as Element).closest<HTMLElement>('[role="tab"]');
    if (!tab || !list.contains(tab)) return;
    tab.focus();
    select(tab);
  };
  list.onkeydown = (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey || !MOVES.has(event.key)) return;
    const current = (event.target as Element).closest<HTMLElement>('[role="tab"]');
    const tabs = [...list.querySelectorAll<HTMLElement>('[role="tab"]:not([hidden])')];
    const from = current ? tabs.indexOf(current) : -1;
    if (from < 0) return;
    const to = event.key === "Home" ? 0 : event.key === "End" ? tabs.length - 1 : (from + (event.key === "ArrowRight" ? 1 : tabs.length - 1)) % tabs.length;
    const next = tabs[to]!;
    event.preventDefault();
    next.focus();
    if (activation === "automatic" && next !== current) select(next);
  };
}

/** Mark one tab selected: `aria-selected`, and the only tab stop (roving tabindex). */
export function markSelectedTab(list: HTMLElement, selected: HTMLElement): void {
  for (const tab of list.querySelectorAll<HTMLElement>('[role="tab"]')) {
    const on = tab === selected;
    tab.setAttribute("aria-selected", String(on));
    tab.tabIndex = on ? 0 : -1;
  }
}
