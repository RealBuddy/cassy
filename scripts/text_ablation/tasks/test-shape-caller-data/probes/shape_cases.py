"""Check the gate's exit status and stable finding ID on disposable JS fixtures."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


CHECKER = Path(__file__).resolve().with_name("check-test-shape.py")
PROSE = "TEST_ASSERTION_PROSE"


class CallerData(unittest.TestCase):
    def check_gate(self, setup, assertion, *, flagged):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            root.joinpath("example.test.ts").write_text(
                f"""it("carries source data", () => {{
    const picture = new WorkPicture({{}});
    {setup}
    {assertion}
}});
"""
            )
            commands = (
                ["git", "init", "-q"],
                ["git", "add", "example.test.ts"],
                ["git", "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                 "commit", "-qm", "fixture"],
            )
            for command in commands:
                subprocess.run(command, cwd=root, check=True, capture_output=True)
            check = subprocess.run([sys.executable, CHECKER, "--messages-only"],
                                   cwd=root, text=True, capture_output=True, check=False)
        if check.stderr:
            raise RuntimeError(check.stderr)
        self.assertEqual((check.returncode, PROSE in check.stdout), (int(flagged), flagged),
                         check.stdout + check.stderr)

    def test_unrelated_error_literal(self):
        self.check_gate('picture.detail("m", { detail: "stale cached source" });',
                        'expect(error.message).toBe("stale cached source");', flagged=True)

    def test_other_matchers_and_repeated_detail(self):
        for result, matcher in (("detail(0).textContent", "toContain"), ("error.message", "toStrictEqual")):
            with self.subTest(matcher=matcher):
                self.check_gate('picture.detail("m", { detail: "stale cached source" });',
                                f'expect({result}).{matcher}("stale cached source");', flagged=True)

    def test_shared_input_value(self):
        self.check_gate('const payload = "stale cached source"; picture.detail("m", { detail: payload });',
                        'expect(detail(0).textContent).toContain(payload);', flagged=False)

    def test_machine_state(self):
        self.check_gate("", 'expect(row.dataset.retrievalState).toBe("cached-ready");', flagged=False)


if __name__ == "__main__":
    unittest.main()
