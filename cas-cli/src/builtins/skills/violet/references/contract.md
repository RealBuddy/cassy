# Violet tool contract (client summary)

This is the Cassy-side summary of the hub's `docs/TOOL_CONTRACT.md` (violet_ps,
2026-11-10). The hub document wins on any disagreement. Every call answers
`{"ok": true, "schema_version": 1, …}` or
`{"ok": false, "error": {"code", "message", "retryable"}}`, with optional
`retry_after_ms` and a safe `error.upstream` object. There is no `ts` field.

## `violet_read`

`channel` is the only required input; unknown fields are rejected.

| Field | Default / limit |
| --- | --- |
| `since` | ISO 8601 with offset; includes messages at or after it |
| `max_messages` | 200; 1–500 |
| `mentions_only` | false |
| `include_threads` | true |
| `include_recent_replies_to_older_roots` | true; with `since`, also expands older roots whose latest reply is in the window |
| `thread_lookback_days` | 7; 1–30, measured before `since` |
| `include_files` | true; when false, every message's `file_ids` is `[]` and `files[]` is empty, so attachment presence is unknown, never absent |
| `include_channels` | true for compatibility; pass `false` on every read except directory discovery |
| `file_id` / `file_ids` | only these files (array ≤ 50); history, enrichment and `messages` are skipped |
| `message_id` | exactly one root or reply |
| `thread_id` | the root and every reply, independent of `since` and `include_threads` |
| `max_files` | 20; 0–50 |
| `max_file_bytes` | 1048576; up to 4194304 |
| `max_bytes` | 100000; 65536–8388608 |
| `cursor` | opaque continuation from a partial read; not combinable with `file_id`, `message_id` or `thread_id` |

**Byte budget.** The default 100000 UTF-8 bytes measures the serialized MCP
tool result, including its text wrapper and JSON escaping. Interactive clients
keep the default; an explicit `max_bytes` up to 8 MiB is for raw-HTTP scripts
that verify larger files. A metadata-only envelope over budget still fails
`size_cap_exceeded`: narrow `since`, lower `max_messages`, or scope the read.

**Channel directory.** `channels[]` (`{id, name, is_private}` for every bot
channel) appears only while `include_channels` is true. Do not depend on it:
request it only to discover channels, and pass `include_channels: false` for
bounded reads, dedupe reads and file verification. `channel` is always the
resolved request.

**Receipt.** `channel`, optional `channels`, `messages[]`, `files[]`,
`skipped_files`, `counts {messages, roots, threads_expanded, files,
downloaded_bytes}`, `filters` (including any `file_ids`, `message_id`,
`thread_id`), `complete`, optional `cursor`, optional `threads_failed[]`
(`{thread_id, code, retryable, upstream?}`) and optional `thread_roots[]`
(200-character context for older roots). A message carries `message_id`,
`thread_id`, `parent_message_id`, `created_at`, `author`, `text`, `permalink`,
`file_ids` and `reactions[] {name, count, users}`.

## `violet_post`

The served schema is flat: `channel` and `kind` are required, and `kind` is one
of `message`, `file`, `file_external`, `reaction`, `edit`, `delete`, `thread`.
Fields from another kind are rejected with a message naming the right one.
Every kind accepts `deliverable`, `task_id`, `epic_id` and `operator_override`
as Cassy metadata the hub ignores (the Cassy publication gate reads them).

| Kind | Fields |
| --- | --- |
| `message` | `text`, `blocks?`, `reply_to?`, `request_id?` (UUID; supplied by Cassy's proxy only when advertised alongside request-ID reconciliation) |
| `file` | `file {filename, content, content_encoding?, content_type?, sha256?, size_bytes?, title?}` or `files[]` of the same (1–10), `initial_comment?`, `reply_to?` |
| `file_external` | `step` (`begin`/`complete`), `filename`, `size_bytes`, `sha256`, `title?`, `initial_comment?`, `reply_to?`, and `file_id` on `complete`; or `files[]` (1–10) of that metadata |
| `thread` | `text`, `blocks?`, `idempotency_key` (1–200 chars), `replies[]` (1–20) of `{text?, blocks?, files?}` |
| `reaction` | `message_id`, `reaction`, `action` (`add`/`remove`) |
| `edit` | `message_id`, `text` (Violet-authored messages only) |
| `delete` | `message_id` (Violet-authored messages only) |

`file` and each reply are nested objects; every other field is top level, for
example `{"channel":"cas-scratch","kind":"edit","message_id":"1710000000.000002","text":"Updated"}`.

### Layout blocks (default)

For `kind: "message"` and `kind: "thread"`, send `blocks` alongside required
nonempty `text`. Each text-only thread reply can carry its own `blocks` and
`text`; blocks do not replace file replies. `blocks` is an array of 1–50 strict
layout objects, not raw Slack Block Kit. Violet renders these parts:

| Part | Fields and schema limits |
| --- | --- |
| `header` | `text`: 1–100 characters; use one header first |
| `section` | `text`: 1–3000 characters |
| `fields` | `fields`: 1–10 `{label, value}` pairs; label 1–60, value 1–1900 characters |
| `bullets` | `items`: 1–30 nonempty strings, each ≤1000 characters; optional boolean `ordered` |
| `divider` | only `type` |
| `context` | `text`: 1–2000 characters; put source/owner/date last |
| `table` | `rows`: 2–100 rows, 1–20 cells each, equal widths; cells 1–500 characters; first row is the header; at most one table per message |

Strings are trimmed and unknown keys rejected. Schema sizes are ceilings,
not writing targets: every visible text still passes the readability guard
(≤300 characters per line; ≤900 visible characters in a root). Tight bullets
need no blank-line padding. Plain-text fallback titles may be wholly bold up
to 100 characters; body sentences do not get that exemption.

### Ordered thread

`kind: "thread"` posts the root and every reply in one call, paced at one
second, and answers `{kind: "thread", idempotency_key, posted: [{index,
message_id, thread_id, permalink, files?}], failed_index, resume_safe}`. Index 0
is the root. Root and text-only replies use layouts plus fallback text by
default. A file reply holds inline files or external metadata
(`{file_id, filename, size_bytes, sha256, title?}`), never both. Resending
identical content with the same key returns the stored receipts without
reposting; different content on a used key is `invalid_input`. After a failure,
retry the identical request only when `resume_safe` is true; otherwise read
the thread with `thread_id` before doing anything else. `ambiguous_post` means
another call with that key may still finish. Never change the key to get past a
stopped record. A hub without the thread journal answers
`capability_unavailable`; post the parent and replies one by one with
`reply_to` set to the parent's `message_id`, spacing same-channel writes at
least 1 second apart. A reply without `reply_to` is stray.

### Receipts

```json
{"ok": true, "schema_version": 1, "kind": "message",
 "channel": {"id": "C0…", "name": "cas-internal"},
 "message": {"message_id": "…", "thread_id": "…", "permalink": "https://…"}}
```

A top-level message has `thread_id` equal to its own `message_id`; a reply
carries its parent's `message_id`. Treat `permalink` as opaque. File receipts
add `file {file_id, name, size_bytes, sha256, sha256_verified, state,
image_validated, permalink}` (or `files[]` for a batch); `state` is `attached`
or `uploaded`, and `sha256_verified` is true only when the hub re-hashed
Slack's copy (files up to 16 MiB). A failed completion can still have shared a
file: inspect Slack before replaying. Reaction receipts add
`reaction {name, action, changed}`; the bot removes only its own reactions, and
`reaction_not_owned` names the case where the reaction belongs to someone else.
