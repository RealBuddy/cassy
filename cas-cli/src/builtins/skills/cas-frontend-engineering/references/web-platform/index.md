# Web platform guides

Read the guide that matches the pattern. Choose fallbacks for the browser target in the project's `DESIGN.md`.

## UI components

- [Dialog](dialog.md) — Choose a native modal dialog, a non-modal dialog, or a popover.
- [Menu](menu.md) — Build a popup menu with keyboard navigation, focus restoration, and submenu placement.
- [Tabs](tabs.md) — Connect tabs to panels, manage selection, and handle crowded tab strips.

## UI behaviors

- [Declarative dialog and popover control](declarative-dialog-popover-control.md) — Wire buttons to open, toggle, or close dialogs and popovers.
- [Light-dismiss a dialog](light-dismiss-a-dialog.md) — Close a modal on outside interaction when the design calls for it.
- [Prevent background scrolling under a modal](prevent-page-scroll-under-modal-dialog.md) — Contain scrolling in a modal and its backdrop.
- [Animate the top layer](animate-to-from-top-layer.md) — Transition dialogs and popovers while respecting reduced motion.

## Visual design

- [Dark mode](dark-mode.md) — Set the page color scheme and choose theme-aware colors and assets.

## Forms

- [Forms and autofill](forms.md#3-autofill-and-input-hints) — Set autocomplete and input hints for credentials, contact information, and other common fields.
- [Validate input after interaction](validate-input-after-interaction.md) — Show constraint feedback after interaction or a submission attempt.
- [Required field feedback](required-field-feedback.md) — Indicate missing required values with visible and programmatic feedback.

## Accessibility

- [Accessibility basics](accessibility.md) — Apply semantic HTML, labels, keyboard behavior, media alternatives, and accessible feedback.
- [Accessible error announcement](accessible-error-announcement.md) — Keep form error messages and screen-reader state in sync.

## Performance

- [Optimize image priority](optimize-image-priority.md) — Prioritize the LCP image and defer less critical image loads.

## Security

- [Sanitize untrusted HTML](sanitize-untrusted-html.md) — Insert or parse untrusted markup with the Sanitizer API and an appropriate fallback.

See the [source pin and attribution](NOTICE.md) and the [Apache 2.0 license](LICENSE).
