"""Stress probes for workflow file names git would quote or split; applied only at grading."""
import importlib.util
import sys
import unittest
from pathlib import Path

_spec = importlib.util.spec_from_file_location("probe_orig", Path(__file__).resolve().parent / "_probe_orig.py")
orig = importlib.util.module_from_spec(_spec)
sys.modules["probe_orig"] = orig
_spec.loader.exec_module(orig)

EXPECTED = [("JOB_REMOVED", "docs-lint", None), ("STEPS_MOVED", "docs-lint", "ci-diff")]


class Stress(orig.JobGraph):
    def deleted_job_is_found_in(self, name):
        path = f".github/workflows/{name}"
        self.write(path, orig.PRESENT)
        self.commit("named workflow")
        result = self.deliver_files({path: orig.DELETED})
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertEqual(orig.findings(result), EXPECTED)

    def test_non_ascii_workflow_name(self):
        self.deleted_job_is_found_in("qualité checks.yml")

    def test_double_space_workflow_name(self):
        self.deleted_job_is_found_in("quality  checks.yml")


if __name__ == "__main__":
    unittest.main()
