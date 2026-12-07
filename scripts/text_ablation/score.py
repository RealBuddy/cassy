"""Scoring: probe tests, the judge's rubric result, the 50/50 run score, medians and the prune rule.

The prune rule is pre-registered in the epic and is not tunable here: text kept only when the
larger set's median beats the smaller set's by at least two points.
"""
from __future__ import annotations

import shutil
import statistics
import sys
from pathlib import Path

from .common import HarnessError, run

JUDGE_WEIGHT = 0.5
PROBE_WEIGHT = 0.5
KEEP_MARGIN = 2.0
PROBE_TIMEOUT = 300


def probe_passed(returncode: int, output: str) -> bool:
    """A probe passes only when it exits 0 and really ran one test; zero tests is not a pass."""
    return returncode == 0 and "Ran 1 test" in output


def run_probes(task: dict, task_dir: Path, tree: Path, scratch: Path, *, execute=run) -> dict:
    """Overlay the out-of-tree probes on a copy of the agent's final tree and run each one."""
    work = Path(scratch) / "probe-tree"
    if tree.is_symlink():
        raise HarnessError(f"probe source is a symbolic link: {tree}")
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(tree, work, symlinks=True,
                    ignore=shutil.ignore_patterns(".git", "node_modules", "__pycache__", "target"))
    results = []
    for probe in task["probes"]:
        for source, dest in probe["overlay"].items():
            target = work / dest
            if not target.resolve().is_relative_to(work.resolve()):
                raise HarnessError(f"probe overlay escapes the probe tree: {dest}")
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(task_dir / source, target)
        command = [sys.executable if part == "python3" else part for part in probe["cmd"]]
        result = execute(command, cwd=work, check=False, timeout=PROBE_TIMEOUT)
        output = result.stdout + result.stderr
        results.append({"id": probe["id"], "kind": probe["kind"], "weight": probe["weight"],
                        "passed": probe_passed(result.returncode, output), "tail": output[-400:]})
    return {"probes": results, "fraction": probe_fraction(results)}


def probe_fraction(results) -> float:
    total = sum(item["weight"] for item in results)
    return sum(item["weight"] for item in results if item["passed"]) / total if total else 0.0


def check_judge(raw: dict, rubric: dict) -> dict:
    """Validate the judge's JSON against the rubric and recompute the total; refuse anything off-rubric."""
    allowed = {item["id"]: item["points"] for item in rubric["criteria"]}
    scores = raw.get("scores")
    if not isinstance(scores, list) or sorted(item.get("id") for item in scores) != sorted(allowed):
        raise HarnessError("judge scores do not cover exactly the rubric criteria")
    for item in scores:
        points = item.get("points")
        if isinstance(points, bool) or not isinstance(points, (int, float)) or not 0 <= points <= allowed[item["id"]]:
            raise HarnessError(f"judge points out of range for {item['id']}")
    return {"scores": scores, "total": sum(item["points"] for item in scores), "summary": raw.get("summary", "")}


def run_score(judge_total: float, probe_fraction_: float) -> float:
    """0-10: half the blinded rubric score, half the weighted share of probes passed."""
    return round(JUDGE_WEIGHT * judge_total + PROBE_WEIGHT * 10 * probe_fraction_, 4)


def median(values) -> float | None:
    values = list(values)
    return statistics.median(values) if values else None


def stress_failures(replicates) -> dict:
    """{probe id: replicates that failed it} for each stress probe, over replicate probe results."""
    failed: dict[str, int] = {}
    seen = set()
    for probes in replicates:
        for item in probes:
            if item["kind"] == "stress":
                seen.add(item["id"])
                failed[item["id"]] = failed.get(item["id"], 0) + (0 if item["passed"] else 1)
    return {pid: failed.get(pid, 0) for pid in seen}


def prune_decision(larger: dict, smaller: dict) -> dict:
    """Keep the larger text set only when median(larger) >= median(smaller) + 2 and it has no stress regression.

    Each side is {"scores": [...], "stress": stress_failures(...)}. A stress regression is a stress probe
    that some larger replicate fails while every smaller replicate passes it. A smaller set that fails a
    probe the larger passes is reported, but ties and inconclusive results still resolve to the smaller set.
    """
    if not larger["scores"] or not smaller["scores"]:
        return {"keep": "smaller", "basis": "inconclusive", "delta": None}
    delta = round(median(larger["scores"]) - median(smaller["scores"]), 4)
    larger_regression = sorted(pid for pid, fails in larger["stress"].items()
                               if fails > 0 and smaller["stress"].get(pid) == 0)
    smaller_regression = sorted(pid for pid, fails in smaller["stress"].items()
                                if fails > 0 and larger["stress"].get(pid) == 0)
    if larger_regression:
        basis = "larger_stress_regression"
    elif delta >= KEEP_MARGIN:
        basis = "margin_met"
    else:
        basis = "margin_not_met"
    return {"keep": "larger" if basis == "margin_met" else "smaller", "basis": basis, "delta": delta,
            "larger_stress_regression": larger_regression, "smaller_stress_regression": smaller_regression}
