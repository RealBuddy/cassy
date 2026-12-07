# Required Field Feedback

Adapted by Cassy from Modern Web Guidance v1.0.3. See [NOTICE](NOTICE.md).

## Contents

- [The Problem](#the-problem)
- [Implementation Guide](#implementation-guide)
- [Fallbacking & Browser Support](#fallbacking--browser-support)
- [Other Considerations](#other-considerations)

## The Problem

Marking required fields with an error state immediately upon page load can be confusing. Ideally, a required field should only look "invalid" if the user has attempted to fill it out and failed.

## Implementation Guide

### 1. HTML Structure

```html
<form id="feedback-form">
  <div class="field">
    <label for="full-name">Full Name</label>

    <input
      type="text"
      id="full-name"
      name="full-name"
      required
      data-error="name-error"
    >

    <div id="name-error" class="error-msg">
      <span role="img" aria-label="Error">❌</span> This field is required.
    </div>
  </div>
</form>
```

### 2. CSS

```css
.error-msg {
  display: none;
  color: #d93025;
  font-size: 0.875rem;
  margin-top: 0.25rem;
}


input:user-invalid {
  border-color: #d93025;
  background-color: #fce8e6;
}

input:user-invalid + .error-msg {
  display: block;
}


input:required:user-valid {
  border-color: #188038;
  border-width: 2px;
}
```

## Fallbacking & Browser Support

### Fallbacks & browser support for :user-valid and :user-invalid

Baseline status for :user-valid and :user-invalid: Widely available. It's been Baseline since 2023-11-02.
Supported by: Chrome 119 (Oct 2023), Edge 119 (Nov 2023), Firefox 88 (Apr 2021), and Safari 16.5 (May 2023).

## Other Considerations

1. **Asterisks**: It is still best practice to indicate required fields visually (e.g., with an asterisk `*`) in the label, so users know what to expect *before* they interact. Explain the asterisk once before the form (for example, "Fields marked * are required."), and wrap it in `<span aria-hidden="true">*</span>`, because the `required` attribute already makes screen readers announce "required".
