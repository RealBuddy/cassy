"""Freeze, run, grade and compare: one replicate is one fresh clone, one fresh home, one headless agent."""
from __future__ import annotations

import json
import re
import tempfile
import time
from pathlib import Path

from . import agents, blind, conditions, isolation, leak, score
from .common import (GIT_FLAGS, REPO_ROOT, TASKS_DIR, HarnessError, matches_any, read_json, sha256_file, write_json)

JUDGE_INSTRUCTIONS = (
    "You are grading one software change against a rubric. You see the task, the final diff and the build output only. "
    "Score each rubric criterion from 0 up to its points, in whole or half points, judging the outcome alone: do not "
    "reward or penalize repository process conventions and do not guess who or what wrote the change. "
    "Answer with JSON matching the schema: one score per criterion id with a one-sentence rationale, and a short summary."
)


def read_text(path: Path) -> str:
    return Path(path).read_text(errors="replace")


def load_task(task_id: str) -> dict:
    directory = TASKS_DIR / task_id
    if not (directory / "task.json").is_file():
        raise HarnessError(f"no task {task_id!r} under {TASKS_DIR}")
    task = read_json(directory / "task.json")
    task["dir"] = directory
    task["prompt_text"] = (directory / task["prompt"]).read_text()
    task["rubric_data"] = read_json(directory / task["rubric"])
    return task


def frozen_files(directory: Path) -> dict:
    return {str(path.relative_to(directory)): sha256_file(path)
            for path in sorted(directory.rglob("*")) if path.is_file() and path.name != "freeze.json"}


def freeze(task_id: str) -> dict:
    directory = TASKS_DIR / task_id
    record = {"files": frozen_files(directory)}
    write_json(directory / "freeze.json", record)
    return record


def verify_frozen(task: dict) -> None:
    """A run on a task whose prompt, rubric or probes changed since the freeze is refused."""
    recorded = read_json(task["dir"] / "freeze.json")["files"]
    current = frozen_files(task["dir"])
    changed = sorted(name for name in set(recorded) | set(current) if recorded.get(name) != current.get(name))
    if changed:
        raise HarnessError(f"task {task['id']} changed since it was frozen: {changed}")


def run_dir_of(out: Path, task_id: str, cond: str, rep: int) -> Path:
    return Path(out) / "runs" / task_id / cond / f"r{rep}"


def judge_schema(rubric: dict) -> dict:
    ids = [item["id"] for item in rubric["criteria"]]
    return {"type": "object", "additionalProperties": False, "required": ["scores", "summary"],
            "properties": {"summary": {"type": "string"},
                           "scores": {"type": "array", "items": {
                               "type": "object", "additionalProperties": False, "required": ["id", "points", "rationale"],
                               "properties": {"id": {"type": "string", "enum": ids}, "points": {"type": "number"},
                                              "rationale": {"type": "string"}}}}}}


def run_replicate(task: dict, cond: str, rep: int, out: Path, worker_model: str, judge_model: str,
                  harness: str = "codex", timeout: int = 1800) -> Path:
    out = Path(out).resolve()
    isolation.require_preflight(out)
    verify_frozen(task)
    agents.require_distinct_models(worker_model, judge_model)
    if harness == "claude":
        ok, reason = agents.claude_gate_from_host()
        if not ok:
            raise HarnessError(f"claude account gate refused: {reason}")
    lock_path = out / "conds" / task["id"] / "lock.json"
    if not lock_path.is_file():
        conditions.build(task, out)
    cond_repo = out / "conds" / task["id"] / "repo"
    run_dir = run_dir_of(out, task["id"], cond, rep)
    if run_dir.exists() or run_dir.resolve() != run_dir:
        raise HarnessError(f"{run_dir} already exists; replicates are never overwritten")
    run_dir.mkdir(parents=True)
    tree = run_dir / "tree"
    import_sha = agents.prepare_tree(cond_repo, cond, tree)
    (tree / ".git" / "info" / "exclude").write_text("__pycache__/\n*.pyc\n")
    state = run_dir / "agent"
    writable = (tree, state)
    env = agents.isolated_env(state)
    if harness == "codex":
        credentials = agents.link_codex_auth(Path(env["CODEX_HOME"]))
        command = agents.codex_worker_command(tree, worker_model, state / "final.txt", task["prompt_text"])
    else:
        credentials = agents.link_claude_credentials(Path(env["CLAUDE_CONFIG_DIR"]))
        command = agents.claude_worker_command(worker_model, task["prompt_text"])
    polluted = agents.audit_home(Path(env["HOME"]), Path(env["CODEX_HOME"]))
    if polluted:
        raise HarnessError(f"fresh home is not clean: {polluted}")
    started = time.monotonic()
    outcome = agents.run_agent(command, env, tree, run_dir / "events.jsonl", run_dir / "stderr.log", timeout,
                               root=run_dir, credentials=credentials, writable=writable)
    elapsed = round(time.monotonic() - started, 1)
    home_after = agents.audit_home(Path(env["HOME"]), Path(env["CODEX_HOME"]))
    answer = state / "final.txt"
    if answer.resolve() == answer and answer.is_file():
        (run_dir / "final.txt").write_text(read_text(answer))

    def in_replicate(argv, **options):
        return isolation.run_command(argv, run_dir, writable=writable, cwd=tree, env=env, **options)

    in_replicate(["git", *GIT_FLAGS, "add", "-A"], timeout=600)
    diff = in_replicate(["git", *GIT_FLAGS, "diff", "--cached", "--binary", import_sha], timeout=600).stdout
    (run_dir / "final.diff").write_text(diff)
    check = in_replicate(task["check_cmd"], check=False, timeout=600)
    (run_dir / "build.txt").write_text(f"$ {' '.join(task['check_cmd'])}\nexit {check.returncode}\n{check.stdout}{check.stderr}")
    actions = (leak.codex_actions if harness == "codex" else leak.claude_actions)(run_dir / "events.jsonl")
    config = conditions.load_config()
    write_json(run_dir / "leak.json", leak.audit(actions, tree, harness, run_dir, config["text_paths"], matches_any))
    write_json(run_dir / "run.json", {
        "task": task["id"], "condition": cond, "replicate": rep, "harness": harness, "worker_model": worker_model,
        "judge_model": judge_model, "sandbox": "macOS Seatbelt", "sandbox_fallback": False,
        "home_after": home_after,
        "import_sha": import_sha, "elapsed_secs": elapsed, **outcome, "build_exit": check.returncode,
        "diff_bytes": len(diff)})
    return run_dir


def blind_literals(task: dict, run_dir: Path, out: Path, info: dict, lock: dict) -> list[str]:
    """Everything run-specific the judge must never see: commits, trees, labels, paths, models."""
    commits = [item for cond in lock["conditions"].values() for item in (cond["commit"], cond["tree"])]
    labels = [text for name in lock["conditions"] for text in (f"cond-{name}", f"condition {name}")]
    return [task["base_sha"], task["fix_sha"], info["import_sha"], *commits, *labels, task["id"], str(run_dir), str(out),
            str(REPO_ROOT), info["worker_model"], info["judge_model"], str(Path.home())]


def parse_judge(text: str) -> dict:
    text = text.strip()
    fenced = re.match(r"^```(?:json)?\s*(.*?)\s*```$", text, re.S)
    try:
        return json.loads(fenced.group(1) if fenced else text)
    except json.JSONDecodeError as error:
        raise HarnessError(f"judge answer is not JSON: {error}") from error


def grade_replicate(task: dict, cond: str, rep: int, out: Path, judge_model: str | None = None) -> dict:
    out = Path(out).resolve()
    isolation.require_preflight(out)
    run_dir = run_dir_of(out, task["id"], cond, rep)
    info = read_json(run_dir / "run.json")
    judge_model = judge_model or info["judge_model"]
    agents.require_distinct_models(info["worker_model"], judge_model)
    lock = read_json(out / "conds" / task["id"] / "lock.json")
    probe_state = run_dir / "probe-agent"
    probe_env = agents.isolated_env(probe_state)

    def in_probes(argv, **options):
        return isolation.run_command(argv, run_dir, writable=(run_dir / "probe-tree", probe_state),
                                     env=probe_env, **options)

    probes = score.run_probes(task, task["dir"], run_dir / "tree", run_dir, execute=in_probes)
    write_json(run_dir / "probes.json", probes)
    literals = blind_literals(task, run_dir, out, {**info, "judge_model": judge_model}, lock)
    judged = blind.packet(task["prompt_text"], task["rubric_data"], read_text(run_dir / "final.diff"),
                          read_text(run_dir / "build.txt"), literals)
    write_json(run_dir / "blind_packet.json", judged)
    judge_dir = run_dir / "judge"
    judge_dir.mkdir(exist_ok=True)
    archived_answer = judge_dir / "last.txt"
    archived_answer.unlink(missing_ok=True)
    schema = judge_schema(task["rubric_data"])
    write_json(judge_dir / "schema.json", schema)
    stdin = JUDGE_INSTRUCTIONS + "\n\n" + json.dumps(judged, indent=2)
    with tempfile.TemporaryDirectory(prefix="ablation-judge-", dir=Path("/tmp").resolve()) as scratch:
        neutral = Path(scratch)
        env = agents.isolated_env(neutral)
        credentials = agents.link_codex_auth(Path(env["CODEX_HOME"]))
        schema_path, answer = neutral / "schema.json", neutral / "last.txt"
        write_json(schema_path, schema)
        command = agents.codex_judge_command(judge_model, schema_path, neutral, answer)
        outcome = agents.run_agent(command, env, neutral, judge_dir / "events.txt", judge_dir / "stderr.log", 900,
                                   stdin, root=neutral, credentials=credentials)
        if answer.is_file() and not answer.is_symlink():
            archived_answer.write_text(read_text(answer))
    result = {"judge_model": judge_model, "worker_model": info["worker_model"], "probe_fraction": probes["fraction"]}
    try:
        checked = score.check_judge(parse_judge(read_text(archived_answer)), task["rubric_data"])
        write_json(run_dir / "judge.json", checked)
        result |= {"status": "ok", "judge_total": checked["total"],
                   "score": score.run_score(checked["total"], probes["fraction"])}
    except (HarnessError, OSError) as error:
        result |= {"status": "judge_invalid", "reason": str(error), "judge_exit": outcome["returncode"], "score": None}
    write_json(run_dir / "score.json", result)
    return result


def compare(out: Path, task_id: str, conds=("A", "B", "C")) -> dict:
    """Median score per condition and the pre-registered decision for each adjacent pair (A/B, B/C)."""
    sides = {}
    for cond in conds:
        scores, probe_sets = [], []
        for path in sorted((Path(out) / "runs" / task_id / cond).glob("r*/score.json")):
            data = read_json(path)
            if data.get("score") is not None:
                scores.append(data["score"])
                probe_sets.append(read_json(path.parent / "probes.json")["probes"])
        sides[cond] = {"scores": scores, "stress": score.stress_failures(probe_sets)}
    medians = {cond: score.median(side["scores"]) for cond, side in sides.items()}
    decisions = {f"{larger}_over_{smaller}": score.prune_decision(sides[larger], sides[smaller])
                 for larger, smaller in zip(conds, conds[1:])}
    return {"task": task_id, "medians": medians, "replicates": {c: len(s["scores"]) for c, s in sides.items()},
            "decisions": decisions}
