### Fixed — Search

- **Atomic BM25 reindex** — Rebuilding the search index batches entries, tasks, rules, skills, and artifacts into one commit. The previous commit stays searchable during the rebuild. The MCP tool returns a confirmed document count or a deadline error with publication status.
