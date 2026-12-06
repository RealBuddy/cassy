# Reading a thread with attachments

Violet is the only Slack read route, including for files. The Claude.ai Slack
connector, the Codex Slack app and a personal browser session are not approved
transports, even read-only. When Violet cannot read a file, use the fallback
below rather than a personal route.

1. **Report what was not read.** List every skipped or unread file ID with its
   `skip_reason` or error code. Never conclude from the text alone when an
   attachment could not be read.

| Claude.ai Slack `slack_read_file` on a file posted by an external org | `execution_failed: file_not_found` (observed 2026-10-05, GH #1129). This route is not approved anyway. |

## Slack Connect files

In a Slack Connect channel, files uploaded by the external org are owned by
that org. Slack documents that a bot token reads `files.info` for files in
channels the bot belongs to. It also documents a Slack Connect-specific
`access_denied` ("Unable to access the file (slack connect)"). It has not been
verified whether a given external org's files open for Violet once it is a
member. The 2026-10-05 channel returned `not_member`. An external file Violet
cannot open now comes back skipped with `skip_reason: access_denied` instead of
failing the read.

## Fallback

- On `not_member`, ask the operator in the session, not in Slack, to invite
  @Violet to the channel. Never post in the channel to ask. Then re-run the
  read.
- If a file stays unreadable after the bot is a member, ask the operator to
  re-share it into a channel Violet reads, or to put the file on disk for you.
  Record the unread file IDs in the task note or report until then.
