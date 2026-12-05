## Core Concepts

- **Safe Fixy downloads and create retries** — `cas fixy attachment download` leaves existing files alone unless you pass `--force`. If Fixy accepts a create but does not return a usable ticket ID, repeat the same `cas fixy item create` to look up and link the existing ticket before sending another create.
