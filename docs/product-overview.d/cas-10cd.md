## Core Concepts

### Worker build slots

A replacement worker can reuse its stopped predecessor’s build slot without removing the predecessor’s checkout. Cassy preserves build evidence and refuses handoff while the slot is still in use.
