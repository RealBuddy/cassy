---
name: violet
description: Use when posting release notes, diary updates, or announcements to Slack through Violet; covers channel resolution, authenticated preflight, ordered threads, receipts, and credential rules.
metadata:
  managed_by: cas
---

# Post to Slack through the Violet hub

Use only Violet for Slack, including outages; never use personal or Claude.ai connectors. Bot credentials stay server-side. `cas integrate violet` configures proxy server `violet`; dispatch `violet.violet_read`, `violet.violet_post`, or `violet.violet_reconcile_reply`. `docs/release-notes/RUBRIC.md` owns content/channels; this skill owns transport. Use `blocks` plus fallback `text` for messages and text-only thread replies. [Contract](references/contract.md): schema, limits and receipts. Reading files, including Slack Connect: [attachments](references/attachments.md).

## Steps

1. **Resolve the channel.** Read the rubric's channel name, ID, and branch→deploy-target mapping. Use `^[a-z0-9-]+-internal$` or an explicit allowlist ID. Pass the **name**, not the ID. A private name resolves only while the bot is a member; invite it and record the ID once. Done when the channel is named by the rubric.
2. **Draft first.** Draft every body per the project rubric (wording, labels, thread shape and reply count all come from it), then save the exact JSON payloads (including `blocks` and fallback `text`) to `docs/release-notes/<date>-<topic>-slack.md` (`YYYY-MM-DD`, kebab-case), in fenced blocks. Use `slack-formatting` templates and self-check every visible block and fallback before posting. Its hard rules: name no file, path or artifact id that is not attached to the same message (rule 9), and show every time in CT, or labelled ET, never UTC or `Z` (rule 10). Done when each payload passes and can be sent unchanged.
3. **Preflight, bounded read with a write-safe fallback.** Authenticated `tools/list` must include all three tools above; deprecated aliases may also appear; an unauthenticated listing proves nothing. Then call `violet_read` on the rubric channel with `include_channels: false` to dedupe and prove membership. **Always pass `since`** — a busy channel without it fails `pagination_exhausted`. Give the read at most **3 attempts with a 10-second timeout each**; retry only when `error.retryable` is true. On every failure, preserve the complete error envelope, credentials redacted (`code`, `message`, `retryable`, any `detail` or `slack_error`). If `tools/list` passed and all read attempts end in a retryable `upstream_unavailable`, classify that as a read-only outage instead of a transport-wide outage. A draft with no write attempted may proceed to one `violet_post` only when the local POSTED receipt ledger (the `## POSTED` section, or an operator-supplied equivalent) proves there is no duplicate; the returned `channel` and `message_id` then establish membership and the new write receipt. Never invent a `dry_run` field, post after an uncertain earlier write, or retry a write without a receipt. Otherwise keep the draft and hand off the redacted full envelope.
4. **Upload and verify after the parent exists.** Pass a programmatic file path to `cas violet post --channel <name> --file <path> --reply-to <id>` (or `--reply-file` on a thread); never paste base64 through the model. Download the provider's explicit file endpoint, not a message permalink, using only the authentication documented for that endpoint. The release adapter may instead re-read the returned file ID through authenticated `violet_read` with `file_id` and `include_channels: false`, which returns hub-packed bytes (or `size_bytes` and `sha256` for a skipped file); fail if neither verified path is available. Never forward the hub bearer or Vercel bypass to an arbitrary returned host: the release adapter sends them only to the configured MCP origin (with an explicit same-origin loopback exception for tests), while external signed or private-provider URLs receive no hub credentials and must use their own documented access or fail. Require SHA-256 (`sha256sum`) equality with the source and successful decode, run `python3 -c 'from PIL import Image; im=Image.open("download"); im.verify()'`, and inspect a visible preview when a human can look. Reject plaintext endpoints except the explicit loopback test and reject redirects that change origin or scheme. Never split, resize, or shrink a corrupt image as a remedy. Byte count, `ok: true`, or permalink alone never prove upload integrity; stop and escalate to the supervisor on the first weak receipt. For a PDF, verify successful PDF decode and page count instead of image decode before `release-report.receipt`.
5. **Record the receipt.** Append this block to the draft, adding an upload line when applicable:

   ```markdown
   ## POSTED

   - **Posted at:** `<16 October 2026 · 9:45 AM ET>`
   - **Channel:** `#<project>-internal` (`<channel_id>`)
   - **User top-level:** `message_id=<id>` · `part_ids=["<id>"]` · <permalink>
   - **User reply:** `message_id=<id>` · `part_ids=["<id>"]` · <permalink>
   - **Dev top-level:** `message_id=<id>` · `part_ids=["<id>"]` · <permalink>
   - **Dev reply:** `message_id=<id>` · `part_ids=["<id>"]` · <permalink>
   - **PDF upload:** `message_id=<upload-message-id>` · `file_id=<pdf-file-id>` · <upload-message-permalink>
   ```

   Use every returned part ID in order, or `[message_id]` when absent. Keep the opaque permalink; never invent part links. Only `ok: true` plus a permalink counts as posted; preserve partial receipts and name the stopped operation. Done when every body has its message ID, ordered part IDs and permalink, and each upload also has its file ID.

## Failure classes

Read `code`, not prose. A `retryable: false` error must not be retried unchanged.

## Credential rules

Configurations carry environment-variable names only. Never print, log, or commit a token, bearer, or bypass value; never run `env`, `printenv`, `set`, `bash -x`, `curl -v`, or dump hosting-project environment JSON (`--json`, `jq paths`, or `jq keys`). Proofs are statuses, counts, and tool names, never values.
