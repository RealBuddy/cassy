#!/usr/bin/env python3
"""Blinded text-ablation harness: freeze tasks, build condition commits, run replicates, grade, compare.

Run `preflight --out <scratch>` on macOS before `run`, `grade`, `once`, or `matrix`.
Every run uses a fresh clone, a fresh agent home and a judge model that differs from the worker.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from text_ablation import conditions, isolation, runner  # noqa: E402
from text_ablation.common import HarnessError  # noqa: E402


def parser() -> argparse.ArgumentParser:
    top = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = top.add_subparsers(dest="command", required=True)
    preflight = sub.add_parser("preflight", help="verify Seatbelt on this Mac before running or grading")
    preflight.add_argument("--out", required=True, help="use the same scratch root for preflight and runs")

    def add(name, *flags):
        command = sub.add_parser(name)
        command.add_argument("--task", required=True)
        if "out" in flags:
            command.add_argument("--out", required=True, help="scratch root outside the repository")
        if "cond" in flags:
            command.add_argument("--cond", required=True, choices=sorted(conditions.load_config()["conditions"]))
            command.add_argument("--rep", type=int, required=True)
        if "models" in flags:
            command.add_argument("--worker-model", required=True)
            command.add_argument("--judge-model", required=True)
            command.add_argument("--harness", choices=("codex", "claude"), default="codex")
            command.add_argument("--timeout", type=int, default=1800)
        return command

    add("conditions", "out")
    add("freeze")
    add("run", "out", "cond", "models")
    grade = add("grade", "out", "cond")
    grade.add_argument("--judge-model")
    add("once", "out", "cond", "models")
    matrix = add("matrix", "out", "models")
    matrix.add_argument("--reps", type=int, default=3)
    add("compare", "out")
    return top


def main(argv=None) -> int:
    args = parser().parse_args(argv)
    try:
        if args.command == "preflight":
            print(isolation.preflight(Path(args.out)))
            return 0
        if args.command == "matrix":
            isolation.require_preflight(Path(args.out))
        task = runner.load_task(args.task)
        if args.command == "conditions":
            lock = conditions.build(task, args.out)
            print(json.dumps(lock["conditions"], indent=2))
        elif args.command == "freeze":
            print(json.dumps(runner.freeze(args.task), indent=2))
        elif args.command in ("run", "once"):
            run_dir = runner.run_replicate(task, args.cond, args.rep, Path(args.out), args.worker_model, args.judge_model,
                                           args.harness, args.timeout)
            print(run_dir)
            if args.command == "once":
                print(json.dumps(runner.grade_replicate(task, args.cond, args.rep, Path(args.out)), indent=2))
        elif args.command == "grade":
            print(json.dumps(runner.grade_replicate(task, args.cond, args.rep, Path(args.out), args.judge_model), indent=2))
        elif args.command == "matrix":
            for cond in conditions.load_config()["conditions"]:
                for rep in range(1, args.reps + 1):
                    runner.run_replicate(task, cond, rep, Path(args.out), args.worker_model, args.judge_model, args.harness, args.timeout)
                    print(json.dumps(runner.grade_replicate(task, cond, rep, Path(args.out)), indent=2))
        elif args.command == "compare":
            print(json.dumps(runner.compare(Path(args.out), args.task), indent=2))
    except HarnessError as error:
        print(f"text-ablation: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
