### Fixed — Commander

- **A visual reply page matches Commander's scheme on Safari** — Was: with Appearance set opposite to the device, Safari showed a page that supports both schemes in the device's scheme inside an opposite-scheme sheet. Now: the frame's URL carries the scheme on screen and the machine sets it on a page that declares both light and dark; pages that declare one scheme or none, and a tab opened from the card, are unchanged.
- **The thread and context scrollbars keep their thumb on Safari 18.2 to 26.1** — Was: `scrollbar-width: thin` without `scrollbar-color` support switched the designed thumb off, so the default scrollbar showed. Now: those engines get the designed thumb on `scrollbar-width: auto`; engines with `scrollbar-color` are unchanged.
