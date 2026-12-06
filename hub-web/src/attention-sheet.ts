/**
 * The phone Attention and Tasks sheet (cas-a5c6, cas-9169). On a phone the
 * conversation's context rail is laid over the thread as a sheet that shows
 * Attention (cas-5c22) or Tasks & progress. The sheet is one native modal
 * dialog opened through modal.ts: the page behind it is inert, Tab stays in it,
 * Escape closes it and focus goes back to what opened it.
 *
 * The rail is rebuilt with every shell redraw, and a dialog rebuilt with it
 * would close under the reader. So the dialog is a host that outlives every
 * redraw, and the rail is seated in it while the sheet is open and put back
 * in the shell when it closes. A redraw seats the new rail in place of the old
 * one and leaves the dialog open.
 */

import { attentionControlKey } from "./attention-view";

export type SheetSection = "attention" | "progress";

const HOST_ID = "context-sheet";
const SEATED = ":scope > .conversation-context";
const NAME: Record<SheetSection, string> = { attention: "Attention for this session", progress: "Tasks & progress" };
const LABEL_RAIL = "Conversation context";
const FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), summary, [tabindex]:not([tabindex="-1"])';

/** The sheet's dialog, once it has been created. */
export function sheetHost(doc: Document): HTMLDialogElement | null {
  return doc.getElementById(HOST_ID) as HTMLDialogElement | null;
}

/**
 * The sheet's dialog, laid before `before` (the app), once. It sits ahead of the
 * app so the last open dialog in tree order is still the palette or the pairing
 * dialog when one is opened over the sheet.
 */
export function createSheetHost(before: Element): HTMLDialogElement {
  const host = before.ownerDocument.createElement("dialog");
  host.id = HOST_ID; host.className = "context-sheet";
  before.before(host);
  return host;
}

/** The rail the sheet holds, if it holds one. */
export function seatedRail(host: HTMLElement): HTMLElement | null {
  return host.querySelector<HTMLElement>(SEATED);
}

/**
 * Hold `rail` in the sheet under this section's name. The rail's own landmark
 * steps aside: the dialog is the name, announced once. Safe to repeat.
 */
export function seatRail(host: HTMLElement, rail: HTMLElement, section: SheetSection): void {
  host.dataset.section = section;
  host.setAttribute("aria-label", NAME[section]);
  // cas-d043 G01: whose tasks, as its description, so its name stays "Tasks & progress".
  const where = rail.querySelector<HTMLElement>(".context-sheet-where");
  if (section === "progress" && where?.id) host.setAttribute("aria-describedby", where.id); else host.removeAttribute("aria-describedby");
  rail.setAttribute("role", "none");
  rail.removeAttribute("aria-label");
  const prior = seatedRail(host);
  if (prior && prior !== rail) prior.replaceWith(rail);
  else if (!prior) host.prepend(rail);
}

/** Put the rail back beside the thread as the plain rail it is on a desktop. */
export function returnRail(host: HTMLElement, shell: Element | null): void {
  const rail = seatedRail(host);
  if (!rail) return;
  rail.removeAttribute("role");
  rail.setAttribute("aria-label", LABEL_RAIL);
  if (shell) shell.insertBefore(rail, shell.querySelector(":scope > .context-resize"));
  else rail.remove();
}

/** A modal over the sheet (the command palette): it owns focus until it closes. */
export function modalAbove(host: HTMLElement): boolean {
  return [...host.ownerDocument.querySelectorAll("dialog[open]")].some((dialog) => dialog !== host && !host.contains(dialog));
}

/** Rendered, so focusable: the sheet hides its other sections with CSS. */
const rendered = (node: HTMLElement): boolean => node.getClientRects().length > 0;

/**
 * A sheet control's identity that survives a redraw (cas-a5c6 QA rounds 2
 * and 3): the Attention panel's own key (the notice or group it belongs to,
 * and its role) for panel controls, and the sheet's own controls by kind.
 * Never a position among look-alikes: when a new notice arrived above, an
 * index moved focus to the new notice's Dismiss.
 */
export function focusKey(node: HTMLElement): string {
  return attentionControlKey(node) ?? (node.dataset.fleetFocus === undefined ? `sheet|${node.tagName}.${node.classList[0] ?? ""}` : `fleet|${node.dataset.fleetFocus}`);
}

/**
 * The control in the (redrawn) sheet with this key, if it is still a stop and
 * the only one with that key; otherwise nothing. A key several controls share
 * (one row's Actions among many) does not say which one the operator was on.
 */
export function findByFocusKey(sheet: HTMLElement, key: string, visible: (node: HTMLElement) => boolean = rendered): HTMLElement | undefined {
  const same = [...sheet.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((node) => focusKey(node) === key && visible(node));
  return same.length === 1 ? same[0] : undefined;
}
