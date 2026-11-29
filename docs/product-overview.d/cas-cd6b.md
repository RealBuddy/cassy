## Core Concepts

- **Kept rails deny at the hook, quoted or not** — The role-spoof, operator-only, config-write, build-cap and verifier-build guards judge every statement a Bash command can run, including quoted `$(…)` and backtick bodies, `eval`, `sh -c`, `env -S` and expanding heredocs. In worker sandbox shadow mode only the write-containment guards (H-22, H-28, H-29 and H-33 for denied secret names) log a would-deny and proceed; H-11, H-12, H-14 and H-16 deny as they do without the sandbox.
