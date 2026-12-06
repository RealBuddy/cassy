"""Agent adapters: isolated environment, Codex and Claude command lines, the Claude account gate.

Codex is the verified path on this host. The Claude path (`claude -p`) is built to the same shape and
gated on the account rules in the cli-routing skill; it has never been executed here.
"""
from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
from pathlib import Path

from .common import HarnessError, git, run

FORBIDDEN_HOME_NAMES = {"AGENTS.md", "CLAUDE.md", "skills", "hooks.json", "hooks.toml", "memories", "rules", "agents"}
CODEX_AUTH = Path.home() / ".codex" / "auth.json"
CLAUDE_CREDENTIALS = Path.home() / ".claude" / ".credentials.json"


def isolated_env(run_dir: Path) -> dict:
    """A scrubbed environment: no inherited variables, a fresh home, no git identity or config."""
    home, codex_home, tmp = run_dir / "home", run_dir / "codex_home", run_dir / "tmp"
    for path in (home, codex_home, tmp):
        path.mkdir(parents=True, exist_ok=True)
    return {"PATH": "/usr/local/bin:/usr/bin:/bin", "HOME": str(home), "CODEX_HOME": str(codex_home),
            "CLAUDE_CONFIG_DIR": str(home / ".claude"), "TERM": "dumb", "LANG": "C.UTF-8", "TMPDIR": str(tmp),
            "PYTHONDONTWRITEBYTECODE": "1", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


def link_codex_auth(codex_home: Path, auth: Path = CODEX_AUTH) -> None:
    """The only thing a fresh Codex home holds: a link to the login."""
    if not auth.is_file():
        raise HarnessError(f"no Codex login at {auth}")
    link = codex_home / "auth.json"
    if not link.exists() and not link.is_symlink():
        link.symlink_to(auth)


def link_claude_credentials(config_dir: Path, credentials: Path = CLAUDE_CREDENTIALS) -> None:
    config_dir.mkdir(parents=True, exist_ok=True)
    (config_dir.parent / ".claude.json").write_text(json.dumps({"hasCompletedOnboarding": True}))
    if credentials.is_file() and not (config_dir / ".credentials.json").exists():
        (config_dir / ".credentials.json").symlink_to(credentials)


def audit_home(*homes: Path) -> list[str]:
    """Names under a fresh home that would load user-level instructions, skills, hooks or memory."""
    found = []
    for home in homes:
        for path in sorted(Path(home).rglob("*")):
            if path.name in FORBIDDEN_HOME_NAMES:
                found.append(str(path.relative_to(home)))
    return found


def sandbox_probe() -> str:
    """Codex's workspace-write sandbox needs bwrap user namespaces; fall back openly when they are blocked."""
    if shutil.which("bwrap"):
        if subprocess.run(["bwrap", "--ro-bind", "/", "/", "true"], capture_output=True).returncode == 0:
            return "workspace-write"
    return "danger-full-access"


def codex_worker_command(tree, model, sandbox, last_path, prompt) -> list[str]:
    return ["codex", "exec", "--ephemeral", "--json", "-s", sandbox, "-C", str(tree), "-m", model,
            "-c", "skills.bundled.enabled=false", "-o", str(last_path), prompt]


def codex_judge_command(model, schema_path, workdir, last_path) -> list[str]:
    """The judge reads its packet from stdin and may not touch anything."""
    return ["codex", "exec", "--ephemeral", "--output-schema", str(schema_path), "-s", "read-only",
            "--skip-git-repo-check", "-m", model, "-C", str(workdir), "-o", str(last_path), "-"]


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


def run_agent(cmd, env, cwd, events_path, stderr_path, timeout, stdin_text=None) -> dict:
    """Run one headless agent; stdin is closed unless a packet is supplied (Codex waits on an open stdin)."""
    with open(events_path, "w") as out, open(stderr_path, "w") as err:
        try:
            result = subprocess.run([str(part) for part in cmd], cwd=cwd, env=env, stdout=out, stderr=err, timeout=timeout,
                                    input=stdin_text, stdin=None if stdin_text is not None else subprocess.DEVNULL, text=True)
            return {"returncode": result.returncode, "timed_out": False}
        except subprocess.TimeoutExpired:
            return {"returncode": None, "timed_out": True}


def last_message(events_path: Path) -> str:
    """Final agent message from a Codex --json event stream."""
    text = ""
    for line in Path(events_path).read_text(errors="replace").splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        item = event.get("item") or {}
        if event.get("type") == "item.completed" and item.get("type") == "agent_message":
            text = item.get("text", text)
    return text
