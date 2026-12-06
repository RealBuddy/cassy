export interface ScrollRegionOptions {
  name?: string | (() => string);
  role?: string;
}

export interface ScrollRegion {
  refresh(): void;
  dispose(): void;
}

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
