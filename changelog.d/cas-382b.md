### Fixed — Factory recovery

- **Workers survive supervisor exit** — A provider exit no longer stops workers or releases their tasks. Run `cas attach <session>` to replace the supervisor in the existing factory and read its handoff. Explicit factory shutdown still stops the workers.
