#!/usr/bin/env python3
"""
Unified Black-Box Statistical Audit for AnovaCraft.app (Suites 1–25).
Audits the CSV exported by anovacraft_validate_all.rhai against the independent
high-precision reference oracles (reference_oracle.json + reference_oracle_p3.json).

Usage:
    python3 blackbox-validation/audit_all.py [path/to/AnovaCraft_Full_Validation.csv]
"""
import csv
import json
import re
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent
O12 = json.loads((BASE / "reference_oracle.json").read_text())
O3  = json.loads((BASE / "reference_oracle_p3.json").read_text())
OC  = json.loads((BASE / "reference_oracle_complete.json").read_text())


def apply_corrections():
    """Score against the corrections the second references found
    (oracle_corrections.json); the oracle files keep their original values."""
    path = BASE / "oracle_corrections.json"
    if not path.exists():
        return
    files = {"reference_oracle": O12, "reference_oracle_p3": O3, "reference_oracle_complete": OC}
    for key, fix in json.loads(path.read_text())["corrections"].items():
        file, _, rest = key.partition("/")
        if file not in files:
            continue
        node = files[file]
        *parents, leaf = rest.split(".")
        for p in parents:
            node = node[p]
        node[leaf] = fix["value"]


apply_corrections()


def load_rows(path: Path):
    if path.suffix.lower() == ".json":
        return json.loads(path.read_text())
    with path.open(newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def parse_float(s):
    if s is None:
        return None
    s = str(s).strip()
    if not s:
        return None
    s = s.replace("\u2212", "-").replace(",", "").replace("★", "").replace("%", "").strip()
    if s.startswith("<"):
        return None
    m = re.match(
        r"^(?:[A-Za-zχ²]+\s*=\s*)?([-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)(?:\s*(?:\(|on\s+\d+\s+df).*)?$",
        s,
    )
    if m:
        try:
            return float(m.group(1))
        except ValueError:
            return None
    try:
        return float(s)
    except ValueError:
        return None


def table_rows(rows, test_id):
    """The cells of one test grouped into table rows: a table row is a run of
    consecutive cells with the same section and row label in which no column
    repeats (a label can repeat in one table, even on adjacent rows, as the
    slope rows of a multinomial model or the steps of an incidence curve do)."""
    groups = []
    last = None
    columns = set()
    for r in rows:
        if r.get("test_id") != test_id:
            last = None
            continue
        key = (r.get("section", ""), r.get("row_label", ""))
        column = r.get("col_label", "")
        if key != last or column in columns:
            groups.append([])
            last = key
            columns = set()
        groups[-1].append(r)
        columns.add(column)
    return groups


def find_cell(rows, test_id, sec_pat=None, row_pat=None, col_pat=None, where=None, nth=None):
    """Numeric cells of `test_id` whose section, row label and column label
    match the patterns. `where=(column pattern, value pattern)` keeps only
    table rows holding such a cell (for tables whose row label is not the
    name of the row, such as tests labelled by their statistic); `nth` then
    keeps only the nth of the matching table rows, counted from 0."""
    groups = []
    for group in table_rows(rows, test_id):
        sec, rl = group[0].get("section", ""), group[0].get("row_label", "")
        if sec_pat and not re.search(sec_pat, sec, re.I):
            continue
        if row_pat and not re.search(row_pat, rl, re.I):
            continue
        if where and not any(
            re.search(where[0], c.get("col_label", ""), re.I) and re.search(where[1], c.get("actual", ""), re.I)
            for c in group
        ):
            continue
        cells = []
        for r in group:
            cl = r.get("col_label", "")
            if col_pat and not re.search(col_pat, cl, re.I):
                continue
            val = parse_float(r.get("actual"))
            if val is not None:
                cells.append((sec, rl, cl, val, r.get("actual")))
        if cells:
            groups.append(cells)
    if nth is not None:
        groups = groups[nth:nth + 1]
    return [cell for cells in groups for cell in cells]


# Tolerance of each report check by label, for the records written with --records.
REPORT_TOLERANCES = {}


# Set by --full-precision: cells then hold every computed digit, so no
# rounding allowance applies.
FULL_PRECISION = False

# Columns whose numbers reports show with fixed decimals (p-values), so their
# last shown digit is a real rounding even when it is the only one.
FIXED_DECIMAL_COLUMN = re.compile(r"p-value|^p\b|^p \(|prob", re.I)


def display_allowance(raw, column=""):
    """How far a report cell may be from the true value because it was
    rounded for display. Most numbers are shown to about six significant
    digits with trailing zeros dropped, so a short cell such as "5" or "0.62"
    is exact to at least four significant digits: the allowance is half a
    unit in the fourth significant digit (or in the last shown digit when more
    are shown). P-values are shown with fixed decimals ("0.0002"), so for them
    it is half a unit in the last shown digit. Under --full-precision it is 0."""
    if FULL_PRECISION:
        return 0.0
    s = str(raw or "").strip().replace("\u2212", "-").replace(",", "").replace("%", "")
    m = re.match(r"^(?:[A-Za-zχ²]+\s*=\s*)?[-+]?(\d*)(?:\.(\d+))?(?:[eE]([-+]?\d+))?", s)
    if not m or not (m.group(1) or m.group(2)):
        return 0.0
    whole, frac = m.group(1) or "", m.group(2) or ""
    exponent = int(m.group(3) or 0)
    last_digit = 0.5 * 10.0 ** (exponent - len(frac))
    if FIXED_DECIMAL_COLUMN.search(column or ""):
        return last_digit
    digits = (whole + frac).lstrip("0")
    if not digits:
        return 0.0
    shown = len(digits)
    if shown >= 4:
        return last_digit
    # Position of the leading digit, then half a unit four digits down.
    leading = len(whole.lstrip("0")) - 1 if whole.lstrip("0") else -(len(frac) - len(frac.lstrip("0")) + 1)
    return 0.5 * 10.0 ** (leading + exponent - 3)


def check_metric(res, rows, label, test_id, expected, tol, sec_pat=None, row_pat=None, col_pat=None, allow_abs=False, where=None, nth=None):
    """Compare one report cell with its reference value.

    The section, row and column patterns must pick out exactly one value: if
    they match cells holding different values the check is AMBIGUOUS, which
    counts as a failure (choosing the cell nearest the reference would let a
    wrong value pass under the right label).

    `tol` is relative to the expected value. The cell may also differ by the
    rounding its display allows (display_allowance), but a cell that shows 0
    never matches a non-zero reference.
    Only where the expected value is 0 is `tol` an absolute tolerance."""
    matches = find_cell(rows, test_id, sec_pat=sec_pat, row_pat=row_pat, col_pat=col_pat, where=where, nth=nth)
    if not matches:
        REPORT_TOLERANCES[label] = (tol, test_id, allow_abs, None)
        res.append(("MISSING", label, None, expected, None, f"{test_id} (sec={sec_pat}, row={row_pat}, col={col_pat})"))
        return
    value = (lambda v: abs(v)) if allow_abs else (lambda v: v)
    distinct = sorted({value(m[3]) for m in matches})
    if len(distinct) > 1:
        REPORT_TOLERANCES[label] = (tol, test_id, allow_abs, None)
        cells = "; ".join(f"{m[0][:40]} / {m[1]} / {m[2]} = {m[4]}" for m in matches[:6])
        res.append(("AMBIGUOUS", label, None, expected, None, f"{len(distinct)} different values match: {cells}"))
        return
    best = matches[0]
    a_cmp, e_cmp = value(best[3]), value(expected)
    if e_cmp == 0:
        allowed = tol
    elif a_cmp == 0:
        allowed = 0.0
    else:
        allowed = tol * abs(e_cmp) + display_allowance(best[4], best[2])
    err = abs(a_cmp - e_cmp) / (abs(e_cmp) if e_cmp != 0 else 1.0)
    REPORT_TOLERANCES[label] = (tol, test_id, allow_abs, allowed)
    status = "PASS" if abs(a_cmp - e_cmp) <= allowed else "FAIL"
    res.append((status, label, best[3], expected, err, f"{best[0]} / {best[1]} / {best[2]} (raw={best[4]})"))


def write_records(path, rows, res, full_precision=False):
    """Write every quantitative check as one JSON line in the validation record
    format of validation/README.md (see stat_core::accuracy). For a run made
    with full_precision(true) only the report checks are written (the direct
    function checks do not depend on report formatting)."""
    def number(v):
        if v is None:
            return None
        if v != v:
            return "NaN"
        if v in (float("inf"), float("-inf")):
            return "Infinity" if v > 0 else "-Infinity"
        return v

    with open(path, "a", encoding="utf-8") as out:
        for r in [] if full_precision else rows:
            if r.get("section") != "DIRECT" or r.get("status") not in ("PASS", "FAIL"):
                continue
            actual, expected = parse_float(r.get("actual")), parse_float(r.get("expected"))
            if actual is None or expected is None:
                continue
            out.write(json.dumps({
                "source": f"blackbox-validation/{r['suite']}",
                "quantity": f"{r['test_id']} {r['row_label']}",
                "computed": number(actual),
                "reference": number(expected),
                "allowed": None,
                "pass": r["status"] == "PASS",
                "layer": "direct",
            }) + "\n")
        for status, label, act, exp, err, info in res:
            if status in ("MISSING", "AMBIGUOUS"):
                continue
            tol, test_id, allow_abs, allowed = REPORT_TOLERANCES.get(label, (None, "", False, None))
            a, e = (abs(act), abs(exp)) if allow_abs else (act, exp)
            out.write(json.dumps({
                "source": f"blackbox-validation/{test_id or 'report'}",
                "quantity": label,
                "computed": number(a),
                "reference": number(e),
                "allowed": allowed,
                "pass": status == "PASS",
                "layer": "report (full precision)" if full_precision else "report (display-rounded)",
            }) + "\n")


def main():
    args = sys.argv[1:]
    records = None
    global FULL_PRECISION
    full_precision = "--full-precision" in args
    if full_precision:
        args.remove("--full-precision")
        FULL_PRECISION = True
    if "--records" in args:
        i = args.index("--records")
        records = args[i + 1]
        del args[i:i + 2]
    p = Path(args[0]) if args else BASE / "AnovaCraft_Full_Validation.csv"
    if not p.exists():
        print(f"ERROR: {p} not found.")
        print("Run blackbox-validation/anovacraft_validate_all.rhai inside AnovaCraft.app,")
        print("then save the 'AnovaCraft_Full_Validation' tab to blackbox-validation/AnovaCraft_Full_Validation.csv")
        sys.exit(1)

    rows = load_rows(p)
    present_ids = {r.get("test_id") for r in rows}
    print(f"Loaded {len(rows)} rows across {len(present_ids)} test IDs from {p}\n")

    direct_pass = [r for r in rows if r.get("section") == "DIRECT" and r.get("status") == "PASS"]
    direct_fail = [r for r in rows if r.get("section") == "DIRECT" and r.get("status") == "FAIL"]
    status_ok   = [r for r in rows if r.get("section") == "STATUS" and r.get("status") == "PASS"]
    adv_pass    = [r for r in rows if r.get("section") == "ADVERSARIAL" and r.get("status") == "PASS"]
    adv_fail    = [r for r in rows if r.get("section") == "ADVERSARIAL" and r.get("status") == "FAIL"]
    run_errors  = [r for r in rows if r.get("status", "").startswith("ERROR")]

    print("=== PART 1: DIRECT FUNCTIONS, EXECUTION & ADVERSARIAL CHECKS ===")
    print(f"  Direct stat/signal/DOE checks PASS : {len(direct_pass)}")
    print(f"  Direct stat/signal/DOE checks FAIL : {len(direct_fail)}")
    print(f"  Report analyses executed OK        : {len(status_ok)}")
    print(f"  Adversarial edge cases OK          : {len(adv_pass)}")
    print(f"  Adversarial edge cases FAIL        : {len(adv_fail)}")
    print(f"  Errors                             : {len(run_errors)}")
    for r in direct_fail + adv_fail + run_errors:
        print(f"  [{r['status']}] {r['suite']} / {r['test_id']} / {r['section']} / {r['row_label']}.{r['col_label']}: actual={r['actual']} expected={r['expected']}")

    res = []

    # -------------------------------------------------------------------------
    # PHASES 1 & 2 REPORT BENCHMARKS (Suites 2–18)
    # -------------------------------------------------------------------------
    if "nist_numacc_dist" in present_ids:
        check_metric(res, rows, "NumAcc4 Mean (10000000.2)", "nist_numacc_dist", O12["numacc"]["mean"], 1e-7, r"summary", r"^mean$")
        check_metric(res, rows, "NumAcc4 SD (0.1 exact)", "nist_numacc_dist", O12["numacc"]["sd"], 1e-3, r"summary", r"std|standard dev")

    for qt in range(1, 10):
        tid = f"hf_quantile_type_{qt}"
        if tid in present_ids:
            qref = O12["quantiles"][f"type_{qt}"]
            check_metric(res, rows, f"HF Type {qt} Q25", tid, qref["q25"], 1e-3, r"quantile", r"^25%", r"^value$")
            check_metric(res, rows, f"HF Type {qt} Q50", tid, qref["q50"], 1e-3, r"quantile", r"^50%", r"^value$")
            check_metric(res, rows, f"HF Type {qt} Q75", tid, qref["q75"], 1e-3, r"quantile", r"^75%", r"^value$")

    if "edge_constant" in present_ids:
        check_metric(res, rows, "Edge Constant Mean=5", "edge_constant", 5.0, 1e-6, r"summary", r"^mean$")
        check_metric(res, rows, "Edge Constant SD=0", "edge_constant", 0.0, 1e-6, r"summary", r"std|standard dev")
    if "edge_missing" in present_ids:
        check_metric(res, rows, "Edge Missing N=4", "edge_missing", 4.0, 1e-6, r"summary", r"^n$|count")
        check_metric(res, rows, "Edge Missing Mean=25", "edge_missing", 25.0, 1e-6, r"summary", r"^mean$")

    if "one_sample_t" in present_ids:
        o1 = O12["one_sample"]
        check_metric(res, rows, "One-sample t", "one_sample_t", o1["t"], 1e-3, r"tests", r"t =", r"^statistic$")
        check_metric(res, rows, "One-sample p", "one_sample_t", o1["p_two_sided"], 2e-3, r"tests", r"t =", r"^p-value$")

    o2 = O12["two_sample"]
    if "two_sample_compare" in present_ids:
        check_metric(res, rows, "two_sample_compare: Welch t", "two_sample_compare", o2["welch_t"], 1e-3, r"two-sample tests", r"-4\.806[34]", r"^statistic$", allow_abs=True)
        check_metric(res, rows, "two_sample_compare: Welch df", "two_sample_compare", o2["welch_df"], 1e-3, r"two-sample tests", r"-4\.806[34]", r"^df$")
        check_metric(res, rows, "two_sample_compare: Student t", "two_sample_compare", o2["student_t"], 1e-3, r"two-sample tests", r"-3\.9189", r"^statistic$", allow_abs=True)
    if "two_sample_bivariate" in present_ids:
        check_metric(res, rows, "two_sample_bivariate: Welch t", "two_sample_bivariate", o2["welch_t"], 1e-3, None, r"welch", r"^t$", allow_abs=True)
        check_metric(res, rows, "two_sample_bivariate: Welch df", "two_sample_bivariate", o2["welch_df"], 1e-3, None, r"welch", r"df|degrees")
        check_metric(res, rows, "two_sample_bivariate: Student t", "two_sample_bivariate", o2["student_t"], 1e-3, None, r"^equal variances", r"^t$", allow_abs=True)

    op = O12["paired"]
    for tid in ["paired_sleep", "paired_sleep_stacked"]:
        if tid in present_ids:
            check_metric(res, rows, f"{tid}: Paired mean diff", tid, op["mean_diff"], 1e-3, r"^summary", r"^difference", r"^mean$", allow_abs=True)
            check_metric(res, rows, f"{tid}: Paired t", tid, op["t"], 1e-3, None, r"t|paired|drug", r"^t$|stat", allow_abs=True)
            check_metric(res, rows, f"{tid}: Paired p", tid, op["p_two_sided"], 2e-3, None, r"t|paired|drug", r"^p|prob")

    oa = O12["oneway_anova"]
    if "anova_unbalanced_lm" in present_ids:
        check_metric(res, rows, "ANOVA F (unbalanced)", "anova_unbalanced_lm", oa["F"], 1e-3, r"anova|effect", r"group|model|between", r"^f$|f ratio")
        check_metric(res, rows, "ANOVA p (unbalanced)", "anova_unbalanced_lm", oa["p"], 5e-3, r"^tests by effect", r"^group$", r"^p-value$")
        check_metric(res, rows, "ANOVA eta^2", "anova_unbalanced_lm", oa["eta_sq"], 2e-3, r"effect size", r"group|model", r"η²|eta")
    if "anova_shifted_1e8" in present_ids:
        check_metric(res, rows, "ANOVA Shifted +1e8 F", "anova_shifted_1e8", oa["F"], 1e-3, r"analysis of variance", r"between", r"^f$")
        check_metric(res, rows, "Welch ANOVA Shifted +1e8 F", "anova_shifted_1e8", 15.970464193983839, 1e-3, r"welch", None, r"^f$")
    if "anova_unbalanced_biv" in present_ids:
        check_metric(res, rows, "Kruskal-Wallis H (ties)", "anova_unbalanced_biv", oa["kw_H"], 2e-3, r"rank tests", None, r"^statistic$")

    if "nist_norris" in present_ids:
        on = O12["nist_norris"]
        check_metric(res, rows, "NIST Norris beta0", "nist_norris", on["beta"][0], 1e-3, r"parameter|coef", r"intercept", r"^estimate$")
        check_metric(res, rows, "NIST Norris beta1", "nist_norris", on["beta"][1], 1e-4, r"parameter|coef", r"^x$", r"^estimate$")
        check_metric(res, rows, "NIST Norris SE(beta1)", "nist_norris", on["se"][1], 5e-3, r"parameter|coef", r"^x$", r"std|se|error")
        check_metric(res, rows, "NIST Norris RMSE", "nist_norris", on["rmse"], 1e-3, r"fit", r"root mean|rmse")
        check_metric(res, rows, "NIST Norris R^2", "nist_norris", on["r2"], 1e-4, r"fit", r"^r²$|^r2$|r-sq")

    if "nist_longley" in present_ids:
        ol = O12["nist_longley"]
        check_metric(res, rows, "NIST Longley Intercept", "nist_longley", ol["beta"][0], 1e-3, r"parameter|coef", r"intercept", r"^estimate$")
        for idx in range(1, 7):
            check_metric(res, rows, f"NIST Longley beta{idx}", "nist_longley", ol["beta"][idx], 2e-3, r"parameter|coef", rf"^x{idx}$", r"^estimate$")
        check_metric(res, rows, "NIST Longley RMSE", "nist_longley", ol["rmse"], 1e-3, r"fit", r"root mean|rmse")
        check_metric(res, rows, "NIST Longley R^2", "nist_longley", ol["r2"], 1e-3, r"fit", r"^r²$|^r2$|r-sq")

    if "nist_wampler1" in present_ids:
        check_metric(res, rows, "NIST Wampler1 Intercept=1", "nist_wampler1", 1.0, 1e-3, r"parameter|coef", r"intercept", r"^estimate$")
        for idx in range(1, 6):
            check_metric(res, rows, f"NIST Wampler1 beta{idx}=1", "nist_wampler1", 1.0, 1e-3, r"parameter|coef", rf"^x{idx}$", r"^estimate$")

    if "hald_best_subsets" in present_ids:
        oh = O12["hald_best_subsets"]
        check_metric(res, rows, "Hald Best Subsets (x1,x2) RSS", "hald_best_subsets", oh["x1_x2_rss"], 1e-6, r"DIRECT", r'^\["x1", "x2"\]$', r"^rss$")
        check_metric(res, rows, "Hald Best Subsets (x1,x2) Cp", "hald_best_subsets", oh["x1_x2_cp"], 1e-6, r"DIRECT", r'^\["x1", "x2"\]$', r"^cp$")

    if "glm_logistic" in present_ids:
        og = O12["glm_logistic"]
        check_metric(res, rows, "GLM Logistic beta0", "glm_logistic", og["beta0"], 2e-3, r"parameter|coef", r"intercept", r"^estimate$")
        check_metric(res, rows, "GLM Logistic beta1", "glm_logistic", og["beta1"], 2e-3, r"parameter|coef", r"^x$", r"^estimate$")
        check_metric(res, rows, "GLM Logistic SE(beta1)", "glm_logistic", og["se1"], 2e-3, r"parameter|coef", r"^x$", r"std|se|error")
        check_metric(res, rows, "GLM Logistic Deviance", "glm_logistic", og["deviance"], 2e-3, r"model summary", r"residual deviance", r"^value$")
        check_metric(res, rows, "GLM Logistic AIC", "glm_logistic", og["aic"], 2e-3, r"model summary", r"^aic$", r"^value$")

    if "glm_poisson" in present_ids:
        og = O12["glm_poisson"]
        check_metric(res, rows, "GLM Poisson beta0", "glm_poisson", og["beta0"], 2e-3, r"parameter|coef", r"intercept", r"^estimate$")
        check_metric(res, rows, "GLM Poisson beta1", "glm_poisson", og["beta1"], 2e-3, r"parameter|coef", r"^x$", r"^estimate$")
        check_metric(res, rows, "GLM Poisson SE(beta1)", "glm_poisson", og["se1"], 2e-3, r"parameter|coef", r"^x$", r"std|se|error")
        check_metric(res, rows, "GLM Poisson Deviance", "glm_poisson", og["deviance"], 2e-3, r"model summary", r"residual deviance", r"^value$")
        check_metric(res, rows, "GLM Poisson AIC", "glm_poisson", og["aic"], 2e-3, r"model summary", r"^aic$", r"^value$")

    if "contingency_2x2_biv" in present_ids:
        oc = O12["contingency_2x2"]
        check_metric(res, rows, "2x2 Pearson chi2", "contingency_2x2_biv", oc["pearson_chi2"], 2e-3, r"tests of independence", None, r"^statistic$", where=(r"^test$", r"^pearson"))
        check_metric(res, rows, "2x2 LR G2", "contingency_2x2_biv", oc["lr_g2"], 2e-3, r"tests of independence", None, r"^statistic$", where=(r"^test$", r"^likelihood ratio"))
    if "contingency_2x2_exact" in present_ids:
        check_metric(res, rows, "2x2 Fisher exact p", "contingency_2x2_exact", O12["contingency_2x2"]["fisher_p"], 2e-3, r"tests of independence", r"^exact$", r"^fisher exact p$")
    if "goodness_of_fit_mendel" in present_ids:
        check_metric(res, rows, "Mendel GOF chi2", "goodness_of_fit_mendel", O12["goodness_of_fit"]["chi2"], 2e-3, r"goodness of fit", None, r"^statistic$", where=(r"^test$", r"^pearson"))
    if "stratified_cmh" in present_ids:
        check_metric(res, rows, "Stratified MH Common OR", "stratified_cmh", O12["stratified_cmh"]["mh_odds_ratio"], 2e-3, r"common odds ratio", r"^mantel", r"^odds ratio$")
        check_metric(res, rows, "Stratified CMH chi2 (uncorr)", "stratified_cmh", O12["stratified_cmh"]["cmh_chi2_nocorr"], 2e-3, r"cochran", r"general association", r"^value$")
        check_metric(res, rows, "Stratified CMH chi2 (corr)", "stratified_cmh", O12["stratified_cmh"]["cmh_chi2_corr"], 2e-3, r"cochran", r"continuity corrected", r"^value$")

    if "correlations_3var" in present_ids:
        om = O12["multivariate"]
        check_metric(res, rows, "Correlations r(X,Y)", "correlations_3var", om["r_xy"], 1e-3, r"^pearson correlations", r"^x$", r"^y$")
        check_metric(res, rows, "Partial r(X,Y|Z)", "correlations_3var", om["partial_xy_given_z"], 2e-3, r"^partial correlations", r"^x$", r"^partial r$", where=(r"^by column$", r"^y$"))
    if "pca_cor_3var" in present_ids:
        check_metric(res, rows, "PCA (cor) Eigenvalue 1", "pca_cor_3var", O12["multivariate"]["pca_cor_eig"][0], 2e-3, r"eigen|variance|component", r"1|pc1", r"eigen|value")
    if "pca_cov_3var" in present_ids:
        check_metric(res, rows, "PCA (cov) Eigenvalue 1", "pca_cov_3var", O12["multivariate"]["pca_cov_eig"][0], 2e-3, r"eigen|variance|component", r"1|pc1", r"eigen|value")
    if "item_analysis_alpha" in present_ids:
        check_metric(res, rows, "Cronbach's Alpha", "item_analysis_alpha", O12["item_analysis"]["cronbach_alpha"], 2e-3, r"^reliability", r"^cronbach", r"^value$")
    if "manova_oneway" in present_ids:
        oman = O12["manova"]
        check_metric(res, rows, "MANOVA Pillai", "manova_oneway", oman["pillai"], 2e-3, r"^multivariate tests", r"pillai", r"^value$")
        check_metric(res, rows, "MANOVA Wilks", "manova_oneway", oman["wilks"], 2e-3, r"^multivariate tests", r"wilks", r"^value$")
        check_metric(res, rows, "MANOVA Hotelling-Lawley", "manova_oneway", oman["hotelling_lawley"], 2e-3, r"^multivariate tests", r"hotelling", r"^value$")
        check_metric(res, rows, "MANOVA Roy", "manova_oneway", oman["roy"], 2e-3, r"^multivariate tests", r"roy", r"^value$")

    osv = O12["survival"]
    if "survival_km_logrank" in present_ids:
        check_metric(res, rows, "Survival Log-Rank chi2", "survival_km_logrank", osv["logrank_chi2"], 2e-3, r"log-rank", r"df 1", r"observed events")
        check_metric(res, rows, "Survival Placebo Median=8", "survival_km_logrank", osv["km_placebo_median"], 1e-3, r"summary|median", r"placebo", r"median")
    if "cox_ph_efron" in present_ids:
        check_metric(res, rows, "Cox PH (Efron) beta", "cox_ph_efron", osv["cox_efron_beta"], 2e-3, r"parameter|coef|hazard", r"trtnum", r"est|coef|beta|log")
        check_metric(res, rows, "Cox PH (Efron) HR", "cox_ph_efron", osv["cox_efron_hr"], 2e-3, r"parameter|coef|hazard", r"trtnum", r"hazard|hr")
    if "cox_ph_breslow" in present_ids:
        check_metric(res, rows, "Cox PH (Breslow) beta", "cox_ph_breslow", osv["cox_breslow_beta"], 2e-3, r"parameter|coef|hazard", r"trtnum", r"est|coef|beta|log")
    if "weibull_mle_placebo" in present_ids:
        check_metric(res, rows, "Weibull MLE shape", "weibull_mle_placebo", osv["weibull_placebo_shape"], 2e-3, r"parameter|weibull|fit", r"shape|β|beta", r"^estimate$")
        check_metric(res, rows, "Weibull MLE scale", "weibull_mle_placebo", osv["weibull_placebo_scale"], 2e-3, r"parameter|weibull|fit", r"scale|η|eta|α", r"^estimate$")

    oq = O12["quality"]
    if "control_chart_xbar_r" in present_ids:
        check_metric(res, rows, "Xbar-R Center", "control_chart_xbar_r", oq["xbar_center"], 1e-3, r"^mean chart", r"^limit_0$", r"^center$")
        check_metric(res, rows, "Xbar-R UCL", "control_chart_xbar_r", oq["xbar_ucl"], 2e-3, r"^mean chart", r"^limit_0$", r"^upper$")
    if "process_capability" in present_ids:
        check_metric(res, rows, "Process Capability Pp", "process_capability", oq["pp"], 2e-3, r"capability indices", r"^pp\b", r"^estimate$")
        check_metric(res, rows, "Process Capability Ppk", "process_capability", oq["ppk"], 2e-3, r"capability indices", r"^ppk\b", r"^estimate$")
        check_metric(res, rows, "Process Capability Cpk (Rbar)", "process_capability", oq["cpk_rbar"], 3e-3, r"capability indices", r"^cpk\b", r"^estimate$")
    if "power_one_sample_z" in present_ids:
        check_metric(res, rows, "Power (1-sample z, n=32)", "power_one_sample_z", O12["power"]["one_sample_z_power_n32"], 2e-3, None, r"power", r"power|value|est")
    if "power_one_sample_z_n" in present_ids:
        check_metric(res, rows, "Sample Size (1-sample z, 80%)", "power_one_sample_z_n", O12["power"]["one_sample_z_n_for_80pct"], 1e-6, r"^result", r"^sample size", r"^value$")

    if "mixed_oneway_reml" in present_ids:
        omm = O12["phase2_mixed"]
        check_metric(res, rows, "Mixed 1-way Intercept (13)", "mixed_oneway_reml", omm["oneway_intercept"], 1e-3, r"fixed|parameter", r"intercept", r"^estimate$")
        check_metric(res, rows, "Mixed 1-way SE(Intercept)", "mixed_oneway_reml", omm["oneway_se_intercept"], 2e-3, r"fixed|parameter", r"intercept", r"std|se|error")
        check_metric(res, rows, "Mixed 1-way Var(Batch)", "mixed_oneway_reml", omm["oneway_var_group"], 2e-3, r"variance|random", r"batch", r"var|est|component")
        check_metric(res, rows, "Mixed 1-way Var(Resid)", "mixed_oneway_reml", omm["oneway_var_resid"], 2e-3, r"variance|random", r"resid", r"var|est|component")
    if "mixed_paired_reml" in present_ids:
        omm = O12["phase2_mixed"]
        check_metric(res, rows, "Mixed Paired Trt beta", "mixed_paired_reml", omm["paired_beta_trt"], 2e-3, r"^fixed effects", r"^trt", r"^estimate$", allow_abs=True)
        check_metric(res, rows, "Mixed Paired Trt SE", "mixed_paired_reml", omm["paired_se_trt"], 2e-3, r"fixed|parameter", r"trt", r"std|se|error")
        check_metric(res, rows, "Mixed Paired Satterthwaite df=7", "mixed_paired_reml", omm["paired_df_trt"], 2e-3, r"^tests by fixed effect", r"^trt$", r"^den df$")
        check_metric(res, rows, "Mixed Paired Var(Subject)", "mixed_paired_reml", omm["paired_var_subj"], 2e-3, r"variance|random", r"subject", r"var|est|component")
        check_metric(res, rows, "Mixed Paired Var(Resid)", "mixed_paired_reml", omm["paired_var_resid"], 2e-3, r"variance|random", r"resid", r"var|est|component")

    if "nl_michaelis_menten" in present_ids:
        onl = O12["phase2_nonlinear"]
        check_metric(res, rows, "NL Michaelis-Menten Vmax", "nl_michaelis_menten", onl["mm_vmax"], 2e-3, r"parameter|coef", r"v|max|a|top", r"^estimate$")
        check_metric(res, rows, "NL Michaelis-Menten Km", "nl_michaelis_menten", onl["mm_km"], 2e-3, r"parameter|coef", r"k|half|b", r"^estimate$")
    if "nl_exponential" in present_ids:
        onl = O12["phase2_nonlinear"]
        check_metric(res, rows, "NL Exponential a", "nl_exponential", onl["exp_a"], 2e-3, r"parameter|coef", r"^a$|scale|init", r"^estimate$")
        check_metric(res, rows, "NL Exponential b", "nl_exponential", onl["exp_b"], 2e-3, r"parameter|coef", r"^b$|rate|growth", r"^estimate$")

    if "ordinal_logistic" in present_ids:
        oon = O12["phase2_ordinal_nominal"]
        check_metric(res, rows, "Ordinal Logit slope |beta|", "ordinal_logistic", oon["ord_beta"], 2e-3, r"^parameter estimates", r"^x$", r"^estimate$", allow_abs=True)
        check_metric(res, rows, "Ordinal Logit SE(beta)", "ordinal_logistic", oon["ord_se_beta"], 2e-3, r"parameter|coef", r"^x$", r"std|se|error")
        check_metric(res, rows, "Ordinal Logit AIC", "ordinal_logistic", oon["ord_aic"], 2e-3, r"summary|fit", r"^aic$", r"^value$")
    if "nominal_logistic" in present_ids:
        oon = O12["phase2_ordinal_nominal"]
        check_metric(res, rows, "Nominal Logit slope (B vs A)", "nominal_logistic", oon["nom_b1_B"], 2e-3, r"^parameter estimates", r"^x$", r"^estimate$", nth=0)
        check_metric(res, rows, "Nominal Logit slope (C vs A)", "nominal_logistic", oon["nom_b1_C"], 2e-3, r"^parameter estimates", r"^x$", r"^estimate$", nth=1)
        check_metric(res, rows, "Nominal Logit AIC", "nominal_logistic", oon["nom_aic"], 2e-3, r"summary|fit", r"^aic$", r"^value$")

    if "ts_series_desc" in present_ids:
        ots = O12["phase2_timeseries"]
        check_metric(res, rows, "TS ACF lag 1", "ts_series_desc", ots["acf1"], 2e-3, r"autocorrel|acf", r"^1$|lag 1", r"acf|auto|value")
        check_metric(res, rows, "TS ACF lag 2", "ts_series_desc", ots["acf2"], 2e-3, r"^autocorrelations", r"^2$", r"^autocorrelation$")
    if "ts_arima_100" in present_ids:
        ots = O12["phase2_timeseries"]
        check_metric(res, rows, "ARIMA(1,0,0) phi1", "ts_arima_100", ots["ar1_phi"], 5e-3, r"parameter|coef", r"ar|phi|φ", r"^estimate$")
        check_metric(res, rows, "ARIMA(1,0,0) mean/const", "ts_arima_100", ots["ar1_mu"], 5e-3, r"parameter|coef", r"mean|const|intercept|μ", r"^estimate$")
        check_metric(res, rows, "ARIMA(1,0,0) 1-step forecast", "ts_arima_100", ots["ar1_forecast_1"], 5e-3, r"forecast", r"^1$|31|row_0", r"forecast|point|pred")
    if "ts_decomp_add" in present_ids:
        check_metric(res, rows, "Decomp Seasonal S1=-2", "ts_decomp_add", -2.0, 1e-3, r"season", r"^1$|season 1|row_0", r"index|effect|season|value")
        check_metric(res, rows, "Decomp Seasonal S3=+3", "ts_decomp_add", 3.0, 1e-3, r"season", r"^3$|season 3|row_2", r"index|effect|season|value")

    ob = O12["phase2_bayesian"]
    if "bayes_prop_flat" in present_ids:
        check_metric(res, rows, "Bayes Prop (flat) Mean", "bayes_prop_flat", ob["prop_flat_mean"], 2e-3, r"posterior|summary", r"prop|p|mean|yes", r"mean|est|value")
        check_metric(res, rows, "Bayes Prop (flat) 95% Lo", "bayes_prop_flat", ob["prop_flat_ci_lo"], 3e-3, r"^posterior summary", r"^proportion$", r"^lower 95%$")
        check_metric(res, rows, "Bayes Prop (flat) 95% Hi", "bayes_prop_flat", ob["prop_flat_ci_hi"], 3e-3, r"^posterior summary", r"^proportion$", r"^upper 95%$")
    if "bayes_prop_jeffreys" in present_ids:
        check_metric(res, rows, "Bayes Prop (Jeffreys) Mean", "bayes_prop_jeffreys", ob["prop_jeffreys_mean"], 2e-3, r"posterior|summary", r"prop|p|mean|yes", r"mean|est|value")
    if "bayes_mean_jeffreys" in present_ids:
        check_metric(res, rows, "Bayes Mean (Jeffreys) Mean", "bayes_mean_jeffreys", ob["mean_jeffreys_mean"], 1e-3, r"posterior|summary", r"mean|μ|mu", r"mean|est|value")
    if "bayes_rate_jeffreys" in present_ids:
        check_metric(res, rows, "Bayes Rate (Jeffreys) Mean", "bayes_rate_jeffreys", ob["rate_jeffreys_mean"], 2e-3, r"posterior|summary", r"rate|λ|lambda|mean", r"mean|est|value")
    if "bf_onesample_jzs" in present_ids:
        check_metric(res, rows, "Bayes Factor 1-sample BF10", "bf_onesample_jzs", ob["bf10_onesample"], 5e-3, r"bayes factor", None, r"^bf₁₀$")
        check_metric(res, rows, "Bayes Factor 1-sample ln(BF10)", "bf_onesample_jzs", ob["log_bf10_onesample"], 5e-3, r"bayes factor", None, r"ln bf₁₀")

    if "adv_n2_onesample" in present_ids:
        check_metric(res, rows, "Adv n=2 One-sample t=1.0", "adv_n2_onesample", 1.0, 1e-3, r"tests", r"t =", r"^statistic$")
        check_metric(res, rows, "Adv n=2 One-sample p=0.5", "adv_n2_onesample", 0.5, 1e-3, r"tests", r"t =", r"^p-value$")
    if "adv_scale_1e100" in present_ids:
        oadv = O12["phase2_adversarial"]
        check_metric(res, rows, "Adv Scale 1e100 Mean", "adv_scale_1e100", oadv["scale_1e100_mean"], 1e-3, r"summary", r"^mean$")
        check_metric(res, rows, "Adv Scale 1e100 SD", "adv_scale_1e100", oadv["scale_1e100_sd"], 1e-3, r"summary", r"std|standard dev")
    if "adv_scale_1e_100" in present_ids:
        oadv = O12["phase2_adversarial"]
        check_metric(res, rows, "Adv Scale 1e-100 Mean", "adv_scale_1e_100", oadv["scale_1e_100_mean"], 1e-3, r"summary", r"^mean$")
        check_metric(res, rows, "Adv Scale 1e-100 SD", "adv_scale_1e_100", oadv["scale_1e_100_sd"], 1e-3, r"summary", r"std|standard dev")

    # -------------------------------------------------------------------------
    # PHASE 3 EXHAUSTIVE REPORT BENCHMARKS (Suites 19–25)
    # -------------------------------------------------------------------------
    if "proportions_one_sample" in present_ids:
        check_metric(res, rows, "Proportions p_hat=0.70", "proportions_one_sample", O3["proportions"]["p_hat"], 2e-3, r"^proportion of outcome", r"^all rows$", r"^proportion$")
    if "rates_one_sample" in present_ids:
        check_metric(res, rows, "Rates lambda_hat=2.50", "rates_one_sample", O3["rates"]["rate_hat"], 2e-3, r"^rates$", r"^all rows$", r"^rate$")
    if "crossover_bioeq" in present_ids:
        o_xo = O3["crossover"]
        check_metric(res, rows, "Crossover GMR", "crossover_bioeq", o_xo["gmr"], 2e-3, r"average equivalence", None, r"^estimate$")
        check_metric(res, rows, "Crossover log diff", "crossover_bioeq", o_xo["diff_log"], 2e-3, r"treatment, period", r"treatment", r"^estimate$")
        check_metric(res, rows, "Crossover SE(diff)", "crossover_bioeq", o_xo["se_diff"], 2e-3, r"treatment, period", r"treatment", r"std error")
    if "factorial_rm" in present_ids:
        o_rm = O3["repeated_measures"]
        check_metric(res, rows, "Repeated Measures F", "factorial_rm", o_rm["F"], 2e-3, None, r"cond", r"^f$|ratio|stat")
        check_metric(res, rows, "Repeated Measures GG eps", "factorial_rm", o_rm["gg_eps"], 3e-3, r"^sphericity", r"^cond$", r"^gg ε$")
    if "nested_comparison" in present_ids:
        o_ne = O3["nested"]
        check_metric(res, rows, "Nested F(Group)=54", "nested_comparison", o_ne["F_group"], 2e-3, r"nested analysis", r"^group$", r"f ratio")
        check_metric(res, rows, "Nested F(Subj)=3", "nested_comparison", o_ne["F_subj"], 2e-3, r"nested analysis", r"subj", r"f ratio")
    if "method_comparison" in present_ids:
        o_mc = O3["method_comparison"]
        check_metric(res, rows, "Deming Slope", "method_comparison", o_mc["deming_slope"], 2e-3, r"^deming", r"^slope$", r"^estimate$")
        check_metric(res, rows, "Deming Intercept", "method_comparison", o_mc["deming_intercept"], 2e-3, r"^deming", r"^intercept$", r"^estimate$")
        check_metric(res, rows, "Passing-Bablok Slope", "method_comparison", o_mc["pb_slope"], 2e-3, r"^passing", r"^slope$", r"^estimate$")
        check_metric(res, rows, "Passing-Bablok Intercept", "method_comparison", o_mc["pb_intercept"], 2e-3, r"^passing", r"^intercept$", r"^estimate$")
    if "dose_response_probit" in present_ids:
        o_dr = O3["dose_response"]
        check_metric(res, rows, "Dose-Response Probit Slope", "dose_response_probit", o_dr["probit_slope"], 2e-3, r"parameter", r"slope", r"^estimate$")
        check_metric(res, rows, "Dose-Response Probit ED50=4", "dose_response_probit", o_dr["ed50"], 2e-3, r"effective doses", None, r"^dose")
    if "pk_nca_linear" in present_ids:
        true_pk_thalf = O3["pk"]["t_half"]  # corrected in oracle_corrections.json
        true_pk_cl = O3["pk"]["cl_lin"]
        check_metric(res, rows, "PK Cmax=12", "pk_nca_linear", 12.0, 1e-3, None, None, r"cmax")
        check_metric(res, rows, "PK Tmax=1", "pk_nca_linear", 1.0, 1e-3, None, None, r"tmax")
        check_metric(res, rows, "PK AUC_0-t=73.7", "pk_nca_linear", 73.7, 2e-3, r"^parameters by subject", r"^s1$", r"^auc 0–t$")
        check_metric(res, rows, "PK Half-life=5.0909", "pk_nca_linear", true_pk_thalf, 2e-3, None, None, r"half|t½|t1/2")
        check_metric(res, rows, "PK CL=1.3048", "pk_nca_linear", true_pk_cl, 2e-3, r"^parameters by subject", r"^s1$", r"^cl$")
    if "auc_bailer" in present_ids:
        check_metric(res, rows, "AUC Net Area=18.0", "auc_bailer", O3["auc"]["net_area"], 1e-3, r"^area under the curve", r"^y$", r"^net area$")
        check_metric(res, rows, "AUC Bailer SE=2.0616", "auc_bailer", O3["auc"]["bailer_se"], 2e-3, r"^area under the curve", r"^y$", r"^std error$")
    if "treatment_effects_dr" in present_ids:
        check_metric(res, rows, "Treatment Effects ATE≈5.0", "treatment_effects_dr", 5.0, 0.01, r"treatment effect", r"mean difference", r"^estimate$")

    if "attribute_chart_p" in present_ids:
        check_metric(res, rows, "Attribute p-chart CL=0.04", "attribute_chart_p", O3["attribute_chart"]["pbar"], 2e-3, r"^chart summary", r"^center line$", r"^value$")
        check_metric(res, rows, "Attribute p-chart UCL", "attribute_chart_p", O3["attribute_chart"]["p_ucl"], 3e-3, None, None, r"upper|ucl")
    if "acceptance_sampling" in present_ids:
        check_metric(res, rows, "Acceptance Sampling Pa(0.02)", "acceptance_sampling", O3["acceptance_sampling"]["pa_at_0.02"], 3e-3, r"^plan comparison", r"^plan 1$", r"^pa at p₁$")
    if "gauge_study_crossed" in present_ids:
        o_grr = O3["gauge_rr"]
        check_metric(res, rows, "Gauge R&R Var(Repeat)=0.02", "gauge_study_crossed", o_grr["var_repeat_unpooled"], 3e-3, r"^variance components", r"^\s*repeatability$", r"^variance$")
        check_metric(res, rows, "Gauge R&R Var(Part)=62.25", "gauge_study_crossed", o_grr["var_part_unpooled"], 3e-3, r"^variance components", r"^\s*part-to-part$", r"^variance$")
    if "gauge_linearity" in present_ids:
        check_metric(res, rows, "Gauge Linearity Slope=0.05", "gauge_linearity", O3["gauge_linearity"]["slope"], 2e-3, r"^bias and linearity summary", r"^linearity slope", r"^value$")
        check_metric(res, rows, "Gauge Linearity Avg Bias=0.2", "gauge_linearity", O3["gauge_linearity"]["avg_bias"], 2e-3, r"^bias and linearity summary", r"^average bias$", r"^value$")
    if "gauge_repeatability" in present_ids:
        check_metric(res, rows, "Gauge Repeatability Cg", "gauge_repeatability", O3["gauge_repeatability"]["cg"], 2e-3, r"gauge capability", r"^cg =", r"^value$")
        check_metric(res, rows, "Gauge Repeatability Cgk", "gauge_repeatability", O3["gauge_repeatability"]["cgk"], 2e-3, r"gauge capability", r"^cgk =", r"^value$")
    if "intraclass_corr" in present_ids:
        check_metric(res, rows, "ICC(2,1) Agreement", "intraclass_corr", O3["icc"]["icc_21"], 3e-3, r"intraclass", r"^two-way random, agreement, single", r"^icc$")
        check_metric(res, rows, "ICC(3,1) Consistency", "intraclass_corr", O3["icc"]["icc_31"], 3e-3, r"intraclass", r"^two-way mixed, consistency, single", r"^icc$")
    if "attribute_agreement" in present_ids:
        check_metric(res, rows, "Attribute Agreement Kappa=0.70", "attribute_agreement", O3["attribute_agreement"]["kappa"], 2e-3, r"^pairs of appraisers", r"^a1$", r"^kappa$")

    if "survival_regression_weib" in present_ids:
        o_sr = O3["survival_regression"]
        check_metric(res, rows, "Weibull AFT beta1", "survival_regression_weib", o_sr["b1"], 2e-3, r"parameter|coef", r"^x$", r"^estimate$")
        check_metric(res, rows, "Weibull AFT Time Ratio", "survival_regression_weib", o_sr["time_ratio"], 2e-3, r"time ratios", r"^x$", r"^time ratio$")
    if "competing_risks" in present_ids:
        check_metric(res, rows, "Competing Risks CIF1(14)", "competing_risks", O3["competing_risks"]["cif1_at_14"], 2e-3, r"^cumulative incidence estimates", r"^c1$", r"^cumulative incidence$", where=(r"^time$", r"^14$"))
    if "reliability_growth" in present_ids:
        o_rg = O3["reliability_growth"]
        check_metric(res, rows, "Crow-AMSAA Beta (MLE)", "reliability_growth", o_rg["beta_mle"], 2e-3, r"power-law", r"maximum likelihood", r"^estimate$")
        check_metric(res, rows, "Crow-AMSAA Scale (unbiased)", "reliability_growth", o_rg["lambda_unbiased"], 2e-3, r"power-law", r"scale", r"^estimate$")
    if "reliability_test_plan" in present_ids:
        check_metric(res, rows, "Rel Test Plan Demo Units=29", "reliability_test_plan", 29.0, 1e-6, r"^demonstration plan", r"^units on test$", r"^value$")

    if "outlier_distances" in present_ids:
        check_metric(res, rows, "Mahalanobis Outlier Row 10", "outlier_distances", O3["outlier_distances"]["mahal_row10"], 2e-3, None, r"10|row_9", r"mahal|dist|value")
    if "correspondence_anal" in present_ids:
        ca_dims = [m[3] for m in find_cell(rows, "correspondence_anal", sec_pat=r"^inertia", col_pat=r"^inertia$")]
        if ca_dims:
            tot_in = sum(ca_dims)
            exp_in = O3["correspondence"]["total_inertia"]
            err_in = abs(tot_in - exp_in) / exp_in
            res.append(("PASS" if err_in <= 2e-3 else "FAIL", "Correspondence Total Inertia", tot_in, exp_in, err_in, f"sum({ca_dims})"))

    if "bayesian_model_hmc" in present_ids:
        check_metric(res, rows, "Bayesian HMC beta(x1)≈3.0", "bayesian_model_hmc", 3.0, 0.05, r"^posterior summary", r"^x1$", r"^mean$")
        check_metric(res, rows, "Bayesian HMC beta(x2)≈-1.5", "bayesian_model_hmc", -1.5, 0.08, r"^posterior summary", r"^x2$", r"^mean$")
    if "adaptive_splines_mars" in present_ids:
        check_metric(res, rows, "MARS Hinge R^2 > 0.99", "adaptive_splines_mars", 1.0, 0.01, None, r"r²|r2|r-sq", r"val|r²|train|est")

    if "mixture_model_quad" in present_ids:
        check_metric(res, rows, "Mixture b1=10", "mixture_model_quad", 10.0, 1e-3, r"parameter|coef", r"^x1$", r"^estimate$")
        check_metric(res, rows, "Mixture b2=20", "mixture_model_quad", 20.0, 1e-3, r"parameter|coef", r"^x2$", r"^estimate$")
        check_metric(res, rows, "Mixture b3=30", "mixture_model_quad", 30.0, 1e-3, r"parameter|coef", r"^x3$", r"^estimate$")
        check_metric(res, rows, "Mixture b12=12", "mixture_model_quad", 12.0, 1e-3, r"parameter|coef", r"x1.*x2", r"^estimate$")
    if "signal_to_noise" in present_ids:
        check_metric(res, rows, "Taguchi S/N Row 1=20.7557", "signal_to_noise", O3["doe"]["taguchi_sn_larger"], 2e-3, r"^ratio by run", r"^1$", r"^ratio \(db\)$")
    if "permutation_test_exact" in present_ids:
        check_metric(res, rows, "Permutation Exact p=0.10", "permutation_test_exact", 0.10, 1e-3, r"permutation test", r"p-value", r"^value$")
    if "trend_models_lin" in present_ids:
        check_metric(res, rows, "Trend Model Linear Slope=2.0", "trend_models_lin", 2.0, 1e-3, r"coefficients", r"β₁", r"^estimate$")

    # -------------------------------------------------------------------------
    # ADDITIONAL QUANTITATIVE CHECKS FOR FORMERLY SMOKE-TESTED PHASE 3 ANALYSES
    # -------------------------------------------------------------------------
    if "multiway_table" in present_ids:
        check_metric(res, rows, "Multiway Table E Mean=20", "multiway_table", 20.0, 1e-6, r"multi-way", r"^e$", r"all.*mean")
    if "multiple_response" in present_ids:
        check_metric(res, rows, "Multiple Resp Web % cases", "multiple_response", 66.6667, 1e-3, r"response freq", r"^web$", r"% of cases")
        check_metric(res, rows, "Multiple Resp Web % resp", "multiple_response", 36.3636, 1e-3, r"response freq", r"^web$", r"% of responses")
    if "many_tests_welch" in present_ids:
        check_metric(res, rows, "Many-Tests Significant=2", "many_tests_welch", 2.0, 1e-6, r"summary", r"0\.05", r"^value$")
    if "screening_linear" in present_ids:
        check_metric(res, rows, "Screening q<=0.05 = 2", "screening_linear", 2.0, 1e-6, r"summary", r"q ≤ 0\.05", r"^value$")
    if "ewma_chart" in present_ids:
        check_metric(res, rows, "EWMA Target Mean=10", "ewma_chart", OC["ewma_cusum"]["mean"], 1e-4, r"settings", r"target mean", r"^value$")
        check_metric(res, rows, "EWMA Sigma (MR/d2)", "ewma_chart", OC["ewma_cusum"]["sigma_mr"], 1e-3, r"settings", r"moving range", r"^value$")
    if "cusum_chart" in present_ids:
        check_metric(res, rows, "CUSUM K=0.5*sigma", "cusum_chart", OC["ewma_cusum"]["cusum_K"], 1e-3, r"settings", r"reference value", r"^value$")
        check_metric(res, rows, "CUSUM H=5*sigma", "cusum_chart", OC["ewma_cusum"]["cusum_H"], 1e-3, r"settings", r"decision interval", r"^value$")
    if "attribute_capability" in present_ids:
        check_metric(res, rows, "Attr Cap % Defective=4%", "attribute_capability", OC["attribute_capability"]["pct_defective"], 1e-4, r"percent defective", r"% defective", r"^estimate$")
        check_metric(res, rows, "Attr Cap Lower 95% CP", "attribute_capability", OC["attribute_capability"]["cp_lo_pct"], 1e-3, r"percent defective", r"% defective", r"lower 95")
    if "anom_means" in present_ids:
        check_metric(res, rows, "ANOM Overall Mean=11.54", "anom_means", OC["anom"]["overall_mean"], 1e-4, r"summary", r"overall mean", r"^value$")
        check_metric(res, rows, "ANOM RMSE=0.71204", "anom_means", OC["anom"]["rmse"], 1e-3, r"summary", r"root mean", r"^value$")
    if "pareto_chart" in present_ids:
        check_metric(res, rows, "Pareto Wear=45%", "pareto_chart", 45.0, 1e-6, r"categories", r"^wear$", r"^percent$")
        check_metric(res, rows, "Pareto Vibration Cum=70%", "pareto_chart", 70.0, 1e-6, r"categories", r"^vibration$", r"cumulative")
    if "multi_vari" in present_ids:
        check_metric(res, rows, "Multi-Vari Between Range=4", "multi_vari", 4.0, 1e-6, r"variation", r"between", r"average range")
        check_metric(res, rows, "Multi-Vari Within Range=1.75", "multi_vari", 1.75, 1e-6, r"^variation by factor", r"^within cells", r"^average range of means$")
    if "attribute_gauge" in present_ids:
        check_metric(res, rows, "Attr Gauge Bias=0", "attribute_gauge", 0.0, 1e-4, r"bias and repeat", r"^bias", r"^value$")
    if "repairable_systems" in present_ids:
        check_metric(res, rows, "Repairable Mean Repairs=5/3", "repairable_systems", 5.0 / 3.0, 1e-3, r"summary", None, r"mean repairs")
    if "warranty_returns" in present_ids:
        check_metric(res, rows, "Warranty M1 Frac Ret=0.038", "warranty_returns", 0.038, 1e-4, r"shipments", r"^m1$", r"fraction")
    if "clustering_kmeans" in present_ids:
        check_metric(res, rows, "K-means Cluster 1 WSS=0.84", "clustering_kmeans", OC["clustering"]["cluster1_wss"], 1e-3, r"cluster summary", r"^1$", r"within-cluster")
    if "clustering_hier" in present_ids:
        check_metric(res, rows, "Hierarchical Cluster 1 N=8", "clustering_hier", 8.0, 1e-6, r"cluster summary", r"^1$", r"^rows$")
    if "principal_coords" in present_ids:
        check_metric(res, rows, "PCoA Negative Eig=0", "principal_coords", 0.0, 1e-6, r"summary", r"negative eigen", r"^value$")
    if "embedding_mds" in present_ids:
        check_metric(res, rows, "Classical MDS Positive=100%", "embedding_mds", 100.0, 1e-3, r"^fit$", r"share of", r"^value$")
    if "sentiment_analysis" in present_ids:
        check_metric(res, rows, "Sentiment Positive Docs=4", "sentiment_analysis", 4.0, 1e-6, r"summary", r"positive doc", r"^value$")
    if "bayesian_linear_model" in present_ids:
        check_metric(res, rows, "Bayes LM Top Model R2=1", "bayesian_linear_model", 1.0, 1e-3, r"^models", r"^x1 \+ x2$", r"^r²$")
    if "model_comparison" in present_ids:
        check_metric(res, rows, "Model Comp p_good RMSE=0.01", "model_comparison", 0.01, 1e-4, r"fit measures", r"^p_good$", r"^rmse$")
    if "imputation_em" in present_ids:
        check_metric(res, rows, "Imputation EM Mean≈5.5", "imputation_em", 5.5, 2e-3, r"missing values", r"^a$", r"mean after")
    if "response_surface" in present_ids:
        check_metric(res, rows, "RSM Exact Quadratic R2=1", "response_surface", 1.0, 1e-4, r"model summary", r"^r²$", r"^value$")
    if "several_responses" in present_ids:
        check_metric(res, rows, "Several Responses y R2=1", "several_responses", 1.0, 1e-4, r"model fits", r"^y$", r"^r²$")
    if "design_evaluation" in present_ids:
        check_metric(res, rows, "Design Eval Error DF=5", "design_evaluation", 5.0, 1e-6, r"design summary", r"error degrees", r"^design$")
    if "bootstrap_dist" in present_ids:
        check_metric(res, rows, "Bootstrap Est Mean=6.5", "bootstrap_dist", 6.5, 1e-4, r"bootstrap", r"mean", r"^estimate$")
    if "curve_calculus_rep" in present_ids:
        check_metric(res, rows, "Curve Calculus Max Slope", "curve_calculus_rep", OC["curve_calculus"]["max_central_slope"], 1e-3, r"summary", r"^y$", r"largest slope")
    if "spectrum_peaks_rep" in present_ids:
        check_metric(res, rows, "Spectrum Peaks Count=1", "spectrum_peaks_rep", 1.0, 1e-6, r"summary", None, r"peaks found")

    # -------------------------------------------------------------------------
    # SUITE 26 & 27 QUANTITATIVE BENCHMARKS (Sub-Variants & MI Pooling)
    # -------------------------------------------------------------------------
    if "attr_chart_c" in present_ids:
        check_metric(res, rows, "Attr c-chart CL=4.0", "attr_chart_c", OC["attr_c_chart"]["center"], 1e-4, None, r"limit_0", r"^center$")
        check_metric(res, rows, "Attr c-chart UCL=10.0", "attr_chart_c", OC["attr_c_chart"]["ucl"], 1e-3, None, r"limit_0", r"^upper$")
    if "glm_gamma_log" in present_ids:
        check_metric(res, rows, "GLM Gamma (log) beta0", "glm_gamma_log", OC["glm_gamma_log"]["beta0"], 2e-3, r"parameter|coef", r"intercept", r"^estimate$")
        check_metric(res, rows, "GLM Gamma (log) beta1", "glm_gamma_log", OC["glm_gamma_log"]["beta1"], 2e-3, r"parameter|coef", r"^x$", r"^estimate$")
    if "glm_probit" in present_ids:
        check_metric(res, rows, "GLM Probit beta0", "glm_probit", OC["glm_probit"]["beta0"], 2e-3, r"parameter|coef", r"intercept", r"^estimate$")
        check_metric(res, rows, "GLM Probit beta1", "glm_probit", OC["glm_probit"]["beta1"], 2e-3, r"parameter|coef", r"^x$", r"^estimate$")
    if "surv_reg_exp" in present_ids:
        check_metric(res, rows, "Exp AFT beta1", "surv_reg_exp", OC["surv_reg_exp"]["beta1"], 2e-3, r"parameter|coef", r"^x$", r"^estimate$")
        check_metric(res, rows, "Exp AFT Time Ratio", "surv_reg_exp", OC["surv_reg_exp"]["time_ratio"], 2e-3, r"time ratios", r"^x$", r"^time ratio$")
    if "cmp_fieller" in present_ids:
        check_metric(res, rows, "Fieller Ratio A/B=0.7328", "cmp_fieller", OC["fieller"]["ratio_a_over_b"], 2e-3, r"^ratio of means", None, r"^ratio$")
    if "power_t1" in present_ids:
        check_metric(res, rows, "Power 1-sample t (n=20)", "power_t1", OC["power_t1"]["power_n20"], 2e-3, None, r"power", r"power|value|est")
    if "bayes_two_prop_diff" in present_ids:
        check_metric(res, rows, "Bayes 2-Prop Diff=1/3", "bayes_two_prop_diff", OC["bayes_two_prop"]["diff_flat_mean"], 2e-3, r"^posterior summary", r"^proportion g1 − g2$", r"^mean$")
    if "mi_pooled_lm" in present_ids:
        check_metric(res, rows, "MI Rubin Pooled Slope≈2.0", "mi_pooled_lm", 2.0, 0.05, r"pool", r"^x$", r"^estimate$")

    # Check for unexpected NaN/Inf (ignoring expected limit_0.center / limit_0.lower on one-sided upper-only charts)
    unexpected_nans = [
        r for r in rows
        if str(r.get("actual", "")).strip().lower() in ("nan", "inf", "-inf", "infinity", "-infinity")
        and not (r.get("row_label", "").startswith("limit_") and r.get("col_label") in ("center", "lower"))
    ]

    n_p = sum(1 for r in res if r[0] == "PASS")
    n_f = sum(1 for r in res if r[0] == "FAIL")
    n_m = sum(1 for r in res if r[0] == "MISSING")
    n_a = sum(1 for r in res if r[0] == "AMBIGUOUS")

    print("\n=== PART 2: REPORT-LEVEL QUANTITATIVE BENCHMARK AUDIT ===")
    print(f"  PASS               : {n_p}")
    print(f"  FAIL               : {n_f}")
    print(f"  MISSING            : {n_m}")
    print(f"  AMBIGUOUS          : {n_a}")
    print(f"  Unexpected NaN/Inf : {len(unexpected_nans)}")
    print()
    for status, label, act, exp, err, info in res:
        if status == "PASS":
            print(f"  [PASS]    {label:35s} actual={act:<14.6g} expected={exp:<14.6g} rel_err={err:.2e}")
        elif status == "FAIL":
            print(f"  [FAIL]    {label:35s} actual={act:<14.6g} expected={exp:<14.6g} rel_err={err:.2e}  ({info})")
        else:
            print(f"  [{status}] {label:35s} expected={exp:<14.6g}  ({info})")

    if unexpected_nans:
        print("\n  [WARN] Unexpected NaN/Inf cells:")
        for r in unexpected_nans[:15]:
            print(f"    {r['test_id']} / {r['section']} / {r['row_label']}.{r['col_label']} = {r['actual']}")

    if records:
        write_records(records, rows, res, full_precision)

    tot_pass = len(direct_pass) + len(adv_pass) + n_p
    tot_fail = len(direct_fail) + len(adv_fail) + n_f + n_a + len(run_errors) + len(unexpected_nans)
    print("\n==========================================================")
    print(f"OVERALL SUMMARY: {tot_pass} PASS | {tot_fail} FAIL/ERROR | {n_m} MISSING | {len(status_ok)} ANALYSES EXECUTED")
    print("==========================================================")


if __name__ == "__main__":
    main()
