#!/usr/bin/env python3
"""Checks that audit_all.py can fail: a check that cannot tell a wrong value
from a right one proves nothing. Run with
    python3 blackbox-validation/test_audit.py
(run.sh runs it before the suite)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import audit_all  # noqa: E402


def cell(section, row, col, actual, test_id="t"):
    return {"test_id": test_id, "section": section, "row_label": row, "col_label": col, "actual": actual}


def check(rows, expected, tol, *patterns, **kw):
    res = []
    audit_all.check_metric(res, rows, "label", "t", expected, tol, *patterns, **kw)
    return res[0][0]


class CheckMetric(unittest.TestCase):
    def test_a_wrong_value_under_the_label_fails_even_beside_a_right_one(self):
        rows = [cell("Tests", "8.24", "Statistic", "8.24131"), cell("Tests", "8.60", "Statistic", "8.59631")]
        self.assertEqual(check(rows, 8.24131, 1e-3, r"tests", None, r"^statistic$"), "AMBIGUOUS")

    def test_where_picks_the_row_by_another_cell(self):
        rows = [
            cell("Tests", "8.24", "Statistic", "8.24131"), cell("Tests", "8.24", "Test", "Pearson χ²"),
            cell("Tests", "8.60", "Statistic", "8.59631"), cell("Tests", "8.60", "Test", "Likelihood ratio G²"),
        ]
        self.assertEqual(check(rows, 8.24131, 1e-3, r"tests", None, r"^statistic$", where=(r"^test$", r"^pearson")), "PASS")
        self.assertEqual(check(rows, 8.24131, 1e-3, r"tests", None, r"^statistic$", where=(r"^test$", r"^likelihood")), "FAIL")

    def test_repeated_row_labels_are_separate_rows(self):
        rows = [cell("Est", "x", "Estimate", "1.6042"), cell("Est", "x", "Estimate", "4.02769")]
        self.assertEqual(check(rows, 4.02769, 1e-3, r"est", r"^x$", r"^estimate$", nth=1), "PASS")
        self.assertEqual(check(rows, 4.02769, 1e-3, r"est", r"^x$", r"^estimate$", nth=0), "FAIL")

    def test_a_zero_never_matches_a_small_reference(self):
        rows = [cell("Tests", "g", "p-value", "0")]
        self.assertEqual(check(rows, 2.3e-4, 5e-3, r"tests", r"^g$", r"^p-value$"), "FAIL")

    def test_small_values_are_compared_relatively(self):
        rows = [cell("Tests", "g", "p-value", "0.0004")]
        self.assertEqual(check(rows, 2.3e-4, 5e-3, r"tests", r"^g$", r"^p-value$"), "FAIL")

    def test_display_rounding_is_allowed(self):
        rows = [cell("Tests", "g", "p-value", "0.0002")]
        self.assertEqual(check(rows, 2.309e-4, 5e-3, r"tests", r"^g$", r"^p-value$"), "PASS")
        rows = [cell("Tests", "g", "p-value", "2.7e-23")]
        self.assertEqual(check(rows, 2.73e-23, 1e-3, r"tests", r"^g$", r"^p-value$"), "PASS")

    def test_a_short_cell_is_not_a_coarse_one(self):
        # Reports drop trailing zeros, so "5" means 5.00000, not 5 ± 0.5: an
        # integer df where a Satterthwaite df of 4.806 belongs must fail.
        rows = [cell("Tests", "welch", "df", "5")]
        self.assertEqual(check(rows, 4.8063, 1e-3, r"tests", r"^welch$", r"^df$"), "FAIL")
        rows = [cell("Quantiles", "25%", "Value", "3")]
        self.assertEqual(check(rows, 2.75, 1e-3, r"quantiles", r"^25%", r"^value$"), "FAIL")

    def test_a_zero_reference_uses_an_absolute_tolerance(self):
        rows = [cell("Summary", "sd", "Value", "0.0000001")]
        self.assertEqual(check(rows, 0.0, 1e-6, r"summary", r"^sd$", r"^value$"), "PASS")


if __name__ == "__main__":
    unittest.main()
