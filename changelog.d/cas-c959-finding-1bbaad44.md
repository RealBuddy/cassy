### Fixed — Sync

- **A re-park still replaces a close after a refused pull copied its note** — Was: when an earlier pull had refused a re-park but merged its park note into the closed task's notes, every later pull treated that park as already seen and kept refusing it. Now: a park dated after the close replaces the close even when its note is already in the local notes; parks and reopens dated before the close stay ignored.
