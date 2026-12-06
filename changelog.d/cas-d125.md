### Fixed — Commander

- **A closing confirmation leaves the screen reader at once** — Was: a dialog that was closing stayed in the page, still announced as an alert dialog, through its fade, so a confirmation opened right after Cancel showed two. Now: a dialog is hidden from assistive technology and blocked from focus the moment it closes, so the new one is the only one.
