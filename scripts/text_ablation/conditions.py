"""Condition commits that differ only in text, built from a task's base commit.

A = the base tree plus the builtin skills installed as project skills,
B = domain docs only (no skills, no process or factory docs),
C = root instructions only. Which files each condition drops is data in
conditions.json; the cross-condition diff is recorded and must touch text paths only.
"""
from __future__ import annotations

import shutil
import subprocess
import tempfile
from pathlib import Path

from .common import (CONDITIONS_FILE, REPO_ROOT, HarnessError, git, matches_any, read_json, write_json)

COMMIT_MESSAGE = "edit text files"


def load_config(path=CONDITIONS_FILE) -> dict:
    config = read_json(path)
    for name, spec in config["conditions"].items():
        unknown = (set(spec["remove"]) | set(spec["except"])) - set(config["groups"])
        if unknown:
            raise HarnessError(f"condition {name} names unknown groups {sorted(unknown)}")
    return config


def is_text_path(path: str, config: dict) -> bool:
    return matches_any(path, config["text_paths"])


def removal_set(files, config: dict, condition: str) -> list[str]:
    """Tracked files the condition deletes; root instructions are never deletable."""
    spec = config["conditions"][condition]
    remove = [glob for group in spec["remove"] for glob in config["groups"][group]]
    keep = [glob for group in spec["except"] for glob in config["groups"][group]]
    doomed = sorted(path for path in files if matches_any(path, remove) and not matches_any(path, keep))
    protected = sorted(set(doomed) & set(config["root_instructions"]))
    if protected:
        raise HarnessError(f"condition {condition} would delete root instructions {protected}")
    return doomed


def non_text_paths(entries, config: dict) -> list[str]:
    """Paths in a recorded cross-condition diff that are not text paths (must be empty)."""
    return sorted(path for _status, path in entries if not is_text_path(path, config))


def _extract_archive(source_repo: Path, sha: str, dest: Path) -> None:
    producer = subprocess.Popen(["git", "-C", str(source_repo), "archive", "--format=tar", sha], stdout=subprocess.PIPE)
    consumer = subprocess.run(["tar", "-x", "-C", str(dest)], stdin=producer.stdout)
    producer.stdout.close()
    if producer.wait() != 0 or consumer.returncode != 0:
        raise HarnessError(f"could not extract {sha} from {source_repo}")


def _tracked(repo: Path, rev: str = "HEAD") -> list[str]:
    return [line for line in git(repo, "ls-tree", "-r", "--name-only", rev).split("\n") if line]


def _commit(repo: Path) -> str:
    git(repo, "add", "-f", "-A")
    git(repo, "commit", "-q", "--allow-empty", "-m", COMMIT_MESSAGE)
    return git(repo, "rev-parse", "HEAD").strip()


def _remove(repo: Path, paths) -> None:
    if not paths:
        return
    with tempfile.NamedTemporaryFile("wb", delete=False) as handle:
        handle.write(b"\0".join(path.encode() for path in paths) + b"\0")
    try:
        git(repo, "rm", "-q", "-f", "--ignore-unmatch", f"--pathspec-from-file={handle.name}", "--pathspec-file-nul")
    finally:
        Path(handle.name).unlink()


def install_skills(repo: Path, config: dict) -> int:
    """Copy every skill that has a SKILL.md into each project skill directory."""
    source = repo / config["skills_source"]
    names = sorted(entry.name for entry in source.iterdir() if (entry / "SKILL.md").is_file()) if source.is_dir() else []
    for target in config["skill_targets"]:
        for name in names:
            shutil.copytree(source / name, repo / target / name)
    return len(names)


def measure(repo: Path, rev: str, config: dict) -> dict:
    sizes = {}
    for line in git(repo, "ls-tree", "-r", "-l", rev).split("\n"):
        if line:
            meta, path = line.split("\t", 1)
            sizes[path] = int(meta.split()[3])
    text = {path: size for path, size in sizes.items() if is_text_path(path, config)}
    return {"commit": git(repo, "rev-parse", rev).strip(), "tree": git(repo, "rev-parse", f"{rev}^{{tree}}").strip(),
            "files": len(sizes), "text_files": len(text), "text_bytes": sum(text.values())}


def name_status(repo: Path, left: str, right: str) -> list[list[str]]:
    lines = git(repo, "diff", "--name-status", "--no-renames", "-z", left, right).split("\0")
    return [[lines[i], lines[i + 1]] for i in range(0, len(lines) - 1, 2)]


def build(task: dict, out_dir, config: dict | None = None, source_repo=REPO_ROOT) -> dict:
    """Build `<out_dir>/conds/<task>/repo` with branches cond-A.. and write lock.json beside it."""
    config = config or load_config()
    root = Path(out_dir) / "conds" / task["id"]
    if root.exists():
        shutil.rmtree(root)
    repo = root / "repo"
    repo.mkdir(parents=True)
    git(repo, "init", "-q", "-b", "import")
    _extract_archive(Path(source_repo), task["base_sha"], repo)
    _commit(repo)
    _remove(repo, [path for path in _tracked(repo) if matches_any(path, config["strip_in_all_conditions"])])
    common = _commit(repo)
    lock = {"task": task["id"], "base_sha": task["base_sha"], "conditions": {}, "diffs": {}}
    for name in config["conditions"]:
        git(repo, "checkout", "-q", "-B", f"cond-{name}", common)
        spec = config["conditions"][name]
        skills = install_skills(repo, config) if spec["skills"] else 0
        _remove(repo, removal_set(_tracked(repo), config, name))
        _commit(repo)
        lock["conditions"][name] = {**measure(repo, f"cond-{name}", config), "skills": skills}
        missing = [path for path in config["root_instructions"] if not _tracked_has(repo, f"cond-{name}", path)]
        if missing:
            raise HarnessError(f"condition {name} lacks root instructions {missing}")
    names = list(config["conditions"])
    for left, right in ((a, b) for i, a in enumerate(names) for b in names[i + 1:]):
        entries = name_status(repo, f"cond-{left}", f"cond-{right}")
        offending = non_text_paths(entries, config)
        if offending:
            raise HarnessError(f"conditions {left}..{right} differ outside text paths: {offending[:5]}")
        lock["diffs"][f"{left}..{right}"] = entries
    lock["text_only"] = True
    write_json(root / "lock.json", lock)
    return lock


def _tracked_has(repo: Path, rev: str, path: str) -> bool:
    return bool(git(repo, "ls-tree", rev, "--", path, check=False).strip())
