interface FieldFeedback {
  show(message: string, focus?: HTMLElement): void;
  clear(): void;
}

const fields = new WeakMap<HTMLElement, FieldFeedback>();
let nextErrorId = 0;

export function fieldFeedback(field: HTMLElement, after: Element = field.closest(".field")?.lastElementChild ?? field): FieldFeedback {
  const existing = fields.get(field);
  if (existing) return existing;
  const error = field.ownerDocument.createElement("span");
  error.id = `form-field-error-${++nextErrorId}`;
  error.className = "form-field-error";
  error.setAttribute("role", "alert");
  error.setAttribute("aria-atomic", "true");
  after.after(error);
  const descriptions = () => (field.getAttribute("aria-describedby") ?? "").split(/\s+/).filter(id => id && id !== error.id);
  const feedback: FieldFeedback = {
    show(message, focus = field) {
      error.replaceChildren(message);
      field.setAttribute("aria-invalid", "true");
      field.setAttribute("aria-describedby", [...descriptions(), error.id].join(" "));
      focus.focus();
    },
    clear() {
      if (!error.textContent) return;
      error.textContent = "";
      field.setAttribute("aria-invalid", "false");
      const remaining = descriptions();
      if (remaining.length) field.setAttribute("aria-describedby", remaining.join(" "));
      else field.removeAttribute("aria-describedby");
    },
  };
  field.setAttribute("aria-invalid", "false");
  field.addEventListener("input", feedback.clear);
  field.addEventListener("change", feedback.clear);
  fields.set(field, feedback);
  return feedback;
}

export function bindForm(form: HTMLFormElement, submit: () => void): void {
  form.noValidate = true;
  let composingEnter = false;
  form.onkeydown = event => {
    if (event.key !== "Enter") return;
    composingEnter = isComposingKey(event);
    if (composingEnter) setTimeout(() => { composingEnter = false; }, 0);
  };
  form.onsubmit = event => {
    event.preventDefault();
    if (!composingEnter) submit();
  };
}

export function isComposingKey(event: { readonly isComposing: boolean; readonly keyCode?: number }): boolean {
  return event.isComposing || event.keyCode === 229;
}
