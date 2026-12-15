from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path
import unittest


def load_quality_gate():
    script = Path(__file__).resolve().parent / "quality-gate"
    loader = SourceFileLoader("quality_gate", str(script))
    spec = spec_from_loader(loader.name, loader)
    assert spec is not None
    module = module_from_spec(spec)
    loader.exec_module(module)
    return module


qg = load_quality_gate()


class CoverageEvaluationTests(unittest.TestCase):
    def test_parse_lcov_and_evaluate_total_and_diff(self):
        root = Path("/repo")
        lcov = "\n".join(
            [
                "SF:/repo/src/sample.rs",
                "DA:10,3",
                "DA:11,0",
                "DA:12,1",
                "end_of_record",
            ]
        )
        parsed = qg.parse_lcov(lcov, root)
        self.assertEqual(parsed.file_lines, {"src/sample.rs": {10: 3, 11: 0, 12: 1}})
        self.assertEqual(parsed.total_covered, 2)
        self.assertEqual(parsed.total_lines, 3)

        diff = "\n".join(
            [
                "diff --git a/src/sample.rs b/src/sample.rs",
                "--- a/src/sample.rs",
                "+++ b/src/sample.rs",
                "@@ -10,0 +11,2 @@",
                "+let a = 1;",
                "+let b = 2;",
                "@@ -20,0 +25 @@",
                "+// comment line not in LCOV",
            ]
        )
        added = qg.parse_unified_diff_added_lines(diff)
        self.assertEqual(added, {"src/sample.rs": {11, 12, 25}})

        report = qg.evaluate_coverage(parsed, added)
        self.assertEqual(report.total_covered, 2)
        self.assertEqual(report.total_lines, 3)
        self.assertAlmostEqual(report.total_percent, 66.666666, places=4)
        self.assertEqual(report.diff_covered, 1)
        self.assertEqual(report.diff_lines, 2)
        self.assertAlmostEqual(report.diff_percent, 50.0)
        self.assertEqual(report.uncovered_diff_lines, [("src/sample.rs", 11)])

    def test_parse_lcov_prefers_lf_lh_totals_when_present(self):
        root = Path("/repo")
        lcov = "\n".join(
            [
                "SF:/repo/src/sample.rs",
                "DA:10,1",
                "LF:4",
                "LH:3",
                "end_of_record",
            ]
        )
        parsed = qg.parse_lcov(lcov, root)
        self.assertEqual(parsed.total_covered, 3)
        self.assertEqual(parsed.total_lines, 4)

    def test_diff_with_no_executable_lines_is_na(self):
        report = qg.evaluate_coverage(
            qg.LcovData(file_lines={"src/sample.rs": {10: 1}}, total_covered=1, total_lines=1),
            {"src/sample.rs": {99}},
        )
        self.assertEqual(report.diff_lines, 0)
        self.assertIsNone(report.diff_percent)


class MutationEvaluationTests(unittest.TestCase):
    def test_parse_outcomes_counts_timeout_against_score_and_excludes_unviable(self):
        payload = {
            "outcomes": [
                {"scenario": "Baseline", "summary": "Success"},
                {
                    "scenario": {
                        "Mutant": {
                            "file": "src/a.rs",
                            "span": {"start": {"line": 10}},
                            "name": "src/a.rs:10:1: caught",
                        }
                    },
                    "summary": "CaughtMutant",
                },
                {
                    "scenario": {
                        "Mutant": {
                            "file": "src/a.rs",
                            "span": {"start": {"line": 11}},
                            "name": "src/a.rs:11:1: caught",
                        }
                    },
                    "summary": "CaughtMutant",
                },
                {
                    "scenario": {
                        "Mutant": {
                            "file": "src/a.rs",
                            "span": {"start": {"line": 12}},
                            "name": "src/a.rs:12:1: missed",
                        }
                    },
                    "summary": "MissedMutant",
                },
                {
                    "scenario": {
                        "Mutant": {
                            "file": "src/a.rs",
                            "span": {"start": {"line": 13}},
                            "name": "src/a.rs:13:1: timeout",
                        }
                    },
                    "summary": "Timeout",
                },
                {
                    "scenario": {
                        "Mutant": {
                            "file": "src/a.rs",
                            "span": {"start": {"line": 14}},
                            "name": "src/a.rs:14:1: unviable",
                        }
                    },
                    "summary": "Unviable",
                },
            ]
        }
        report = qg.parse_outcomes_json(payload)
        self.assertTrue(report.baseline_ok)
        self.assertEqual(report.caught, 2)
        self.assertEqual(report.missed, 1)
        self.assertEqual(report.timeout, 1)
        self.assertEqual(report.unviable, 1)
        self.assertEqual(report.tested, 4)
        self.assertAlmostEqual(report.score, 50.0)
        self.assertEqual([item.summary for item in report.failures], ["MissedMutant", "Timeout"])

    def test_baseline_failure_is_flagged(self):
        payload = {"outcomes": [{"scenario": "Baseline", "summary": "Failure"}]}
        report = qg.parse_outcomes_json(payload)
        self.assertFalse(report.baseline_ok)


class GuardEvaluationTests(unittest.TestCase):
    def test_detects_gate_files_and_skip_attributes_on_added_lines(self):
        diff = "\n".join(
            [
                "diff --git a/src/foo.rs b/src/foo.rs",
                "--- a/src/foo.rs",
                "+++ b/src/foo.rs",
                "@@ -4,0 +5,3 @@",
                "+#[mutants::skip]",
                "+#[cfg_attr(coverage, coverage(off))]",
                "+fn untouched() {}",
            ]
        )
        findings = qg.evaluate_guard(
            [".cargo/mutants.toml", "src/foo.rs"],
            diff,
        )
        self.assertEqual(
            [(f.kind, f.path, f.line) for f in findings],
            [
                ("gate-file", ".cargo/mutants.toml", None),
                ("skip-attribute", "src/foo.rs", 5),
                ("skip-attribute", "src/foo.rs", 6),
            ],
        )

    def test_ignores_removed_lines_and_normal_changes(self):
        diff = "\n".join(
            [
                "diff --git a/src/foo.rs b/src/foo.rs",
                "--- a/src/foo.rs",
                "+++ b/src/foo.rs",
                "@@ -5,1 +5,1 @@",
                "-#[mutants::skip]",
                "+fn normal() {}",
            ]
        )
        findings = qg.evaluate_guard(["src/foo.rs"], diff)
        self.assertEqual(findings, [])


if __name__ == "__main__":
    unittest.main()
