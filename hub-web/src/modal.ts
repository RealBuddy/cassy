/**
 * cas-eb70: the one open and close path for every native modal dialog.
 *
 * A dialog opens with focus on a control (never a container), closes with focus
 * back on whatever opened it, leaves by one cancel path (Escape, its close
 * button, a veto in `beforeDismiss`). The arrow keys move between the
 * buttons of its action row, or of an inline confirmation's, as Tab does. Its
 * entry and exit transitions are declared once for every `dialog` in
 * `styles.css`. Callers never focus, trap Tab or restore focus themselves.
 */

export interface OpenModalOptions {
  /** The control that opened it. Defaults to the focused element. */
  readonly opener?: Element | null;
  /** Selector of a control to return to when the opener is gone or not shown. */
  readonly fallbackOpener?: string;
  /** What takes focus first; defaults to `[autofocus]`, then the first control. */
  readonly focus?: HTMLElement | string | null;
  /** The dialog this one is rebuilt in place of: it inherits that dialog's opener. */
  readonly replaces?: HTMLDialogElement | null;
}

export interface CloseModalOptions {
  /** Return focus to the opener. A hand-off that places focus itself passes false. */
  readonly restoreFocus?: boolean;
}

export interface BindModalOptions {
  /** Runs before every dismissal; `false` keeps the dialog open. */
  readonly beforeDismiss?: () => boolean | void;
  /** Runs once after a dismissal has closed the dialog; a close that is not a dismissal skips it. */
  readonly afterDismiss?: () => void;
  /** Escape in a search field dismisses the dialog; the browser would only clear the field. */
  readonly escapeFromSearch?: boolean;
}

interface ModalState {
  opener?: { readonly element: Element; readonly id: string };
  fallbackOpener?: string;
  beforeDismiss?: () => boolean | void;
  afterDismiss?: () => void;
  escapeFromSearch?: boolean;
  skipRestore: boolean;
  bound: boolean;
}

const states = new WeakMap<HTMLDialogElement, ModalState>();

const ACTIONS = ".dialog-actions, .supervisor-command-actions, .fleet-ops-confirm-actions, .write-grant-confirm, .write-grant-actions";
const ARROW_STEP: Readonly<Record<string, number>> = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 };

const CONTROL = 'button, a[href], input:not([type="hidden"]), select, textarea, summary, [tabindex]:not([tabindex="-1"])';

/** Delegated from the document, so inline confirmations (the desktop fleet rail) move as dialogs do. */
function moveInActionRow(event: KeyboardEvent): void {
  const step = ARROW_STEP[event.key];
  if (!step || event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const from = event.target;
  if (!(from instanceof HTMLButtonElement) || !from.parentElement?.matches(ACTIONS)) return;
  const buttons = [...from.parentElement.children].filter((node): node is HTMLButtonElement => node instanceof HTMLButtonElement && usable(node));
  const at = buttons.indexOf(from);
  if (at < 0 || buttons.length < 2) return;
  event.preventDefault();
  buttons[(at + step + buttons.length) % buttons.length]!.focus();
}

if (typeof document !== "undefined") document.addEventListener("keydown", moveInActionRow);

function stateOf(dialog: HTMLDialogElement): ModalState {
  let state = states.get(dialog);
  if (!state) {
    state = { skipRestore: false, bound: false };
    states.set(dialog, state);
  }
  return state;
}

function bind(dialog: HTMLDialogElement, state: ModalState): void {
  if (state.bound) return;
  state.bound = true;
  // Escape, the one cancel path: the dialog leaves through dismissModal so a
  // veto and the exit transition apply to it as to a close button.
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    dismissModal(dialog);
  });
  dialog.addEventListener("keydown", (event) => {
    if (!state.escapeFromSearch || event.key !== "Escape" || event.defaultPrevented) return;
    if (!(event.target instanceof HTMLInputElement) || event.target.type !== "search") return;
    event.preventDefault();
    dismissModal(dialog);
  });
  dialog.addEventListener("close", () => {
    const skip = state.skipRestore;
    state.skipRestore = false;
    if (!skip) restoreOpenerFocus(dialog, state);
  });
}

/** Attach the cancel and close handling, with an optional veto, without opening. Safe to repeat. */
export function bindModal(dialog: HTMLDialogElement, options: BindModalOptions = {}): void {
  const state = stateOf(dialog);
  if ("beforeDismiss" in options) state.beforeDismiss = options.beforeDismiss;
  if ("afterDismiss" in options) state.afterDismiss = options.afterDismiss;
  if ("escapeFromSearch" in options) state.escapeFromSearch = options.escapeFromSearch;
  bind(dialog, state);
}

function usable(element: Element): element is HTMLElement {
  return element instanceof HTMLElement && !element.matches(":disabled") && !element.closest("[hidden], [inert]");
}

function isControl(element: Element | null): boolean {
  return !!element && element.matches(CONTROL) && usable(element);
}

function firstControl(dialog: HTMLDialogElement): HTMLElement | undefined {
  const controls = [...dialog.querySelectorAll<HTMLElement>(CONTROL)].filter(usable);
  return controls.find((control) => control.hasAttribute("autofocus")) ?? controls[0];
}

function focusTarget(dialog: HTMLDialogElement, focus: OpenModalOptions["focus"]): HTMLElement | undefined {
  const target = typeof focus === "string" ? dialog.querySelector<HTMLElement>(focus) : focus;
  return target && dialog.contains(target) && usable(target) ? target : undefined;
}

/** Open `dialog` modally with focus on a control. A dialog that is already open stays as it is. */
export function openModal(dialog: HTMLDialogElement, options: OpenModalOptions = {}): void {
  if (dialog.open) return;
  const state = stateOf(dialog);
  const prior = options.replaces ? states.get(options.replaces) : undefined;
  if (prior && options.opener === undefined) state.opener = prior.opener;
  else {
    const from = options.opener === undefined ? document.activeElement : options.opener;
    if (from && from !== document.body && !dialog.contains(from)) state.opener = { element: from, id: from.id };
    else delete state.opener;
  }
  state.fallbackOpener = options.fallbackOpener ?? prior?.fallbackOpener;
  bind(dialog, state);
  dialog.removeAttribute("aria-hidden"); dialog.toggleAttribute("inert", false);
  dialog.showModal();
  // The browser focuses an `[autofocus]` container or the dialog itself as
  // readily as a control; a control is what the keyboard user needs.
  const target = focusTarget(dialog, options.focus);
  if (target) target.focus();
  else if (!isControl(document.activeElement) || !dialog.contains(document.activeElement)) firstControl(dialog)?.focus();
}

/** Leave through the dialog's veto, then close. The one call behind every close button and Escape. */
export function dismissModal(dialog: HTMLDialogElement): void {
  const state = states.get(dialog);
  if (state?.beforeDismiss?.() === false) return;
  const wasOpen = dialog.open;
  closeModal(dialog);
  if (wasOpen) state?.afterDismiss?.();
}

/**
 * Close `dialog` at once, so the page is usable the moment this returns, and
 * put focus back on the opener. The exit fade is the stylesheet's: an engine
 * that keeps a closed dialog in the top layer while it fades plays it, any
 * other simply closes. A fading dialog is still rendered, so it leaves the
 * accessibility tree and interaction now: the next dialog is the only one.
 */
export function closeModal(dialog: HTMLDialogElement, options: CloseModalOptions = {}): void {
  if (!dialog.open) return;
  const state = stateOf(dialog);
  const restore = options.restoreFocus !== false;
  if (!restore) state.skipRestore = true;
  dialog.close();
  if (restore) restoreOpenerFocus(dialog, state);
  dialog.setAttribute("aria-hidden", "true"); dialog.toggleAttribute("inert", true);
}

function restoreOpenerFocus(dialog: HTMLDialogElement, state: ModalState): void {
  const active = document.activeElement;
  // The browser already returned focus to a control that is still there, or a
  // hand-off placed it elsewhere.
  if (active && active !== document.body && active.isConnected && !dialog.contains(active)) return;
  const byId = state.opener?.id ? document.getElementById(state.opener.id) : null;
  const fallback = state.fallbackOpener ? document.querySelector(state.fallbackOpener) : null;
  const candidates = [state.opener?.element, byId, fallback];
  for (const candidate of candidates) {
    if (!(candidate instanceof HTMLElement) || !candidate.isConnected) continue;
    candidate.focus();
    if (document.activeElement === candidate) return;
  }
}
