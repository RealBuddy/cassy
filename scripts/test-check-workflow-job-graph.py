#!/usr/bin/env python3
"""check-workflow-job-graph.py against the real cas-28f7 ci.yml incident.

Fixtures are verbatim excerpts of ci.yml at fbde528ccd (docs-lint present) and
0d828be4 (docs-lint header deleted, its steps absorbed by ci-diff). actionlint
is stubbed with `true`/`false`; the pinned download is not exercised.
"""
import os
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
        self.write(WORKFLOW, workflow)
        if declaration:
            self.write("changelog.d/cas-0987.md", f"### Fixed — CI\n\n- **Job change** — Was: x. Now: y.\n\n{declaration}\n")
        self.commit("delivery")
        return self.check()

    def test_deleted_job_header_fails_naming_the_job(self):
        result = self.deliver(DELETED)
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("job docs-lint was removed", result.stdout)
        self.assertIn("moved from job docs-lint to job ci-diff", result.stdout)

    def test_declared_removal_passes_but_declared_removal_does_not_cover_absorbed_steps(self):
        removal = "<!-- ci-jobs-removed: docs-lint -->"
        self.assertEqual(self.deliver(JOB_AND_STEPS_REMOVED, removal).returncode, 0)
        self.git("reset", "-q", "--hard", "HEAD^")
        result = self.deliver(DELETED, removal)
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertNotIn("job docs-lint was removed", result.stdout)
        self.assertIn("moved from job docs-lint to job ci-diff", result.stdout)
        self.git("reset", "-q", "--hard", "HEAD^")
        self.assertEqual(self.deliver(DELETED, f"{removal}\n<!-- ci-steps-moved: ci.yml:docs-lint -->").returncode, 0)

    def test_actionlint_runs_and_its_failure_fails_the_check(self):
        self.deliver(PRESENT.replace("Classify CI diff", "Classify the CI diff"))
        self.assertEqual(self.check("true").returncode, 0)
        result = self.check("false")
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("actionlint exited 1", result.stdout)

    def test_delivery_without_workflow_changes_is_not_checked(self):
        self.write("README.md", "docs\n")
        self.commit("docs")
        result = self.check("false")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("no workflow change", result.stdout)


if __name__ == "__main__":
    unittest.main()
