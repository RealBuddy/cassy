#!/usr/bin/env python3
"""Record compile time and peak memory of the CI suite archive build (cas-da88).

Observability only. `install` puts this file first on PATH as `cargo`. The shim
runs `cargo nextest archive` under `/usr/bin/time -v` with cargo `--timings`,
then writes wall seconds, peak RSS and the five slowest crates to the job
summary. Every other cargo call passes straight through. The shim returns the
archive build's own exit status; any measurement failure is swallowed.

One shim covers both archive builds of the job: the literal `cargo nextest
archive` step and the one scripts/ci-test-impact.py runs for a selection.
Peak RSS is the largest single process (GNU time reports RUSAGE_CHILDREN).
"""
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

SELF = Path(__file__).resolve()
TIME = "/usr/bin/time"


def work_dir():
    return Path(os.environ.get("RUNNER_TEMP") or "/tmp") / "archive-measure"


def install():
    try:
        shim = work_dir() / "bin"
        shim.mkdir(parents=True, exist_ok=True)
        (shim / "cargo").unlink(missing_ok=True)
        (shim / "cargo").symlink_to(SELF)
        with open(os.environ["GITHUB_PATH"], "a") as handle:
            handle.write(f"{shim}\n")
    except (OSError, KeyError) as error:
        print(f"::notice title=archive measurement::not installed: {error}")


def top_crates(html, count=5):
    """Seconds per crate from the UNIT_DATA array cargo embeds in its report."""
    text = html.read_text(errors="replace")
    mark = "const UNIT_DATA ="
    units, _ = json.JSONDecoder().raw_decode(text[text.index(mark) + len(mark):].lstrip())
    seconds = {}
    for unit in units:
        crate = f"{unit['name']} {unit.get('version', '')}".strip()
        seconds[crate] = seconds.get(crate, 0.0) + float(unit["duration"])
    return sorted(seconds.items(), key=lambda item: -item[1])[:count]


def report(number, status, wall, time_log, timings, measured):
    out = work_dir()
    kilobytes = re.search(r"Maximum resident set size \(kbytes\): (\d+)", time_log.read_text() if measured else "")
    memory = f"{int(kilobytes.group(1)) / 1048576:.2f} GB" if kilobytes else "unavailable"
    lines = [f"\n### Suite archive build measurement #{number}\n",
             f"- Wall: **{wall:.0f} s**; peak RSS of the largest process: **{memory}**; exit {status}"]
    html = timings / "cargo-timing.html"
    try:
        shutil.copy(html, out / f"run{number}-cargo-timing.html")
        rows = top_crates(html)
        lines += ["- Top 5 crates by compile time:\n", "| Crate | Seconds |", "| --- | ---: |"]
        lines += [f"| {crate} | {seconds:.1f} |" for crate, seconds in rows]
    except (OSError, ValueError, KeyError, TypeError) as error:
        lines.append(f"- No readable cargo timings report: {error!r}")
    text = "\n".join(lines) + "\n"
    print(text)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as handle:
            handle.write(text)


def shim(args):
    here = [d for d in os.environ.get("PATH", "").split(os.pathsep) if (Path(d) / "cargo").resolve() != SELF]
    env = {**os.environ, "PATH": os.pathsep.join(here)}
    if args[:2] != ["nextest", "archive"]:
        os.execvpe("cargo", ["cargo", *args], env)
    out = work_dir()
    number = 1
    try:
        out.mkdir(parents=True, exist_ok=True)
        number = len(list(out.glob("run*.time"))) + 1
    except OSError:
        pass
    time_log = out / f"run{number}.time"
    timings = Path(env.get("CARGO_TARGET_DIR") or "target") / "cargo-timings"
    measured = os.access(TIME, os.X_OK)
    command = [*([TIME, "-v", "-o", str(time_log)] if measured else []),
               "cargo", "nextest", "archive", "--timings", *args[2:]]
    started = time.monotonic()
    status = subprocess.run(command, env=env).returncode
    wall = time.monotonic() - started
    try:
        report(number, status, wall, time_log, timings, measured)
    except Exception as error:  # observability must never change the build's result
        print(f"::notice title=archive measurement::report failed: {error!r}")
    # target/ is cached on main; reports must not pile up in it run after run.
    shutil.rmtree(timings, ignore_errors=True)
    sys.exit(status if status >= 0 else 128 - status)


if __name__ == "__main__":
    if Path(sys.argv[0]).name == "cargo":
        shim(sys.argv[1:])
    elif sys.argv[1:] == ["install"]:
        install()
    else:
        sys.exit("usage: ci-archive-measure.py install")
