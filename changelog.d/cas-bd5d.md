### Fixed — Commander

- **A secret request can always be declined, and one answer clears its repeats** — Was: Save securely and Decline both needed a pairing with `factory:manage`, so on a device paired without it every Decline was refused, the request stayed open and its card never left Needs you. Now: Decline needs only `message:send` (it saves nothing and only replies), Save still needs `factory:manage`, and one Save or Decline also settles every identical request (same name and reason) from that session, including a repeat asked afterwards. A request with a new reason still asks again.
