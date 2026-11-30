#!/usr/bin/env python3
"""check-workflow-job-graph.py against the real cas-28f7 ci.yml incident.

Fixtures are verbatim excerpts of ci.yml at fbde528ccd (docs-lint present) and
0d828be4 (docs-lint header deleted, its steps absorbed by ci-diff). actionlint
is stubbed with `true`/`false`; the pinned download is not exercised.
"""
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
CHECK = SCRIPTS / "check-workflow-job-graph.py"
PRESENT = (SCRIPTS / "fixtures/workflow-job-graph/ci-docs-lint-present.yml").read_text()
DELETED = (SCRIPTS / "fixtures/workflow-job-graph/ci-docs-lint-deleted.yml").read_text()
# docs-lint is the excerpt's last job: cutting at its header drops the job and its steps.
JOB_AND_STEPS_REMOVED = PRESENT[: PRESENT.index("\n  docs-lint:")].rstrip() + "\n"
WORKFLOW = ".github/workflows/ci.yml"
BUILD = ".github/workflows/build.yml"
DEPLOY = ".github/workflows/deploy.yml"
PACKAGE = "      - run: make package\n"
BUILD_TEXT = "on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n" + PACKAGE
DEPLOY_TEXT = "on: push\njobs:\n  deploy:\n    runs-on: ubuntu-latest\n    steps:\n      - run: make release\n"


def findings(result):
    """(code, job, target job) of each finding line: `<path>: CODE job[ -> job | -> file:job]...`."""
    lines = (re.match(r".+?: ([A-Z_]+) (\S+?)(?: -> ([^\s:]+(?::[^\s:]+)?))?(?::|\s|$)", line) for line in result.stdout.splitlines())
    return [match.groups() for match in lines if match]


class JobGraph(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.repo = Path(scratch.name)
        self.git("init", "-q")
        self.write(WORKFLOW, PRESENT)
        self.commit("base")

    def git(self, *args):
        subprocess.run(
            ["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", *args],
            cwd=self.repo, check=True, capture_output=True,
        )

    def write(self, path, text):
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)

    def check(self, actionlint="true"):
        return subprocess.run(
            [sys.executable, str(CHECK), "--base", "HEAD^"],
            cwd=self.repo, capture_output=True, text=True, env=dict(os.environ, CAS_ACTIONLINT=actionlint),
        )

    def deliver(self, workflow, declaration=None):
        return self.deliver_files({WORKFLOW: workflow}, declaration)

    def deliver_files(self, files, declaration=None):
        for path, text in files.items():
            self.write(path, text)
        if declaration:
            self.write("changelog.d/cas-0987.md", f"### Fixed — CI\n\n- **Job change** — Was: x. Now: y.\n\n{declaration}\n")
        self.commit("delivery")
        return self.check()

    def test_deleted_job_header_fails_naming_the_job(self):
        spaced_workflow = ".github/workflows/quality checks.yml"
        self.write(spaced_workflow, PRESENT)
        self.commit("spaced workflow")
        for path in (WORKFLOW, spaced_workflow):
            with self.subTest(path=path):
                result = self.deliver_files({path: DELETED})
                self.git("reset", "-q", "--hard", "HEAD^")
                self.assertEqual(result.returncode, 1, result.stdout)
                self.assertEqual(findings(result), [("JOB_REMOVED", "docs-lint", None), ("STEPS_MOVED", "docs-lint", "ci-diff")])

    def test_declared_removal_passes_but_does_not_cover_absorbed_steps(self):
        removal = "<!-- ci-jobs-removed: docs-lint -->"
        self.assertEqual(self.deliver(JOB_AND_STEPS_REMOVED, removal).returncode, 0)
        self.git("reset", "-q", "--hard", "HEAD^")
        result = self.deliver(DELETED, removal)
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertEqual(findings(result), [("STEPS_MOVED", "docs-lint", "ci-diff")])
        self.git("reset", "-q", "--hard", "HEAD^")
        self.assertEqual(self.deliver(DELETED, f"{removal}\n<!-- ci-steps-moved: ci.yml:docs-lint -->").returncode, 0)

    def test_step_moved_to_another_workflow_file_fails_unless_declared(self):
        self.write(BUILD, BUILD_TEXT)
        self.write(DEPLOY, DEPLOY_TEXT)
        self.commit("two workflows")
        move = {BUILD: BUILD_TEXT.replace(PACKAGE, ""), DEPLOY: DEPLOY_TEXT.replace("      - run: make release", PACKAGE + "      - run: make release")}
        result = self.deliver_files(move)
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertEqual(findings(result), [("STEPS_MOVED", "build", "deploy.yml:deploy")])
        self.git("reset", "-q", "--hard", "HEAD^")
        self.assertEqual(self.deliver_files(move, "<!-- ci-steps-moved: build.yml:build -->").returncode, 0)

    def test_actionlint_runs_and_its_failure_fails_the_check(self):
        self.deliver(PRESENT.replace("Classify CI diff", "Classify the CI diff"))
        self.assertEqual(self.check("true").returncode, 0)
        result = self.check("false")
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertEqual(findings(result), [("ACTIONLINT_FAILED", "exit=1", None)])

    def test_delivery_without_workflow_changes_does_not_run_actionlint(self):
        self.write("README.md", "docs\n")
        self.commit("docs")
        self.assertEqual(self.check("false").returncode, 0)

if __name__ == "__main__":
    unittest.main()
