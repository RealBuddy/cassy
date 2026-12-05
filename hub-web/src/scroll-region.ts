/**
 * One rule for every box that scrolls (cas-a595). A box is a Tab stop only while
 * its content overflows, and then it carries a role and a name so a screen
 * reader says what the stop is. A box that fits stays out of the Tab order but
 * keeps tabindex -1, so a repaint can still restore focus to it.
 */
export interface ScrollRegionOptions {
  /** Announced while the box scrolls; omit when something else already names it. */
  name?: string | (() => string);
  /** Role while the box scrolls; omit to keep the role the box already has. */
  role?: string;
}

export interface ScrollRegion {
  /** Measure now. The observers call it when the box or its content changes. */
  refresh(): void;
  dispose(): void;
}

/** Sub-pixel layout rounds scroll and client sizes up to a pixel apart. */
const SLACK = 1;

function setAttribute(box: HTMLElement, name: string, value: string | null): void {
  if (box.getAttribute(name) === value) return;
  if (value === null) box.removeAttribute(name);
  else box.setAttribute(name, value);
}

export function scrollRegion(box: HTMLElement, options: ScrollRegionOptions = {}): ScrollRegion {
  const view = box.ownerDocument.defaultView;
  let frame: number | undefined;
  const refresh = (): void => {
    const scrolls = box.scrollWidth - box.clientWidth > SLACK || box.scrollHeight - box.clientHeight > SLACK;
    setAttribute(box, "tabindex", scrolls ? "0" : "-1");
    if (options.role !== undefined) setAttribute(box, "role", scrolls ? options.role : null);
    if (options.name !== undefined) {
      setAttribute(box, "aria-label", scrolls ? (typeof options.name === "function" ? options.name() : options.name) : null);
    }
  };
  // Content can outgrow a box whose own size never changes, so the box and its
  // content are both watched; content changes coalesce to one check per frame.
  const schedule = (): void => {
    if (frame !== undefined) return;
    if (!view || typeof view.requestAnimationFrame !== "function") { refresh(); return; }
    frame = view.requestAnimationFrame(() => { frame = undefined; refresh(); });
  };
  const resize = view && typeof view.ResizeObserver === "function" ? new view.ResizeObserver(refresh) : undefined;
  resize?.observe(box);
  const mutations = view && typeof view.MutationObserver === "function" ? new view.MutationObserver(schedule) : undefined;
  mutations?.observe(box, { childList: true, subtree: true, characterData: true });
  refresh();
  return {
    refresh,
    dispose(): void {
      resize?.disconnect();
      mutations?.disconnect();
      if (frame !== undefined) view?.cancelAnimationFrame(frame);
      frame = undefined;
    },
  };
}
