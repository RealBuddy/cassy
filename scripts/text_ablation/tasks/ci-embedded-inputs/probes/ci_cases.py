"""Drive the two CI entry points against small committed Git trees."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parent


class EmbeddedInputs(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.command("git", "init", "-q")
        self.command("git", "config", "user.name", "Fixture")
        self.command("git", "config", "user.email", "fixture@example.invalid")
        self.put("Cargo.toml", '[workspace]\nmembers = ["cas-cli", "lib", "spare"]\n')
        for folder, package in [("cas-cli", "cas"), ("lib", "shared"), ("spare", "spare")]:
            manifest = f'[package]\nname = "{package}"\nversion = "1.0.0"\n'
            if package == "cas":
                manifest += '[dependencies]\nshared = { path = "../lib" }\n'
            self.put(f"{folder}/Cargo.toml", manifest)
            self.put(f"{folder}/src/lib.rs", "")
        self.put("cas-cli/tests/behavior.rs", "#[test] fn behavior() {}\n")

    def command(self, *args):
        result = subprocess.run(args, cwd=self.root, text=True, capture_output=True)
        if result.returncode:
            self.fail(f"{args[:2]} exited {result.returncode}\n{result.stderr}")
        return result.stdout.strip()

    def put(self, name, content):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)

    def commit(self, message):
        self.command("git", "add", "-A")
        self.command("git", "commit", "-qm", message)
        return self.command("git", "rev-parse", "HEAD")

    def selection(self, path, *, delete=False):
        self.put(path, "old\n")
        base = self.commit("baseline")
        if delete:
            (self.root / path).unlink()
        else:
            self.put(path, "new\n")
        head = self.commit("doc edit")

        # The active checkout deliberately differs from the classified commit.
        self.put("lib/src/lib.rs", "")
        classification = self.command("bash", str(SCRIPTS / "classify-ci-diff.sh"), base, head)
        destination = self.root / "result.json"
        self.command(sys.executable, str(SCRIPTS / "ci-test-impact.py"), "plan",
                     "--history", "", "--base-sha", base, "--out", str(destination))
        plan = json.loads(destination.read_text())
        self.assertEqual(plan["mode"], "scoped")
        packages = {package for item in plan["commands"] for package in item.get("packages", [item["package"]])}
        return classification, packages

    def test_embedded_doc(self):
        self.put("lib/src/lib.rs", 'const TEMPLATE: &str = include_str!("../../docs/template.md");\n')
        self.assertEqual(self.selection("docs/template.md"), ("rust-touched", {"cas", "shared"}))

    def test_manifest_relative_bytes_and_deleted_input(self):
        self.put("lib/src/lib.rs", '''
const TEMPLATE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"), r"/../docs/", "payload.md",
));
''')
        self.assertEqual(self.selection("docs/payload.md", delete=True), ("rust-touched", {"cas", "shared"}))

    def test_build_script_watches_a_directory(self):
        self.put("lib/build.rs", 'fn main() { println!("cargo::rerun-if-changed=../docs/inputs"); }\n')
        self.assertEqual(self.selection("docs/inputs/nested/value.md"), ("rust-touched", {"cas", "shared"}))

    def test_reference_in_comment_is_not_an_input(self):
        self.put("cas-cli/src/lib.rs", '/* const X: &str = include_str!("../../docs/example.md"); */\n')
        self.assertEqual(self.selection("docs/example.md"), ("docs-only", set()))


if __name__ == "__main__":
    unittest.main()
