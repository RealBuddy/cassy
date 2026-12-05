## Core Concepts

- **Search index rebuild** — `system action=reindex bm25=true` publishes a rebuilt BM25 index in one commit. Search keeps using the previous index while the replacement is prepared. The tool returns an indexed document count on success or reports where its deadline expired.
