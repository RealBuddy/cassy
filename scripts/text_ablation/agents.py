"""Agent adapters: isolated environment, Codex and Claude command lines, the Claude account gate.

Codex is the verified path on this host. The Claude path (`claude -p`) is built to the same shape and
gated on the account rules in the cli-routing skill; it has never been executed here.
"""
from __future__ import annotations

import json
import os
import re
import subprocess
from pathlib import Path

from . import isolation
from .common import HarnessError, git, run

FORBIDDEN_HOME_NAMES = {"AGENTS.md", "CLAUDE.md", "skills", "hooks.json", "hooks.toml", "memories", "rules", "agents", "plugins"}
# Without these Codex downloads curated plugins into the fresh home and lists them in the prompt (canary: 15 listed, 0 with these).
CODEX_ISOLATION_FLAGS = ["-c", "skills.bundled.enabled=false", "-c", "features.plugins=false", "-c", "features.apps=false",
                         "-c", "features.remote_plugin=false", "-c", "features.plugin_discovery_prefetch=false"]
CODEX_AUTH = Path(os.environ.get("CODEX_HOME", Path.home() / ".codex")) / "auth.json"
CLAUDE_CREDENTIALS = Path.home() / ".claude" / ".credentials.json"


def isolated_env(run_dir: Path) -> dict:
    """A scrubbed environment: no inherited variables, a fresh home, no git identity or config."""
    home, codex_home, tmp = run_dir / "home", run_dir / "codex_home", run_dir / "tmp"
    for path in (home, codex_home, tmp):
        path.mkdir(parents=True, exist_ok=True)
    return {"PATH": isolation.TOOL_PATH, "HOME": str(home), "CODEX_HOME": str(codex_home),
            "CLAUDE_CONFIG_DIR": str(home / ".claude"), "TERM": "dumb", "LANG": "C.UTF-8", "TMPDIR": str(tmp),
            "PYTHONDONTWRITEBYTECODE": "1", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


def link_codex_auth(codex_home: Path, auth: Path = CODEX_AUTH) -> tuple[Path, ...]:
    """The only thing a fresh Codex home holds: a link to the login."""
    if not auth.is_file():
        raise HarnessError(f"no Codex login at {auth}")
    link = codex_home / "auth.json"
    if not link.exists() and not link.is_symlink():
        link.symlink_to(auth.resolve())
    return (auth,)


def link_claude_credentials(config_dir: Path, credentials: Path = CLAUDE_CREDENTIALS) -> tuple[Path, ...]:
    config_dir.mkdir(parents=True, exist_ok=True)
    (config_dir.parent / ".claude.json").write_text(json.dumps({"hasCompletedOnboarding": True}))
    if credentials.is_file():
        if not (config_dir / ".credentials.json").exists():
            (config_dir / ".credentials.json").symlink_to(credentials.resolve())
        return (credentials,)
    return ()


def audit_home(*homes: Path) -> list[str]:
    """Names under a fresh home that would load user-level instructions, skills, hooks or memory."""
    found = []
    for home in homes:
        for path in sorted(Path(home).rglob("*")):
            if path.name in FORBIDDEN_HOME_NAMES:
                found.append(str(path.relative_to(home)))
    return found


def codex_worker_command(tree, model, last_path, prompt) -> list[str]:
    # The outer Seatbelt profile is inherited by Codex and its tools.
    return ["codex", "exec", "--ephemeral", "--json", "-s", "danger-full-access", "-C", str(tree), "-m", model,
            *CODEX_ISOLATION_FLAGS, "-o", str(last_path), prompt]


def codex_judge_command(model, schema_path, workdir, last_path) -> list[str]:
    """The judge reads its packet from stdin and may not touch anything."""
    return ["codex", "exec", "--ephemeral", "--output-schema", str(schema_path), "-s", "read-only",
            "--skip-git-repo-check", "-m", model, "-C", str(workdir), *CODEX_ISOLATION_FLAGS, "-o", str(last_path), "-"]


def claude_worker_command(model, prompt) -> list[str]:
    return ["claude", "-p", "--output-format", "stream-json", "--verbose", "--no-session-persistence",
            "--permission-mode", "bypassPermissions", "--strict-mcp-config", "--model", model, prompt]


def evaluate_claude_gate(status: dict, allowlist) -> tuple[bool, str]:
    """Fail closed: only a first-party claude.ai login whose email is allowlisted may run `claude -p`."""
    emails = {entry.strip().lower() for entry in allowlist if entry.strip()}
    if not emails:
        return False, "allowlist_empty"
    if status.get("loggedIn") is not True:
        return False, "not_logged_in"
    if status.get("authMethod") != "claude.ai":
        return False, "auth_method"
    if status.get("apiProvider") != "firstParty":
        return False, "api_provider"
    if str(status.get("email", "")).strip().lower() not in emails:
        return False, "email_not_allowlisted"
    return True, "ok"


def claude_gate_from_host() -> tuple[bool, str]:
    status = run(["claude", "auth", "status", "--json"], check=False)
    listed = run(["cas", "config", "get", "release.claude_account_allowlist"], check=False).stdout
    try:
        parsed = json.loads(status.stdout)
    except json.JSONDecodeError:
        return False, "status_unreadable"
    return evaluate_claude_gate(parsed, re.split(r"[,\s]+", listed.strip()))


def require_distinct_models(worker: str, judge: str) -> None:
    if worker.strip().lower() == judge.strip().lower():
        raise HarnessError("the judge model must differ from the worker model")


def prepare_tree(cond_repo: Path, cond: str, tree: Path) -> str:
    """A depth-1 clone of one condition: no remote, no history, a local identity, a neutral branch name."""
    run(["git", "clone", "-q", "--depth", "1", "--no-local", "--branch", f"cond-{cond}", f"file://{cond_repo}", str(tree)])
    git(tree, "branch", "-m", "main")
    git(tree, "remote", "remove", "origin")
    git(tree, "config", "user.name", "agent")
    git(tree, "config", "user.email", "agent@example.invalid")
    return git(tree, "rev-parse", "HEAD").strip()


def run_agent(cmd, env, cwd, events_path, stderr_path, timeout, stdin_text=None, *, root, credentials, writable=None) -> dict:
    """Run one headless agent; stdin is closed unless a packet is supplied (Codex waits on an open stdin)."""
    cmd = isolation.command(cmd, root, credentials=credentials, writable=writable)
    with open(events_path, "w") as out, open(stderr_path, "w") as err:
        try:
            result = subprocess.run([str(part) for part in cmd], cwd=cwd, env=env, stdout=out, stderr=err, timeout=timeout,
                                    input=stdin_text, stdin=None if stdin_text is not None else subprocess.DEVNULL, text=True)
            return {"returncode": result.returncode, "timed_out": False}
        except subprocess.TimeoutExpired:
            return {"returncode": None, "timed_out": True}

