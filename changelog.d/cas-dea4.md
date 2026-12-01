### Added — Tasks

- **Compact oversized task notes** — Was: a task's notes could only grow, and a machine holding the old copy brought trimmed text back when it synced. Now: a supervisor runs `task action=notes note_type=compact_notes` to archive older notes to a checksummed file; every machine keeps them archived and keeps notes written meanwhile.
