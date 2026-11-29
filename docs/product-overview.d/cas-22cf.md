## Core Concepts

- **Workers live until their task closes** — A factory worker that parks a delivery stays live and idle until the task merges, closes or is cancelled. A pre-merge rejection or `request_changes` wakes that worker with the findings so it can commit on its own branch and park again; it takes no other task meanwhile and shuts down at close.
