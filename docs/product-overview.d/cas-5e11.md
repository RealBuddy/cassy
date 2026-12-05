## Core Concepts

Commander announces status through one helper (`hub-web/src/live-region.ts`, `announce`). It keeps a polite and an assertive region that persist in the open modal dialog, or in the page when none is open, and only changes their text; the toast is visual and moves into the open dialog's top layer, and a failure toast stays until dismissed. Interstitial "Loading" text is not a live region.
