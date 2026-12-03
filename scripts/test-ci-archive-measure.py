#!/usr/bin/env python3
"""The archive-build measurement shim reports and never changes the build result."""
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "ci-archive-measure.py"
FAKE_CARGO = """#!/usr/bin/env bash
echo "$*" >>"$CALLS"
if [[ "$1 $2" == "nextest archive" ]]; then
  mkdir -p target/cargo-timings
  printf '%s' "$TIMING_HTML" >target/cargo-timings/cargo-timing.html
fi
exit "${CARGO_STATUS:-0}"
"""


def timing_html(units):
    return f"<script>\nconst UNIT_DATA = {json.dumps(units)};\nconst X = 1;\n</script>"


class ArchiveMeasureTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        root = Path(self.tmp.name)
        self.work, self.temp = root / "work", root / "runner-temp"
        for path in (self.work, self.temp, root / "bin"):
            path.mkdir()
        self.calls, self.summary, self.github_path = root / "calls", root / "summary", root / "path"
        (root / "bin/cargo").write_text(FAKE_CARGO)
        (root / "bin/cargo").chmod(0o755)
        self.env = {**os.environ, "CARGO_TARGET_DIR": "", "RUNNER_TEMP": str(self.temp), "GITHUB_PATH": str(self.github_path),
                    "GITHUB_STEP_SUMMARY": str(self.summary), "CALLS": str(self.calls)}
        subprocess.run(["python3", "-I", str(SCRIPT), "install"], env=self.env, check=True)
        shim = self.github_path.read_text().strip()
        self.env["PATH"] = f"{shim}:{root / 'bin'}:{os.environ['PATH']}"

    def recorded(self):
        return [line.split() for line in self.calls.read_text().splitlines()]

    def cargo(self, *args, **env):
        return subprocess.run(["cargo", *args], cwd=self.work, env={**self.env, **env}, capture_output=True, text=True)

    def test_archive_is_timed_and_reported_with_the_builds_own_status(self):
        units = [{"name": f"crate{i}", "version": "1.0.0", "duration": i} for i in range(1, 8)]
        units.append({"name": "crate7", "version": "1.0.0", "duration": 0.5, "mode": "run-custom-build"})
        result = self.cargo("nextest", "archive", "--workspace", "--archive-file", "a.tar.zst",
                            CARGO_STATUS="17", TIMING_HTML=timing_html(units))
        self.assertEqual(result.returncode, 17)
        self.assertEqual(self.recorded(), [["nextest", "archive", "--timings", "--workspace", "--archive-file", "a.tar.zst"]])
        rows = [[cell.strip() for cell in line.strip("| ").split("|")] for line in self.summary.read_text().splitlines()
                if line.startswith("| crate")]
        self.assertEqual([(crate, float(seconds)) for crate, seconds in rows],
                         [("crate7 1.0.0", 7.5), ("crate6 1.0.0", 6.0), ("crate5 1.0.0", 5.0), ("crate4 1.0.0", 4.0), ("crate3 1.0.0", 3.0)])
        if os.access("/usr/bin/time", os.X_OK):
            self.assertTrue((self.temp / "archive-measure/run1.time").is_file())
        self.assertTrue((self.temp / "archive-measure/run1-cargo-timing.html").is_file())
        self.assertFalse((self.work / "target/cargo-timings").exists(), "reports must not pile up in the cached target dir")

    def test_other_cargo_calls_pass_through_and_a_bad_report_changes_nothing(self):
        self.assertEqual(self.cargo("build", "-p", "cas").returncode, 0)
        result = self.cargo("nextest", "archive", TIMING_HTML="not a cargo report")
        self.assertEqual(result.returncode, 0)
        self.assertEqual(self.recorded(), [["build", "-p", "cas"], ["nextest", "archive", "--timings"]])
        self.assertTrue(self.summary.read_text())


if __name__ == "__main__":
    unittest.main()
