### Fixed — Factory

- **An approved operations-only epic closes without CI it cannot have** — Was: an epic with a branch, only code-free children and an approved epic verification passed the pre-close lint, then closing was refused for missing required-check CI metadata on a GitHub repository with no merge queue. Now: it closes through the ordinary gates with no exact-SHA CI requirement; an epic or child with a recorded code delivery still needs exact-SHA CI.
