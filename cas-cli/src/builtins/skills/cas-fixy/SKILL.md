---
name: cas-fixy
description: Use for Fixy - connect, sync assigned tickets into tasks, create, edit, move or delete tickets and their notes, attachments, assets or chats, attach a SOW report, or fix a 401, 403, 409 or 429; not for writing the report.
metadata:
  managed_by: cas
---
# Fixy

## Save the key once

The key travels only through the card or the hidden prompt. In chat, a task, a note, an argument or a repo file it lands in transcripts and history, so none of those may carry it; never read the saved file, because every `cas fixy` command does.

## Tickets and their records

For MCP, use `fixy action=create task_id=<task>` to create and link a ticket in the mapped project. Use `fixy action=edit item=<item> fields=<object>` with Fixy's field names. Both return the item and its `external_ref`. To edit a version you read yourself, include `expectedVersion` in `fields`. A `fixy_conflict` means to read the item again before deciding whether to repeat the edit.

`--set FIELD=VALUE` sends text; `FIELD:=JSON` sends a number, list or `null`. A ticket takes projectId, title, description, status, assignee, dueDate, baseHours, clarity, complexity, confidence, shortcode, google_drive_folder_url, dropbox_folder_url, intent and outputRef; Fixy refuses any other field. Status ids are on `cas fixy workspaces`' `statuses:` line.

- Everyone on the ticket sees a write, and a delete cannot be undone: get the operator's go before deleting or writing someone else's ticket.

## Failures

| Message | Cause | Do |
| --- | --- | --- |
| `Fixy refused the API key (401)` | the key is wrong or revoked | Ask the operator to delete the saved file `cas fixy connect` names, then repeat the card: the hub refuses an existing name. A key Fixy refuses is never saved. |
| `Fixy denied access to this workspace (403)` | the key's owner is not a member of that workspace | Run `cas fixy workspaces` to see what the key reaches. Ask the operator to have the owner added in Fixy, or point `fixy.workspace` and `fixy.project` at a reachable one. |
