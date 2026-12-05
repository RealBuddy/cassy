---
name: cas-fixy
description: Use when connecting a project to Fixy, syncing Fixy tickets assigned to you into tasks, attaching a SOW report to a Fixy ticket, or fixing a Fixy 401, 403, 409 or 429; not for writing the report (cas-sow-delivery-report).
metadata:
  managed_by: cas
---

# Fixy

`cas fixy` turns the Fixy tickets assigned to the key's owner, in the one Fixy project this project maps to, into tasks. It writes each linked task's status, close note and SOW report back to its ticket. Run it in the project; it reads the saved key itself.

## Save the key once

1. Run `cas fixy connect </dev/null`. A saved key Fixy accepts prints `Connected to Fixy as <name> (key <key name>)` and `Key already saved in <path>`: go to Map the project. With none saved it fails with `no key entered`; `</dev/null` keeps it from waiting on stdin.
2. Ask the operator to save `FIXY_API_KEY` through Commander. A supervisor sends the secret card; a worker asks its supervisor to:
   `coordination action=message target=operator kind=secret summary=FIXY_API_KEY message="Fixy API key, for syncing the tickets assigned to you. Keep it: every sync reads it."`
   Outside a factory the operator runs `cas fixy connect` in their own terminal and types the key at the hidden prompt; it is saved only after Fixy accepts it.
3. Run `cas fixy connect </dev/null` again. Done when step 1's two lines print.

The key travels only through the card or the hidden prompt. In chat, a task, a note, an argument or a repo file it lands in transcripts and history, so none of those may carry it; never read the saved file, because every `cas fixy` command does.

One saved key serves every project: with none of its own, a project uses the copy saved for another project, and copies that differ are refused with their paths. Keep it saved. If `secrets.auto_delete` removes it, commands fail with `no Fixy key is saved`; do not confirm use on the saved message, which deletes an `after_use` secret.

## Map the project

`cas fixy workspaces` lists each workspace as `<name>  <uid>` with its projects indented below.

With `fixy.project` unset, the Fixy project whose name or slug equals this project's folder name, display name or repository name is used, ignoring case and punctuation (`pulse-card` matches `Pulsecard`). Exactly one match is used. None or several fail with the candidates named, so nothing is guessed, and nothing inferred is saved. To pin it:

```text
cas config set fixy.project <project uid>
cas config set fixy.workspace <workspace uid>
```

`fixy.workspace` alone limits the candidates to that workspace; with both set, nothing is looked up. `fixy.base_url` is operator-only; leave it.

## Sync

`cas fixy sync` first writes pending changes to linked tasks (see Write-back), then pulls:

- Each ticket assigned to the key's owner in the mapped project becomes one task: title, description and the labels `fixy`, `fixy-status:<status>` and `fixy-due:<date>`. Its `external_ref` `fixy:<workspace>/<ticket>` is the link, so a repeat sync updates and never duplicates.
- A later change to the ticket overwrites the task's title and description, so edit them in Fixy. Closed and cancelled tasks are left as they are.
- A ticket unassigned, moved or deleted in Fixy is listed and its task kept; ask the operator whether to cancel it.
- A ticket reopened in Fixy after Cassy wrote it done is listed under `Reopened in Fixy after closing` and noted once on its task, which stays closed; ask the operator whether to reopen the task.
- The first sync reads every assigned ticket; later ones read the changes since the last, kept in `.cas/fixy-sync.json` per workspace and project.

Done when it prints `Fixy project <uid> in workspace <uid>` and the `Created`, `Updated` and `Unchanged` lines. New tasks are ordinary open tasks: assign and work them as usual.

## Write-back

When a task tool call changes a linked task, or any close does (a factory merge or merge verdict included), Cassy writes in the background, and `cas fixy sync` retries what is left. The write is never part of the close:

| Task status | Fixy ticket |
| --- | --- |
| open | status `todo` |
| in progress, awaiting merge | status `in_progress` |
| closed | status `done`, plus one note `Cassy update: task closed. <close reason>` |
| blocked, cancelled | unchanged |

A workspace with custom statuses uses its active status named todo, open or backlog; inprogress, doing or started; done, complete, completed, closed or finished, matched by id or name. With none active it uses the built-in ids above. A workspace without a match fails that write, naming the missing status.

The note is cut at 1,500 characters and everyone on the ticket reads it, so write the close reason for them. It is posted once, even across retries.

A failed write leaves one note on the task with the marker `fixy-writeback-failed`, and `cas fixy sync` prints `Fixy write-back failed (retries on the next sync): <task>: <reason>` and still exits 0. The same failure is noted once.

## Attach a SOW report

`cas fixy attach <task> <report.pdf>` uploads the PDF and attaches it to the ticket the task links to. A task with no link, a file that is not a PDF, or one outside 1 byte to 10 MiB is refused. Attaching the same file name again replaces the earlier attachment. Make the PDF with `cas-sow-delivery-report` and attach after the operator's go: the ticket is shared with its other readers.

Done when it prints `Wrote to Fixy: <task>: attached <file name>`. A failed attach exits with an error, keeps the PDF queued and retries on the next sync.

## Failures

| Message | Cause | Do |
| --- | --- | --- |
| `Fixy refused the API key (401)` | the key is wrong or revoked | Ask the operator to delete the saved file `cas fixy connect` names, then repeat the card: the hub refuses an existing name. A key Fixy refuses is never saved. |
| `Fixy denied access to this workspace (403)` | the key's owner is not a member of that workspace | Run `cas fixy workspaces` to see what the key reaches. Ask the operator to have the owner added in Fixy, or point `fixy.workspace` and `fixy.project` at a reachable one. |
| `the Fixy item changed (version … ) before the update; it was not overwritten` (Fixy's 409) | someone changed the ticket between Cassy's read and its write | Nothing: the write is noted on the task and the next sync writes again against the new version. |
| `Fixy is still throttling after retries (429)` | Fixy allows 200 requests a minute; Cassy stays under 190, honours `Retry-After` and tries four times | Wait a minute and run the command once more. |
| `outcome is unknown` | a write got a server error or lost its connection and was not resent | Run `cas fixy sync`: it checks the ticket, notes and attachments before writing again. |
| `no Fixy project is named like this project` or `several Fixy projects match` | the name did not pick one project | Pin `fixy.project` as above. |
