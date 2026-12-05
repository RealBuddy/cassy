### Fixed — Commander

- **A scrolling box is one named Tab stop, and only while it scrolls** — Was: Raw output gave every line of a terminal diagram its own Tab stop with the same label (20 stops for a 20-row box), and code blocks, opened work details and the conversation thread were Tab stops without a role or a name, even when nothing scrolled. Now: a diagram is one stop named "Terminal diagram", and every scrollable box takes focus, a role and a name from one shared helper only while its content overflows.
