/**
 * cas-1380: live-region announcements. A region only speaks when its text
 * changes, so an identical result (the same refusal after Review grant
 * again) would be silent. With `repeat`, an unchanged text is cleared now
 * and set again on the next frame, so it is heard once more; a first or
 * changed text is set at once and heard exactly once.
 */
export interface AnnounceOptions {
  readonly repeat?: boolean;
}

export function announceTo(
  region: HTMLElement,
  text: string,
  options: AnnounceOptions = {},
  nextFrame: (run: () => void) => void = nextPaint,
): void {
  if (region.textContent !== text) {
    region.textContent = text;
    return;
  }
  if (!options.repeat || !text) return;
  region.textContent = "";
  // A newer announcement in the meantime wins.
  nextFrame(() => { if (region.textContent === "") region.textContent = text; });
}

function nextPaint(run: () => void): void {
  if (typeof requestAnimationFrame === "function") requestAnimationFrame(() => run());
  else setTimeout(run, 0);
}

/**
 * The modal dialog that makes the rest of the page inert, if one is open. A
 * message written anywhere else is not read while it is, and on a phone the
 * dialog covers it as well (cas-5e11). Every Commander dialog opens with
 * showModal, so an open dialog is a modal one.
 */
export function openModalDialog(doc: Document = document): HTMLDialogElement | undefined {
  return [...doc.querySelectorAll<HTMLDialogElement>("dialog[open]")].at(-1);
}

type Tone = "polite" | "assertive";

function announcerIn(host: HTMLElement, tone: Tone): HTMLElement | undefined {
  return [...host.children].find((child): child is HTMLElement => (child as HTMLElement).dataset?.announcer === tone);
}

/** Text waiting for a just-created region to be noticed; the newest call wins. */
const settling = new WeakMap<HTMLElement, string>();

/**
 * Commander's one announcer (cas-5e11). A polite region and an assertive one
 * persist in the open modal dialog, or in the page when none is open, and the
 * text only ever changes in them: a region is created empty and given its
 * first sentence a frame later, because a status node inserted with its text in
 * place is not reliably spoken. Only one tone holds text at a time, so the
 * same sentence can be heard again in either. An empty text clears.
 *
 * Failures are assertive; everything else is polite. Interstitial text such as
 * "Loading…" is not announced at all.
 */
export function announce(
  text: string,
  options: AnnounceOptions & { readonly assertive?: boolean } = {},
  nextFrame: (run: () => void) => void = nextPaint,
): void {
  const host: HTMLElement = openModalDialog() ?? document.body;
  const other = announcerIn(host, options.assertive ? "polite" : "assertive");
  if (other) { other.textContent = ""; settling.delete(other); }
  const existing = announcerIn(host, options.assertive ? "assertive" : "polite");
  if (!existing && !text) return;
  if (existing) {
    if (settling.has(existing)) settling.set(existing, text);
    else announceTo(existing, text, options, nextFrame);
    return;
  }
  const region = host.ownerDocument.createElement("div");
  region.className = "sr-only";
  region.dataset.announcer = options.assertive ? "assertive" : "polite";
  // The polite region is a bare aria-live: a role="status" here would also answer
  // every lookup for the toast it speaks for.
  if (options.assertive) region.setAttribute("role", "alert");
  else { region.setAttribute("aria-live", "polite"); region.setAttribute("aria-atomic", "true"); }
  host.append(region);
  settling.set(region, text);
  nextFrame(() => {
    const latest = settling.get(region);
    settling.delete(region);
    if (latest !== undefined) announceTo(region, latest, options, nextFrame);
  });
}
