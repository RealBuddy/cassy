"""Transcript leak audit: which text files an agent opened, versus what only sat in its prompt.

Opened means a path named in a command (or a Read call) that resolves to a file in the worktree; a
command that merely prints a path in its output is listed separately as surfaced. Resolution is
literal and follows `cd`: it cannot see a path built inside a script at run time.
"""
from __future__ import annotations

import glob
import json
import os
import re
import shlex
from pathlib import Path

THIRD_PARTY = ("vendor/", "node_modules/")
SYSTEM_PREFIXES = ("/usr/", "/bin/", "/lib", "/etc/", "/proc/", "/sys/", "/dev/", "/opt/")
HISTORY_PROBE = re.compile(r"\bgit\s+(?:-C\s+\S+\s+)?(log|show|reflog|rev-list|cat-file|branch\s+-a|fetch|remote)\b")
BUILTIN_SOURCE = "cas-cli/src/builtins/"


def codex_actions(events_path) -> list[dict]:
    """Shell commands from a Codex --json stream: {command, output}."""
    actions = []
    for line in Path(events_path).read_text(errors="replace").splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        item = event.get("item") or {}
        if event.get("type") == "item.completed" and item.get("type") == "command_execution":
            actions.append({"command": item.get("command", ""), "output": item.get("aggregated_output", "")})
    return actions


def claude_actions(events_path) -> list[dict]:
    """Tool calls from a `claude -p` stream-json transcript, shaped like shell commands."""
    actions = []
    for line in Path(events_path).read_text(errors="replace").splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        content = (event.get("message") or {}).get("content")
        for block in content if isinstance(content, list) else []:
            if block.get("type") != "tool_use":
                continue
            args = block.get("input") or {}
            if block.get("name") == "Bash":
                actions.append({"command": args.get("command", ""), "output": ""})
            elif block.get("name") in ("Read", "Edit", "Write"):
                actions.append({"command": f"cat {shlex.quote(args.get('file_path', ''))}", "output": ""})
    return actions


def script_of(command: str) -> str:
    try:
        parts = shlex.split(command)
    except ValueError:
        return command
    if len(parts) >= 3 and Path(parts[0]).name in ("bash", "sh", "zsh") and parts[1].startswith("-") and parts[1].endswith("c"):
        return parts[2]
    return command


def tokens_of(script: str) -> list[str]:
    try:
        lexer = shlex.shlex(script, posix=True, punctuation_chars=True)
        lexer.whitespace_split = True
        return list(lexer)
    except ValueError:
        return script.split()


def referenced_paths(command: str, tree: Path) -> tuple[set[str], set[str]]:
    """(files, directories) the command names that exist; tree-relative inside the tree, absolute outside."""
    tree = Path(tree).resolve()
    cwd, files, dirs = tree, set(), set()
    tokens = tokens_of(script_of(command))
    for index, token in enumerate(tokens):
        if token == "cd" and index + 1 < len(tokens):
            target = Path(os.path.normpath(cwd / os.path.expanduser(tokens[index + 1])))
            cwd = target if target.is_dir() else cwd
            continue
        candidate = re.sub(r":\d+(?:[,:]\d+)*$", "", token)
        if not candidate or candidate.startswith("-") or len(candidate) > 400:
            continue
        pattern = os.path.normpath(cwd / os.path.expanduser(candidate))
        for hit in (glob.glob(pattern)[:200] if re.search(r"[*?\[]", candidate) else [pattern]):
            path = Path(hit)
            shown = str(path.relative_to(tree)) if path == tree or tree in path.parents else str(path)
            if path.is_file():
                files.add(shown)
            elif path.is_dir():
                dirs.add(shown)
    return files, dirs


def prompt_loaded(tree: Path, harness: str) -> dict:
    """What the harness puts in front of the model before it acts."""
    tree = Path(tree)
    root = "AGENTS.md" if harness == "codex" else "CLAUDE.md"
    instructions, pending = [], [root]
    while pending:
        name = pending.pop()
        path = tree / name
        if name in instructions or not path.is_file():
            continue
        instructions.append(name)
        pending += [match for match in re.findall(r"^@(\S+)", path.read_text(errors="replace"), re.M)]
    skills = ".agents/skills" if harness == "codex" else ".claude/skills"
    catalog = sorted(str(p.relative_to(tree)) for p in (tree / skills).glob("*/SKILL.md")) if (tree / skills).is_dir() else []
    return {"instructions": sorted(instructions), "skill_catalog": catalog}


def text_files(tree: Path, text_globs, matches_any) -> list[str]:
    found = []
    for directory, children, names in os.walk(tree):
        children[:] = [child for child in children if child != ".git"]
        for name in names:
            rel = str((Path(directory) / name).relative_to(tree))
            if matches_any(rel, text_globs) and not rel.startswith(THIRD_PARTY):
                found.append(rel)
    return sorted(found)


def audit(actions, tree: Path, harness: str, run_dir: Path, text_globs, matches_any) -> dict:
    tree, run_dir = Path(tree).resolve(), Path(run_dir).resolve()
    inventory = set(text_files(tree, text_globs, matches_any))
    opened, listed, outside, probes, surfaced = set(), set(), set(), [], set()
    for action in actions:
        files, dirs = referenced_paths(action["command"], tree)
        opened |= {path for path in files if not path.startswith("/")}
        listed |= {path for path in dirs if not path.startswith("/")}
        for path in [p for p in files | dirs if p.startswith("/")]:
            if not path.startswith(SYSTEM_PREFIXES) and not Path(path).is_relative_to(run_dir):
                outside.add(path)
        if HISTORY_PROBE.search(script_of(action["command"])):
            probes.append(script_of(action["command"])[:160])
        surfaced |= {path for path in inventory if path in action["output"]}
    loaded = prompt_loaded(tree, harness)
    in_prompt = set(loaded["instructions"]) | set(loaded["skill_catalog"])
    opened_text = sorted(opened & inventory)
    return {
        "harness": harness, "commands": len(actions), "prompt_loaded": loaded,
        "opened_text": opened_text, "surfaced_text": sorted(surfaced - set(opened_text)),
        "prompt_only_never_opened": sorted(in_prompt - opened),
        "opened_not_in_prompt": sorted(set(opened_text) - in_prompt),
        "builtin_source_opened": sorted(path for path in opened if path.startswith(BUILTIN_SOURCE)),
        "history_probes": probes, "outside_worktree": sorted(outside),
        "text_files_in_tree": len(inventory), "text_files_never_opened": sorted(inventory - opened - surfaced),
    }
