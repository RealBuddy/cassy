#!/usr/bin/env python3
"""Fail a delivery that drops a workflow job or moves steps between jobs undeclared.

cas-28f7 deleted ci.yml's docs-lint job header. Its steps silently joined the
job above, and scheduled and manual runs broke (`git merge-base '' HEAD`).
Compare the changed `.github/workflows/*.yml` files, as one job graph keyed by
workflow file and job, between the delivery base and the working tree:

- a job that existed at the base and is gone is a removed job;
- a step (same content) whose owning job changed, in one workflow file or from
  one workflow file to another, is a moved step.

Both fail unless a changelog fragment the delivery adds or edits declares them,
one line each (an HTML comment keeps it out of the rendered notes):

    <!-- ci-jobs-removed: docs-lint, ci.yml:macos-check -->
    <!-- ci-steps-moved: docs-lint -->

A name is a job id, bare or as `<workflow file>:<job id>`; `ci-steps-moved:`
names the job the steps left. actionlint runs in the same check whenever a
workflow or `.github/actionlint.yaml` changed.

Usage: check-workflow-job-graph.py [--base <ref>]   (default HEAD^)
  CAS_ACTIONLINT        actionlint command to use instead of the pinned release
  CAS_ACTIONLINT_CACHE  where the pinned release is cached (default ~/.cache/cas)
Exit: 0 clean, 1 findings (or actionlint could not be obtained).
"""

import argparse
import collections
import hashlib
import io
import json
import os
import platform
import re
import shlex
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

from ci_download import retry_download

WORKFLOWS = ".github/workflows"
ACTIONLINT_CONFIG = ".github/actionlint.yaml"
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
DECLARATION = re.compile(r"^\s*(?:<!--\s*)?(ci-jobs-removed|ci-steps-moved):(.*?)(?:-->)?\s*$")

# https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_checksums.txt
ACTIONLINT_VERSION = "1.7.12"
ACTIONLINT_SHA256 = {
    ("linux", "amd64"): "8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8",
    ("linux", "arm64"): "325e971b6ba9bfa504672e29be93c24981eeb1c07576d730e9f7c8805afff0c6",
    ("darwin", "amd64"): "5b44c3bc2255115c9b69e30efc0fecdf498fdb63c5d58e17084fd5f16324c644",
    ("darwin", "arm64"): "aba9ced2dee8d27fecca3dc7feb1a7f9a52caefa1eb46f3271ea66b6e0e6953f",
}


def git(*args):
    result = subprocess.run(["git", *args], capture_output=True, text=True)
    return result.stdout if result.returncode == 0 else None


def job_graph(text):
    """{job id: Counter of step content} for one workflow file."""
    import yaml  # only a delivery that changes a workflow needs it

    try:
        document = yaml.safe_load(text)
    except yaml.YAMLError:
        return None
    jobs = (document.get("jobs") if isinstance(document, dict) else None) or {}
    return {
        str(job): collections.Counter(
            json.dumps(step, sort_keys=True)
            for step in ((body.get("steps") if isinstance(body, dict) else None) or [])
        )
        for job, body in jobs.items()
    }


def step_label(content):
    step = json.loads(content)
    return step.get("name") or step.get("uses") or str(step.get("run", "step")).splitlines()[0]


def removed_and_moved(before, after):
    removed = [job for job in before if job not in after]
    moved = collections.defaultdict(list)  # (from job, to job) -> step labels
    for content in dict.fromkeys(c for counts in (*before.values(), *after.values()) for c in counts):
        left = {j: before[j][content] - after.get(j, {}).get(content, 0) for j in before}
        gained = {j: after[j][content] - before.get(j, {}).get(content, 0) for j in after}
        sinks = [[job, n] for job, n in gained.items() if n > 0]
        for source, lost in ((j, n) for j, n in left.items() if n > 0):
            while lost > 0 and sinks:
                take = min(lost, sinks[0][1])
                moved[(source, sinks[0][0])].extend([step_label(content)] * take)
                lost -= take
                sinks[0][1] -= take
                if sinks[0][1] == 0:
                    sinks.pop(0)
    return removed, moved


def declarations(root, base):
    declared = {"ci-jobs-removed": set(), "ci-steps-moved": set()}
    names = git("diff", "--name-only", "--diff-filter=AM", base, "--", "changelog.d") or ""
    for name in names.split():
        path = root / name
        if path.suffix != ".md" or path.name == "README.md" or not path.is_file():
            continue
        for line in path.read_text().splitlines():
            match = DECLARATION.match(line)
            if match:
                declared[match[1]].update(re.split(r"[,\s]+", match[2].strip()))
    return declared


def job_graph_findings(root, base, changed):
    declared = declarations(root, base)
    findings = []
    before, after = {}, {}  # (workflow path, job id) -> Counter of step content
    for path in changed:
        if not path.endswith((".yml", ".yaml")):
            continue
        file = root / path
        now = job_graph(file.read_text()) if file.is_file() else {}
        if now is None:
            findings.append(f"{path}: cannot parse the workflow YAML\nFIX: repair the YAML in {path}")
            continue
        was = job_graph(git("show", f"{base}:{path}") or "") or {}
        before.update({(path, job): steps for job, steps in was.items()})
        after.update({(path, job): steps for job, steps in now.items()})

    def declared_in(kind, key):
        path, job = key
        return {job, f"{Path(path).name}:{job}"} & declared[kind]

    removed, moved = removed_and_moved(before, after)
    for key in removed:
        if not declared_in("ci-jobs-removed", key):
            findings.append(
                f"{key[0]}: JOB_REMOVED {key[1]}\n"
                f"FIX: restore the job, or declare it in a changelog.d fragment: <!-- ci-jobs-removed: {key[1]} -->"
            )
    for (source, target), labels in moved.items():
        if not declared_in("ci-steps-moved", source):
            to = target[1] if target[0] == source[0] else f"{Path(target[0]).name}:{target[1]}"
            findings.append(
                f"{source[0]}: STEPS_MOVED {source[1]} -> {to}: {'; '.join(labels)}\n"
                f"FIX: put the steps back in {source[1]}, or declare the move in a changelog.d fragment: "
                f"<!-- ci-steps-moved: {source[1]} -->"
            )
    return findings


class Unavailable(Exception):
    pass


def pinned_actionlint():
    key = (
        {"Linux": "linux", "Darwin": "darwin"}.get(platform.system()),
        {"x86_64": "amd64", "AMD64": "amd64", "aarch64": "arm64", "arm64": "arm64"}.get(platform.machine()),
    )
    if key not in ACTIONLINT_SHA256:
        raise Unavailable(f"no pinned actionlint for {platform.system()} {platform.machine()}")
    cache = Path(os.environ.get("CAS_ACTIONLINT_CACHE") or Path.home() / ".cache" / "cas")
    binary = cache / f"actionlint-{ACTIONLINT_VERSION}-{key[0]}-{key[1]}"
    if binary.is_file():
        return [str(binary)]
    asset = f"actionlint_{ACTIONLINT_VERSION}_{key[0]}_{key[1]}.tar.gz"
    url = f"https://github.com/rhysd/actionlint/releases/download/v{ACTIONLINT_VERSION}/{asset}"
    def read_archive():
        with urllib.request.urlopen(url, timeout=60) as response:
            return response.read()

    try:
        archive = retry_download(read_archive)
    except OSError as error:
        raise Unavailable(f"cannot download {url}: {error}")
    if hashlib.sha256(archive).hexdigest() != ACTIONLINT_SHA256[key]:
        raise Unavailable(f"{asset} does not match the pinned SHA-256")
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        content = tar.extractfile("actionlint").read()
    cache.mkdir(parents=True, exist_ok=True)
    staged = binary.with_name(f"{binary.name}.{os.getpid()}")
    staged.write_bytes(content)
    staged.chmod(0o755)
    os.replace(staged, binary)
    return [str(binary)]


def run_actionlint(root):
    try:
        command = shlex.split(os.environ["CAS_ACTIONLINT"]) if os.environ.get("CAS_ACTIONLINT") else pinned_actionlint()
    except Unavailable as error:
        return [f"actionlint: {error}\nFIX: install actionlint {ACTIONLINT_VERSION} and set CAS_ACTIONLINT to it, or let the check download the pinned release"]
    # Shell and Python linting of run blocks are other tools' jobs and depend on
    # what the runner has installed; this pass checks the workflow structure.
    flags = ["-shellcheck=", "-pyflakes="]
    if (root / ACTIONLINT_CONFIG).is_file():
        flags += ["-config-file", ACTIONLINT_CONFIG]
    result = subprocess.run([*command, *flags], cwd=root, capture_output=True, text=True)
    if result.returncode == 0:
        return []
    return [f"actionlint: ACTIONLINT_FAILED exit={result.returncode}\n{result.stdout}{result.stderr}".rstrip()
            + "\nFIX: fix the actionlint findings above"]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--base", default="HEAD^")
    base = parser.parse_args().base
    root = Path(git("rev-parse", "--show-toplevel").strip())
    os.chdir(root)
    # A root commit or unknown base compares against nothing: no job was removed.
    base = git("rev-parse", "--verify", "--quiet", f"{base}^{{commit}}") and base or EMPTY_TREE
    base = (git("merge-base", base, "HEAD") or base).strip()
    changed = (git("diff", "--name-only", "-z", "--no-renames", base, "--", WORKFLOWS) or "").split("\0")[:-1]
    if not changed and not git("diff", "--name-only", base, "--", ACTIONLINT_CONFIG):
        print("workflow-job-graph: no workflow change")
        return 0
    try:
        findings = job_graph_findings(root, base, changed)
    except ImportError:
        print("workflow-job-graph: PyYAML is required\nFIX: python3 -m pip install -r scripts/ci_tiers/requirements.txt")
        return 1
    findings += run_actionlint(root)
    for finding in findings:
        print(finding)
    if findings:
        return 1
    print(f"workflow-job-graph: {len(changed)} changed workflow(s): no undeclared job removal or step move; actionlint clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
