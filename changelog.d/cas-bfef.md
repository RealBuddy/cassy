### Fixed — Inbox

- **A wake line is not a first read** — Was: a supervisor handed only a compact wake line read the message's first `inbox_poll notification_id=<id>` as `[redelivery]` and `replay`, telling it to treat a message it had never seen as a duplicate. Now: a hook that shows only the wake line marks the receipt, so that first named poll renders the body as a first delivery and the next one as a replay.
