### Fixed — Commander

- **Arrow keys move between a dialog's buttons** — Was: in the /exit confirmation and every other Commander dialog, including a worker's Stop and the write-access confirmations, the arrow keys did nothing on the Cancel / Exit (or Cancel / Next / Start) buttons; only Tab moved between them. Now: Left/Up and Right/Down move focus to the previous or next usable button in the dialog's action row, skipping hidden and disabled ones and wrapping at the ends. Radio lists such as New session's projects keep their own arrow keys.
