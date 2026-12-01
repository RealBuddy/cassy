### Fixed — Worker guards

- **An `apply_patch` fixture no longer reads as a credential access** — Was: a worker's `apply_patch` heredoc that added a replay fixture spelling an operator credential-store path was refused as a store read (H-09) although the patch only writes text. Now: a quoted-delimiter `apply_patch` body is patch text and is not scanned; an expanded body, any other consumer and a later real read of a store are still refused.
