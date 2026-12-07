"""Shared helpers: subprocess, git, json and hashing. Standard library only."""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

PACKAGE_DIR = Path(__file__).resolve().parent
TASKS_DIR = PACKAGE_DIR / "tasks"
CONDITIONS_FILE = PACKAGE_DIR / "conditions.json"
REPO_ROOT = PACKAGE_DIR.parent.parent

# Fixed identity and dates: condition commits are reproducible and carry no label.
GIT_ENV = {
    "GIT_AUTHOR_NAME": "eval", "GIT_AUTHOR_EMAIL": "eval@example.invalid",
    "GIT_COMMITTER_NAME": "eval", "GIT_COMMITTER_EMAIL": "eval@example.invalid",
    "GIT_AUTHOR_DATE": "2026-01-01T00:00:00Z", "GIT_COMMITTER_DATE": "2026-01-01T00:00:00Z",
    "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_LITERAL_PATHSPECS": "1",
}
GIT_FLAGS = ["-c", "commit.gpgsign=false", "-c", "core.quotepath=off"]


class HarnessError(RuntimeError):
    """A refusal the operator can act on; the message names the cause."""


def run(cmd, cwd=None, env=None, input_text=None, timeout=None, check=True) -> subprocess.CompletedProcess:
    result = subprocess.run([str(part) for part in cmd], cwd=cwd, env=env, input=input_text, capture_output=True,
                            text=True, errors="replace", timeout=timeout)
    if check and result.returncode != 0:
        raise HarnessError(f"{' '.join(str(p) for p in cmd[:4])} failed ({result.returncode}): {result.stderr.strip()[-400:]}")
    return result


def git(repo, *args, check=True) -> str:
    env = {**os.environ, **GIT_ENV}
    return run(["git", *GIT_FLAGS, *args], cwd=repo, env=env, check=check).stdout


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    return sha256_bytes(Path(path).read_bytes())


def read_json(path):
    return json.loads(Path(path).read_text())


def write_json(path, value) -> None:
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def glob_to_regex(pattern: str) -> re.Pattern:
    """`**/` spans directories (including none), `**` spans anything, `*` stays in one segment."""
    out, i = "", 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out, i = out + "(?:.*/)?", i + 3
        elif pattern.startswith("**", i):
            out, i = out + ".*", i + 2
        elif pattern[i] == "*":
            out, i = out + "[^/]*", i + 1
        elif pattern[i] == "?":
            out, i = out + "[^/]", i + 1
        else:
            out, i = out + re.escape(pattern[i]), i + 1
    return re.compile(out + r"\Z")


def matches_any(path: str, patterns) -> bool:
    return any(glob_to_regex(pattern).match(path) for pattern in patterns)
