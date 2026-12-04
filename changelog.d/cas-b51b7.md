### Fixed — Factory

- **Idle supervisor now hears about an expired verification or an ejected merge** — Was: the daemon's own "verification dispatch expired" and "merge queue ejected" alerts were refused by the supervisor wake gate and parked every minute as quiet events, so an idle supervisor was never typed to (one waited 10.6 hours until its auto-clear restart). Now: both alerts qualify as wake envelopes and are typed into the idle supervisor like the other worker-attention alerts.
