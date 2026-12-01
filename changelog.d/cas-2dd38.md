### Fixed — Task reads

- **The newest page of a long task history can be read directly** — Was: `task action=notes` and `show` paged only from a cursor, and a guessed byte offset inside a multibyte character such as `—`, `→` or an emoji was refused, so reaching the end of a long history meant walking every page from offset 0. Now: `tail=true` returns the last `limit` bytes (default 1600), moved forward to a character boundary, with `next=end`; the refusal names it. Offsets and `next=` cursors behave as before.
