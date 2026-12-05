### Fixed — Factory

- **Reload running factories sooner after a macOS update** — `cas update` reloads sessions with current stores before refreshing projects. Re-exec from a pinned provisioner selects the installed Cassy executable, and queued verifier starts can finish while delivery reads run.
