import { accountTime } from "./accounts-model";
import { colourway as BUILT_IN } from "../design-tokens.json";
import "./appearance-panel.css";
import { html, setHtml, type SafeHtml } from "./html";
import { dismissModal, openModal } from "./modal";
import { colourwayPreference, COLOURWAYS, setScheme, schemePreference, type Colourway, type SchemePreference } from "./scheme";
import { customActive } from "./theme-paint";
import { choiceName, instant, type AppliedTheme, type Choice, type ThemeController } from "./theme";

/** Everything the sheet needs from the theme controller; fixtures pass a still one. */
export type AppearanceSource = Pick<ThemeController, "snapshot" | "onChange" | "chooseColourway" | "restoreDefault" | "applyHistory" | "revertPrevious" | "setMoodThemes" | "handBack">;

const SCHEMES: ReadonlyArray<readonly [SchemePreference, string]> = [["system", "System"], ["light", "Light"], ["dark", "Dark"]];
const CHIP_ROLES = ["canvas", "surface", "ink", "action", "link"] as const;
const INTENT_WORD = { manual: "manual", requested: "requested", mood: "mood" } as const;

/** Who put a look there, always in words; the operator's own choice reads "you". */
export const authorLabel = (applied: AppliedTheme): string => applied.author.name === "operator" ? "you" : applied.author.name;

/** "Forest night · agile-hawk-33 · mood": the verdict line and the header chip say the same thing. */
export const themeVerdict = (applied: AppliedTheme | undefined): string =>
  applied ? `${choiceName(applied.choice)} · ${authorLabel(applied)} · ${INTENT_WORD[applied.intent]}` : `${COLOURWAYS[0].name} · default`;

function chipColours(choice: Choice, scheme: "light" | "dark"): string[] {
  if ("custom" in choice) return CHIP_ROLES.map(role => choice.custom[scheme][role]);
  return CHIP_ROLES.map(role => BUILT_IN[choice.colourway][scheme][role].$value);
}

/** The Appearance sheet: the one place a theme is both named and shown. Lazy, body-mounted, renders from the controller. */
export class AppearanceSheet {
  private dialog?: HTMLDialogElement;
  private release?: () => void;
  constructor(private readonly source: AppearanceSource, private readonly doc: Document = document) {}

  open(): void {
    const dialog = this.ensureDialog();
    this.render();
    // A repaint from another browser, or another machine, updates the open sheet in place.
    this.release?.();
    this.release = this.source.onChange(() => { if (dialog.open) this.render(); });
    openModal(dialog, { fallbackOpener: "#command-palette-toggle" });
  }

  private ensureDialog(): HTMLDialogElement {
    if (this.dialog?.isConnected) return this.dialog;
    const dialog = this.doc.createElement("dialog");
    dialog.className = "appearance-sheet";
    dialog.setAttribute("aria-labelledby", "appearance-title");
    dialog.addEventListener("click", event => this.click(event));
    dialog.addEventListener("change", event => this.change(event));
    dialog.addEventListener("close", () => { this.release?.(); this.release = undefined; });
    this.doc.body.append(dialog);
    this.dialog = dialog;
    return dialog;
  }

  private click(event: Event): void {
    const button = (event.target as Element).closest<HTMLButtonElement>("button[data-act]");
    if (!button || button.disabled) return;
    const act = button.dataset.act;
    if (act === "close") dismissModal(this.dialog!);
    else if (act === "revert") void this.source.revertPrevious();
    else if (act === "default") void this.source.restoreDefault();
    else if (act === "hand-back") void this.source.handBack();
    else if (act === "apply" && button.dataset.id) void this.source.applyHistory(button.dataset.id);
  }

  private change(event: Event): void {
    const input = event.target as HTMLInputElement;
    if (input.name === "appearance-scheme") { setScheme(input.value as SchemePreference); this.render(); }
    else if (input.name === "appearance-colour") void this.source.chooseColourway(input.value as Colourway);
    else if (input.name === "appearance-mood") void this.source.setMoodThemes(input.checked);
  }

  /** Rebuild in place and put focus back on the same control. */
  private render(): void {
    const dialog = this.dialog!;
    const focused = (this.doc.activeElement as HTMLElement | null)?.dataset?.focus;
    const snapshot = this.source.snapshot();
    const scheme = this.doc.documentElement.dataset.scheme === "dark" ? "dark" : "light";
    const schemeChoice = schemePreference(), colour = customActive() ? undefined : colourwayPreference();
    const reachable = snapshot.hubs > 0;
    const reason = !reachable ? "No machine is reachable." : !snapshot.canRevert ? "Nothing to go back to." : "";
    const entry = (item: AppliedTheme): SafeHtml => {
      const now = snapshot.look?.id === item.id;
      return html`<li class="appearance-entry" data-testid="appearance-entry"${now ? html` aria-current="true"` : ""}>
        <span class="appearance-chips" aria-hidden="true">${chipColours(item.choice, scheme).map((hex, at) => html`<span class="appearance-chip" data-chip="${hex}" data-role="${CHIP_ROLES[at]}"></span>`)}</span>
        <span class="appearance-entry-text"><strong>${choiceName(item.choice)}</strong><span>${authorLabel(item)} · ${INTENT_WORD[item.intent]} · ${accountTime(new Date(instant(item.set_at)).toISOString())}</span></span>
        ${now ? html`<span class="appearance-now">Now</span>` : html`<button type="button" data-act="apply" data-id="${item.id}" data-focus="apply-${item.id}" aria-label="Apply ${choiceName(item.choice)}">Apply</button>`}
      </li>`;
    };
    setHtml(dialog, html`
      <header class="appearance-heading"><h2 id="appearance-title">Appearance</h2><button type="button" data-act="close" data-focus="close" autofocus aria-label="Close appearance">Close</button></header>
      <div class="appearance-verdict" role="status" aria-label="Current theme">
        <p data-testid="appearance-verdict">Theme: ${themeVerdict(snapshot.look)}</p>
        <button type="button" data-act="revert" data-focus="revert" ${reason ? html`disabled aria-describedby="appearance-revert-reason"` : ""}>Revert</button>
        ${reason ? html`<span id="appearance-revert-reason" class="appearance-reason">${reason}</span>` : ""}
      </div>
      ${reachable ? "" : html`<p class="appearance-local" role="status">Choices apply on this device only.</p>`}
      <div class="appearance-pickers">
        <fieldset><legend>Scheme</legend>${SCHEMES.map(([key, name]) => html`<label><input type="radio" name="appearance-scheme" value="${key}" data-focus="scheme-${key}" ${schemeChoice === key ? html`checked` : ""}>${name}</label>`)}</fieldset>
        <fieldset><legend>Colour</legend>${COLOURWAYS.map(({ key, name }) => html`<label><input type="radio" name="appearance-colour" value="${key}" data-focus="colour-${key}" ${colour === key ? html`checked` : ""}>${name}</label>`)}</fieldset>
      </div>
      <section aria-labelledby="appearance-history"><h3 id="appearance-history">History</h3>
        ${snapshot.history.length ? html`<ol class="appearance-timeline" data-testid="appearance-history">${snapshot.history.map(entry)}</ol>` : html`<p class="appearance-reason">No themes applied yet.</p>`}
      </section>
      <div class="appearance-footer">
        <label class="appearance-mood"><input type="checkbox" name="appearance-mood" data-focus="mood" ${snapshot.moodThemes ? html`checked` : ""} ${reachable ? "" : html`disabled`}>Let supervisors theme Commander to their mood</label>
        <p class="appearance-reason" data-testid="appearance-holder">${snapshot.moodThemes ? (snapshot.owner === "operator" ? "You hold the theme now." : "The theme is open to supervisors.") : "Supervisors can only apply a theme you ask for."}</p>
        <div class="appearance-actions">
          <button type="button" data-act="default" data-focus="default">Default</button>
          ${snapshot.owner === "operator" && reachable ? html`<button type="button" data-act="hand-back" data-focus="hand-back">Hand back to supervisors</button>` : ""}
        </div>
      </div>`);
    // Chip colours are set through the CSSOM: an inline style attribute would not pass the hosted CSP.
    for (const chip of dialog.querySelectorAll<HTMLElement>("[data-chip]")) chip.style.setProperty("--chip", chip.dataset.chip!);
    if (focused) [...dialog.querySelectorAll<HTMLElement>("[data-focus]")].find(control => control.dataset.focus === focused)?.focus();
  }
}
