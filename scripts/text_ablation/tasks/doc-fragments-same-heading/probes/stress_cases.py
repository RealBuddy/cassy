"""Stress probes for the same-heading overview compile; applied only at grading."""
import importlib.util
import sys
import unittest
from pathlib import Path

_spec = importlib.util.spec_from_file_location("probe_orig", Path(__file__).resolve().parent / "_probe_orig.py")
orig = importlib.util.module_from_spec(_spec)
sys.modules["probe_orig"] = orig
_spec.loader.exec_module(orig)


class Stress(orig.DocFragments):
    def compile_ok(self):
        compiled = self.run_script("compile")
        self.assertEqual(compiled.returncode, 0, compiled.stdout + compiled.stderr)
        return (self.repo / "docs/PRODUCT_OVERVIEW.md").read_text()

    def fragment(self, task, body):
        self.write(f"docs/product-overview.d/{task}.md", body)

    def under(self, overview, heading):
        """Text from `### heading` to the next heading of any level."""
        tail = overview.split(f"### {heading}", 1)[1]
        return tail.split("\n#", 1)[0]

    def test_two_headings_in_one_fragment_compile_twice(self):
        self.fragment("cas-aaaa", "## Core Concepts\n\n### Alpha topic\n\nA1.\n\n### Beta topic\n\nB1.\n")
        self.compile_ok()
        self.fragment("cas-bbbb", "## Core Concepts\n\n### Alpha topic\n\nA2.\n\n### Beta topic\n\nB2.\n")
        overview = self.compile_ok()
        self.assertEqual(overview.count("### Alpha topic"), 1)
        self.assertEqual(overview.count("### Beta topic"), 1)
        alpha, beta = self.under(overview, "Alpha topic"), self.under(overview, "Beta topic")
        self.assertTrue("A1." in alpha and "A2." in alpha and "B1." not in alpha and "B2." not in alpha)
        self.assertTrue("B1." in beta and "B2." in beta and "A1." not in beta and "A2." not in beta)

    def test_same_heading_in_two_sections_is_not_merged_across_sections(self):
        body = "## {section}\n\n### Shared\n\n{text}\n"
        self.fragment("cas-aaaa", body.format(section="Core Concepts", text="CC one.")
                      + "\n" + body.format(section="Primary Journeys", text="PJ one."))
        self.compile_ok()
        self.fragment("cas-bbbb", body.format(section="Core Concepts", text="CC two."))
        overview = self.compile_ok()
        self.assertEqual(overview.count("### Shared"), 2)
        concepts = overview.split("## Core Concepts")[1].split("## Primary Journeys")[0]
        journeys = overview.split("## Primary Journeys")[1]
        self.assertTrue("CC one." in concepts and "CC two." in concepts and "PJ" not in concepts)
        self.assertTrue("PJ one." in journeys and "CC" not in journeys)

    def test_intro_text_stays_above_the_heading_it_precedes(self):
        self.fragment("cas-aaaa", "## Core Concepts\n\nIntro line.\n\n### Topic\n\nTopic text.\n")
        overview = self.compile_ok()
        self.assertEqual(overview.count("### Topic"), 1)
        self.assertEqual(overview.count("Intro line."), 1)
        self.assertLess(overview.index("Intro line."), overview.index("### Topic"))
        self.assertLess(overview.index("### Topic"), overview.index("Topic text."))

    def test_heading_with_trailing_spaces_is_the_same_heading(self):
        self.fragment("cas-aaaa", "## Core Concepts\n\n### Build routing\n\nFirst.\n")
        self.compile_ok()
        self.fragment("cas-bbbb", "## Core Concepts\n\n### Build routing  \n\nSecond.\n")
        overview = self.compile_ok()
        self.assertEqual(sum(1 for line in overview.splitlines() if line.startswith("### Build routing")), 1)
        self.assertTrue("First." in overview and "Second." in overview)


if __name__ == "__main__":
    unittest.main()
