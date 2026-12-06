#!/usr/bin/env python3
"""Behaviour of the removed-term lint: each retired term fails, live text passes."""

import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("removed_terms", ROOT / "scripts/check-removed-terms.py")
LINT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(LINT)

RETIRED_FIXTURES = {
    "train": "The release train cuts from the epic branch.",
    "auto-cut": "Auto-cut starts when the queue drains.",
    "freeze": "A release freeze holds new epics until the tip is green.",
    "ejection": "The ejection ledger records each re-enqueue.",
    "sweep": "The post-merge sweep writes .cas/merge-sweeps/integration.json.",
}


class RemovedTerms(unittest.TestCase):
    def test_every_retired_term_fails_by_its_own_name(self):
        self.assertEqual(set(RETIRED_FIXTURES), set(LINT.TERMS))
        for term, text in RETIRED_FIXTURES.items():
            with self.subTest(term=term):
                self.assertIn(term, [hit for _, hit, _ in LINT.lint("# Heading\n\n" + text)])

    def test_a_retired_gate_code_fails_and_a_live_code_passes(self):
        retired = frozenset({"G-63"})
        self.assertEqual([(3, "G-63")], [(line, hit) for line, hit, _ in LINT.lint("a\n\nG-63 refuses it.", retired)])
        self.assertEqual([], LINT.lint("G-64 refuses it; SHA-63 and CAS-G-63 are not codes.", retired))

    def test_live_names_that_contain_a_retired_word_pass(self):
        self.assertEqual([], LINT.lint("scripts/release-train-announce.py train-merge training"))

    def test_the_shipped_agent_facing_docs_are_clean(self):
        retired = LINT.retired_gate_codes(ROOT)
        offenders = [(path.name, hit) for path in LINT.scope_files(ROOT) for hit in LINT.lint(path.read_text(), retired)]
        self.assertEqual([], offenders)


if __name__ == "__main__":
    unittest.main()
