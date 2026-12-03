### Fixed — Factory messaging

- **Peer supervisor replies reach the recipient with their text** — Was: when another project's supervisor replied, the recipient's pane got only a one-line wake naming the message; the turn-start hook treated that line as the whole message, marked it read and dropped the body, so `inbox_poll` then reported no unread mail and the reply looked empty. Now: a peer supervisor's message is delivered with its full body in the turn its wake starts; Cassy's own bounded wake events still show only their wake line.
