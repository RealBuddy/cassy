---
metadata:
  managed_by: cas
---

# Memory Lifecycle and Record Choice

## Choose the Authoritative Record

| Need | Use | Why |
| --- | --- | --- |
| An enduring fact, preference, lesson, or local constraint | **Memory** | Persists across sessions and is retrieved as working context |
| Work to assign, sequence, block, verify, or close | **Task** | Carries ownership, dependencies, and lifecycle state |
| A curated project-wide reference page | **Knowledge** | Distilled, navigable documentation rather than working context |
| A normative product, API, or architecture decision | **Spec / ADR** | Provides an approved contract and decision record |

If an item fits more than one row, keep the operational source of truth in the
right system and link or summarize it elsewhere. A task may leave a reusable
memory, and an approved spec may have a knowledge page explaining it.
