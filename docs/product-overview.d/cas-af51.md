## Core Concepts

- **Epic close works on private GitHub Free repositories** - when GitHub cannot return a branch's required checks (403 on the Free plan, an unprotected branch, or none declared), closing a landed epic accepts a default-branch SHA whose every check-run succeeded or an `ASSEMBLY_PROOF` for that SHA. A refusal names the exact SHA and receipt format it would accept. Once an epic carries a passing `ASSEMBLY_PROOF`, the supervisor is no longer woken to assemble it.
