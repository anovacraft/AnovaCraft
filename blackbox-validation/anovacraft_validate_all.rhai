// ============================================================================
// AnovaCraft Complete Black-Box Statistical Validation Suite (Suites 1–27)
// ============================================================================
// Unified, self-contained validation suite covering 100% of AnovaCraft.app:
//   - All 130 unique documented analyses (Phases 1 + 2 + 3)
//   - All 41 direct statistical & signal-processing functions
//   - DOE design generators (DSD, screening, split-plot)
//   - Adversarial numerical & edge-case tests (NIST StRD, collinearity,
//     complete separation, 1e+-100 extreme scales, zero variance, censoring)
//
// Strictly black-box & macOS App Sandbox compatible (all datasets inline).
//
// How to run:
//   1. Open AnovaCraft.app -> Scripts > Open script... -> this file
//   2. Click Run (Cmd+Enter)
//   3. Select the "AnovaCraft_Full_Validation" tab and choose
//      File > Save As... -> blackbox-validation/AnovaCraft_Full_Validation.csv
//   4. Audit with:
//      python3 blackbox-validation/audit_all.py blackbox-validation/AnovaCraft_Full_Validation.csv
// ============================================================================

fn rec(suite, test_id, section, row_idx, row_label, col_label, actual, expected, status) {
    #{
        suite: `${suite}`,
        test_id: `${test_id}`,
        section: `${section}`,
        row_idx: `${row_idx}`,
        row_label: `${row_label}`,
        col_label: `${col_label}`,
        actual: `${actual}`,
        expected: `${expected}`,
        status: `${status}`,
    }
}

fn check_num(suite, test_id, metric, actual, expected, tol) {
    let status = "FAIL";
    try {
        let a = actual.to_float();
        let e = expected.to_float();
        // Relative error; the tolerance is absolute only for a reference of
        // exactly 0 (an absolute tolerance below 1 would let a computed 0
        // pass for a small reference such as a far-tail probability).
        // A NaN result fails, since every comparison with NaN is false.
        let err = if e == 0.0 { abs(a - e) } else { abs(a - e) / abs(e) };
        if err <= tol { status = "PASS"; }
    } catch (err) {
        status = `ERROR: ${err}`;
    }
    rec(suite, test_id, "DIRECT", 0, metric, "value", actual, expected, status)
}

fn pick_row_label(row, idx) {
    let preferred = [
        "Term", "Statistic", "Parameter", "Source", "Test", "Method",
        "Group", "Factor", "Effect", "Comparison", "Measure", "Metric",
        "Component", "Variable", "Model", "Category", "Level", "Quantile",
        "Percentile", "Row", "Predictor", "Item", "Chart", "Index", "Name",
        "Lag", "Period", "Step", "Quantity", "Random effect", "Distribution",
        "Cause", "Mode", "Profile", "Subject", "Stratum", "Class", "Cluster",
        "Topic", "Plan", "Property", "Setting", "Response", "Dimension"
    ];
    for k in preferred {
        if k in row && row[k] != () { return `${row[k]}`; }
    }
    for k in row.keys() {
        if type_of(row[k]) == "string" { return `${row[k]}`; }
    }
    `row_${idx}`
}

fn capture_report(suite, test_id, report) {
    let out = [];
    let secs = report.sections();
    let captured_any = false;
    for sec in secs {
        try {
            let data = report.section(sec);
            let t = type_of(data);
            if t == "array" {
                let n = data.len();
                let idx = 0;
                for row in data {
                    if idx < 40 || idx == n - 1 {
                        if type_of(row) == "map" {
                            let rlabel = pick_row_label(row, idx);
                            for k in row.keys() {
                                let val = row[k];
                                let vstr = if val == () { "" } else { `${val}` };
                                out.push(rec(suite, test_id, sec, idx, rlabel, k, vstr, "", "CAPTURED"));
                                captured_any = true;
                            }
                        }
                    }
                    idx += 1;
                }
            } else if t == "map" {
                if "kind" in data && data.kind == "heat-map" && "rows" in data && "columns" in data && "values" in data {
                    let r_names = data.rows;
                    let c_names = data.columns;
                    let vals = data.values;
                    for i in 0..r_names.len() {
                        for j in 0..c_names.len() {
                            out.push(rec(suite, test_id, sec, i, r_names[i], c_names[j], vals[i][j], "", "CAPTURED"));
                            captured_any = true;
                        }
                    }
                } else if "limits" in data && type_of(data.limits) == "array" {
                    let idx = 0;
                    for lim in data.limits {
                        if type_of(lim) == "map" {
                            for k in lim.keys() {
                                out.push(rec(suite, test_id, sec, idx, `limit_${idx}`, k, lim[k], "", "CAPTURED"));
                                captured_any = true;
                            }
                        }
                        idx += 1;
                    }
                } else if "kind" in data {
                    out.push(rec(suite, test_id, sec, 0, "visual", "kind", data.kind, "", "CAPTURED"));
                    captured_any = true;
                }
            } else if t == "string" && data.len() > 0 && data.len() <= 260 {
                out.push(rec(suite, test_id, sec, 0, "note", "text", data, "", "CAPTURED"));
                captured_any = true;
            }
        } catch (e) {
            out.push(rec(suite, test_id, sec, 0, "section_error", "error", `${e}`, "", "ERROR"));
        }
    }
    if !captured_any {
        out.push(rec(suite, test_id, "SUMMARY", 0, "sections", "count", secs.len(), "", "CAPTURED"));
    }
    out
}

// Runs the first of the candidate requests that the analysis accepts. The
// STATUS row records which one ran ("OK: request 2 of 3"), so a fallback to
// a different request is visible in the results.
fn run_report_try(suite, test_id, tbl, kind, candidate_specs) {
    let last_err = "";
    let n = candidate_specs.len();
    let i = 0;
    for spec in candidate_specs {
        i += 1;
        try {
            let r = tbl.analyze(kind, spec);
            let rows = capture_report(suite, test_id, r);
            let ran = if n == 1 { "OK" } else { `OK: request ${i} of ${n}` };
            rows.push(rec(suite, test_id, "STATUS", 0, kind, "executed", ran, "OK", "PASS"));
            return rows;
        } catch (e) {
            last_err = `${e}`;
        }
    }
    [rec(suite, test_id, kind, 0, "analyze_error", "error", last_err, "", "ERROR")]
}

// True when a captured cell holds a raw NaN or infinity (plot limits and
// heat-map values carry raw numbers). Report tables show NaN as "—" and
// infinities as "∞", which are also used for "not applicable" and for
// unbounded confidence limits, so those are not counted here.
fn not_finite(cell) {
    let v = cell.actual.to_lower();
    v == "nan" || v == "inf" || v == "-inf" || v == "infinity" || v == "-infinity"
}

// An edge case passes when the analysis either refuses it with an error
// message or produces a report without NaN or infinite numbers in it.
fn run_adversarial(suite, test_id, tbl, kind, spec) {
    try {
        let r = tbl.analyze(kind, spec);
        let rows = capture_report(suite, test_id, r);
        let bad = rows.filter(|c| not_finite(c)).len();
        if bad == 0 {
            rows.push(rec(suite, test_id, "ADVERSARIAL", 0, "outcome", "status", "REPORT_OK", "NO_CRASH", "PASS"));
        } else {
            rows.push(rec(suite, test_id, "ADVERSARIAL", 0, "outcome", "status", `${bad} NaN or infinite cells`, "NO_CRASH", "FAIL"));
        }
        return rows;
    } catch (e) {
        return [rec(suite, test_id, "ADVERSARIAL", 0, "outcome", "graceful_error", `${e}`, "NO_CRASH", "PASS")];
    }
}

// ----------------------------------------------------------------------------
// SUITE 1: Probability Distributions (exact & extreme tails — FIXED 60-digit q)
// ----------------------------------------------------------------------------
fn suite_distributions() {
    let out = [];
    let s = "01_distributions";
    let tests = [
        ["normal_0_1_pdf_0",     "pdf", "normal", [0.0, 1.0], 0.0, 0.3989422804014327, 1e-12],
        ["normal_0_1_pdf_1.96",  "pdf", "normal", [0.0, 1.0], 1.96, 0.058440944333451476, 1e-12],
        ["normal_0_1_cdf_1.96",  "cdf", "normal", [0.0, 1.0], 1.96, 0.9750021048517795, 1e-12],
        ["normal_0_1_cdf_-6",    "cdf", "normal", [0.0, 1.0], -6.0, 9.86587645037698e-10, 1e-8],
        ["normal_0_1_q_0.975",   "q",   "normal", [0.0, 1.0], 0.975, 1.959963984540054, 1e-10],
        // Fixed to 60-digit exact value (-7.034483825301132, 0 ULP)
        ["normal_0_1_q_1e-12",   "q",   "normal", [0.0, 1.0], 1e-12, -7.034483825301132, 1e-12],
        ["normal_100_15_cdf_130","cdf", "normal", [100.0, 15.0], 130.0, 0.9772498680518208, 1e-12],
        ["normal_100_15_q_0.975","q",   "normal", [100.0, 15.0], 0.975, 129.39945976810083, 1e-10],
        ["t_1_pdf_2",            "pdf", "t", [1.0], 2.0, 0.06366197723675814, 1e-12],
        ["t_1_cdf_1",            "cdf", "t", [1.0], 1.0, 0.75, 1e-12],
        ["t_1_q_1e-12",          "q",   "t", [1.0], 1e-12, -318309886183.7907, 1e-7],
        ["t_2_cdf_2",            "cdf", "t", [2.0], 2.0, 0.9082482904638631, 1e-12],
        ["t_2_q_0.975",          "q",   "t", [2.0], 0.975, 4.302652729749464, 1e-10],
        ["t_10_pdf_1.5",         "pdf", "t", [10.0], 1.5, 0.1274447942870918, 1e-12],
        ["t_10_cdf_2.228",       "cdf", "t", [10.0], 2.228138851986274, 0.975, 1e-10],
        ["t_10_q_0.975",         "q",   "t", [10.0], 0.975, 2.228138851986274, 1e-10],
        ["chi2_1_q_0.95",        "q",   "chi-square", [1.0], 0.95, 3.8414588206941254, 1e-10],
        ["chi2_2_cdf_4",         "cdf", "chi-square", [2.0], 4.0, 0.8646647167633873, 1e-12],
        ["chi2_2_q_0.95",        "q",   "chi-square", [2.0], 0.95, 5.991464547107982, 1e-10],
        ["chi2_10_q_0.95",       "q",   "chi-square", [10.0], 0.95, 18.307038053275143, 1e-10],
        ["f_2_2_cdf_3",          "cdf", "f", [2.0, 2.0], 3.0, 0.75, 1e-12],
        ["f_2_2_q_0.95",         "q",   "f", [2.0, 2.0], 0.95, 19.0, 1e-10],
        ["f_4_12_cdf_3.259",     "cdf", "f", [4.0, 12.0], 3.2591667269012454, 0.95, 1e-10],
        ["f_4_12_q_0.95",        "q",   "f", [4.0, 12.0], 0.95, 3.2591667269012454, 1e-10],
        ["weibull_2_10_cdf_5",   "cdf", "weibull", [2.0, 10.0], 5.0, 0.22119921692859512, 1e-12],
        ["weibull_2_10_q_0.5",   "q",   "weibull", [2.0, 10.0], 0.5, 8.325546111576976, 1e-10],
        ["beta_2_3_pdf_0.4",     "pdf", "beta", [2.0, 3.0], 0.4, 1.728, 1e-12],
        ["beta_2_3_cdf_0.4",     "cdf", "beta", [2.0, 3.0], 0.4, 0.5248, 1e-12],
        ["lognormal_1_0.5_cdf_3","cdf", "lognormal", [1.0, 0.5], 3.0, 0.5781741008028732, 1e-10],
        ["lognormal_1_0.5_q_0.5","q",   "lognormal", [1.0, 0.5], 0.5, 2.718281828459045, 1e-12],
        ["logistic_2_3_cdf_5",   "cdf", "logistic", [2.0, 3.0], 5.0, 0.7310585786300049, 1e-12],
        ["binom_10_0.3_pmf_3",   "pdf", "binomial", [10.0, 0.3], 3.0, 0.266827932, 1e-12],
        ["binom_10_0.3_cdf_3",   "cdf", "binomial", [10.0, 0.3], 3.0, 0.6496107184, 1e-12],
        ["pois_4.5_pmf_4",       "pdf", "poisson", [4.5], 4.0, 0.18980762054012443, 1e-12],
        ["pois_4.5_cdf_4",       "cdf", "poisson", [4.5], 4.0, 0.5321035763747155, 1e-12],
        ["hyper_20_7_5_pmf_2",   "pdf", "hypergeometric", [20.0, 7.0, 5.0], 2.0, 0.38738390092879255, 1e-12],
        ["hyper_20_7_5_cdf_2",   "cdf", "hypergeometric", [20.0, 7.0, 5.0], 2.0, 0.7932146542827657, 1e-12],
    ];
    for tc in tests {
        try {
            let val = if tc[1] == "pdf" { dist_density(tc[2], tc[3], tc[4]) }
                      else if tc[1] == "cdf" { dist_cdf(tc[2], tc[3], tc[4]) }
                      else { dist_quantile(tc[2], tc[3], tc[4]) };
            out.push(check_num(s, tc[0], tc[1], val, tc[5], tc[6]));
        } catch (e) {
            out.push(rec(s, tc[0], "DIRECT", 0, tc[1], "error", `${e}`, `${tc[5]}`, "ERROR"));
        }
    }
    try {
        out.push(check_num(s, "normal_extreme_pos", "cdf", dist_cdf("normal", [0.0, 1.0], 1e200), 1.0, 1e-15));
        out.push(check_num(s, "normal_extreme_neg", "cdf", dist_cdf("normal", [0.0, 1.0], -1e200), 0.0, 1e-15));
    } catch (e) {
        out.push(rec(s, "normal_extreme", "DIRECT", 0, "cdf", "error", `${e}`, "1.0/0.0", "ERROR"));
    }
    out
}

// ----------------------------------------------------------------------------
// SUITE 2: Descriptive Stats, NIST NumAcc, Quantiles 1..9, Edge Cases
// ----------------------------------------------------------------------------
fn suite_descriptive() {
    let out = [];
    let s = "02_descriptive";
    let vals = [10000000.2];
    for i in 0..50 { vals.push(10000000.1); vals.push(10000000.3); }
    let t_numacc = new_table("NIST_NumAcc");
    t_numacc.add_column("x", vals);
    out += run_report_try(s, "nist_numacc_dist", t_numacc, "distribution", [#{ column: "x", quantile_type: 7 }]);

    let t_q = new_table("HF_Quantiles");
    t_q.add_column("x", [1.0, 2.0, 4.0, 7.0, 11.0, 16.0, 22.0, 29.0]);
    for qt in 1..10 {
        out += run_report_try(s, `hf_quantile_type_${qt}`, t_q, "distribution", [#{ column: "x", quantile_type: qt }]);
    }

    let t_edge = new_table("Edge_Cases");
    t_edge.add_column("const", [5.0, 5.0, 5.0, 5.0, 5.0, 5.0]);
    t_edge.add_column("with_na", [10.0, (), 20.0, 30.0, (), 40.0]);
    out += run_report_try(s, "edge_constant", t_edge, "distribution", [#{ column: "const" }]);
    out += run_report_try(s, "edge_missing", t_edge, "distribution", [#{ column: "with_na" }]);
    out
}

// ----------------------------------------------------------------------------
// SUITE 3: Hypothesis Tests — WITH FIXED `layout` SETTINGS FOR compare-groups & paired
// ----------------------------------------------------------------------------
fn suite_hypothesis_tests() {
    let out = [];
    let s = "03_hypothesis_tests";

    // Inspect exact layout schema from built-in samples (black-box r.request() introspection)
    let cmp_layout_hint = ();
    let pair_layout_hint = ();
    try {
        for rep in open_sample("Silicon").reports() {
            let rq = rep.request();
            if "analysis" in rq && rq.analysis == "compare-groups" && "layout" in rq {
                cmp_layout_hint = rq.layout;
            }
        }
    } catch (e) {}
    try {
        for rep in open_sample("Sleep").reports() {
            let rq = rep.request();
            if "analysis" in rq && rq.analysis == "paired" && "layout" in rq {
                pair_layout_hint = rq.layout;
            }
        }
    } catch (e) {}

    // 3a. One-sample t-test
    let t1 = new_table("OneSample");
    t1.add_column("x", [10.2, 9.8, 10.5, 11.1, 9.9, 10.7, 10.3, 10.0, 10.8, 10.7]);
    out += run_report_try(s, "one_sample_t", t1, "one-sample", [
        #{ column: "x", null_mean: 10.0, alternative: "two-sided", level: 0.95 },
    ]);

    // 3b. Two-sample compare-groups (with layout!) + bivariate
    let t2 = new_table("TwoSample");
    t2.add_column("group", ["A","A","A","A","A","A","A","A", "B","B","B","B","B","B","B","B","B","B","B","B"]);
    t2.add_column("y", [10.0, 10.5, 10.5, 11.0, 11.2, 10.8, 10.4, 10.6,
                        12.0, 15.5, 11.0, 18.0, 14.0, 16.5, 10.5, 19.0, 13.5, 17.0, 12.5, 14.5]);
    let cmp_cands_2 = [
        #{ layout: "stacked", response: "y", group: "group", level: 0.95 },
        #{ layout: #{ stacked: #{ response: "y", group: "group" } }, level: 0.95 },
        #{ layout: #{ kind: "stacked", response: "y", group: "group" }, level: 0.95 },
        #{ layout: "long", response: "y", group: "group", level: 0.95 },
        #{ layout: "grouped", response: "y", group: "group", level: 0.95 },
    ];
    if type_of(cmp_layout_hint) == "string" {
        cmp_cands_2.insert(0, #{ layout: cmp_layout_hint, response: "y", group: "group", level: 0.95 });
    } else if type_of(cmp_layout_hint) == "map" {
        let m = #{};
        for k in cmp_layout_hint.keys() { m[k] = cmp_layout_hint[k]; }
        if "response" in m { m.response = "y"; }
        if "group" in m { m.group = "group"; }
        cmp_cands_2.insert(0, #{ layout: m, level: 0.95 });
    }
    out += run_report_try(s, "two_sample_compare", t2, "compare-groups", cmp_cands_2);
    out += run_report_try(s, "two_sample_bivariate", t2, "bivariate", [#{ x: "group", y: "y" }]);

    // 3c. Paired t-test (wide & stacked layouts!)
    let tp = new_table("PairedSleep");
    tp.add_column("Drug1", [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0]);
    tp.add_column("Drug2", [1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4]);
    out += run_report_try(s, "paired_sleep", tp, "paired", [
        #{ layout: "columns", columns: ["Drug2", "Drug1"], level: 0.95 },
        #{ layout: "wide", columns: ["Drug2", "Drug1"], level: 0.95 },
        #{ layout: "two-columns", first: "Drug2", second: "Drug1", level: 0.95 },
        #{ layout: "two-columns", columns: ["Drug2", "Drug1"], level: 0.95 },
        #{ layout: "separate", columns: ["Drug2", "Drug1"], level: 0.95 },
        #{ layout: "unstacked", columns: ["Drug2", "Drug1"], level: 0.95 },
        #{ layout: #{ columns: ["Drug2", "Drug1"] }, level: 0.95 },
        #{ layout: #{ kind: "columns", columns: ["Drug2", "Drug1"] }, level: 0.95 },
        #{ layout: #{ wide: #{ columns: ["Drug2", "Drug1"] } }, level: 0.95 },
        #{ layout: "columns", first: "Drug2", second: "Drug1", level: 0.95 },
        #{ layout: "wide", first: "Drug2", second: "Drug1", level: 0.95 },
    ]);

    let tps = new_table("PairedSleepStacked");
    tps.add_column("Subject", [1,2,3,4,5,6,7,8,9,10, 1,2,3,4,5,6,7,8,9,10], "nominal");
    tps.add_column("Drug", ["D1","D1","D1","D1","D1","D1","D1","D1","D1","D1",
                            "D2","D2","D2","D2","D2","D2","D2","D2","D2","D2"]);
    tps.add_column("Extra", [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0,
                             1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4]);
    let pair_stacked_cands = [
        #{ layout: "stacked", response: "Extra", condition: "Drug", subject: "Subject", level: 0.95 },
        #{ layout: #{ stacked: #{ response: "Extra", condition: "Drug", subject: "Subject" } }, level: 0.95 },
        #{ layout: #{ kind: "stacked", response: "Extra", condition: "Drug", subject: "Subject" }, level: 0.95 },
        #{ layout: "long", response: "Extra", condition: "Drug", subject: "Subject", level: 0.95 },
    ];
    if type_of(pair_layout_hint) == "string" {
        pair_stacked_cands.insert(0, #{ layout: pair_layout_hint, response: "Extra", condition: "Drug", subject: "Subject", level: 0.95 });
    } else if type_of(pair_layout_hint) == "map" {
        let m = #{};
        for k in pair_layout_hint.keys() { m[k] = pair_layout_hint[k]; }
        if "response" in m { m.response = "Extra"; }
        if "condition" in m { m.condition = "Drug"; }
        if "subject" in m { m.subject = "Subject"; }
        pair_stacked_cands.insert(0, #{ layout: m, level: 0.95 });
    }
    out += run_report_try(s, "paired_sleep_stacked", tps, "paired", pair_stacked_cands);

    // 3d. Unbalanced One-Way ANOVA + Shifted +1e8 ANOVA
    let ta = new_table("OneWayANOVA");
    let grp = ["A","A","A","A", "B","B","B","B","B", "C","C","C","C","C","C"];
    let yv  = [12.0,14.0,13.0,15.0, 18.0,20.0,19.0,21.0,17.0, 14.0,16.0,15.0,17.0,15.0,13.0];
    ta.add_column("Group", grp);
    ta.add_column("Y", yv);
    ta.add_column("Y_shifted", yv.map(|v| v + 100000000.0));
    out += run_report_try(s, "anova_unbalanced_biv", ta, "bivariate", [#{ x: "Group", y: "Y", pairwise: "tukey-kramer" }]);
    let cmp_cands_a = [
        #{ layout: "stacked", response: "Y", group: "Group", method: "tukey-kramer" },
        #{ layout: #{ stacked: #{ response: "Y", group: "Group" } }, method: "tukey-kramer" },
        #{ layout: #{ kind: "stacked", response: "Y", group: "Group" }, method: "tukey-kramer" },
    ];
    if type_of(cmp_layout_hint) == "string" {
        cmp_cands_a.insert(0, #{ layout: cmp_layout_hint, response: "Y", group: "Group", method: "tukey-kramer" });
    } else if type_of(cmp_layout_hint) == "map" {
        let m = #{};
        for k in cmp_layout_hint.keys() { m[k] = cmp_layout_hint[k]; }
        if "response" in m { m.response = "Y"; }
        if "group" in m { m.group = "Group"; }
        cmp_cands_a.insert(0, #{ layout: m, method: "tukey-kramer" });
    }
    out += run_report_try(s, "anova_unbalanced_cmp", ta, "compare-groups", cmp_cands_a);
    out += run_report_try(s, "anova_shifted_1e8", ta, "bivariate", [#{ x: "Group", y: "Y_shifted" }]);
    out += run_report_try(s, "anova_unbalanced_lm", ta, "linear-model", [
        #{ response: "Y", predictors: ["Group"], options: #{ show_anova: true, show_effect_sizes: true } }
    ]);

    out
}

// ----------------------------------------------------------------------------
// SUITE 4: Linear Models — NIST Norris, Longley, Wampler1, Hald Subsets
// ----------------------------------------------------------------------------
fn suite_linear_models() {
    let out = [];
    let s = "04_linear_models";

    let tn = new_table("NIST_Norris");
    tn.add_column("x", [0.2,337.4,118.2,884.6,10.1,226.5,666.3,996.3,448.6,777.0,558.2,0.4,0.6,775.5,666.9,338.0,447.5,11.6,556.0,228.1,995.8,887.6,120.2,0.3,0.3,556.8,339.1,887.2,999.0,779.0,11.1,118.3,229.2,669.1,448.9,0.5]);
    tn.add_column("y", [0.1,338.8,118.1,888.0,9.2,228.1,668.5,998.5,449.1,778.9,559.2,0.3,0.1,778.1,668.8,339.3,448.9,10.8,557.7,228.3,998.0,888.8,119.6,0.3,0.6,557.6,339.3,888.0,998.5,778.9,10.2,117.6,228.9,668.4,449.2,0.2]);
    out += run_report_try(s, "nist_norris", tn, "linear-model", [#{ response: "y", predictors: ["x"], options: #{ show_anova: true } }]);

    let tl = new_table("NIST_Longley");
    tl.add_column("y",  [60323.0,61122.0,60171.0,61187.0,63221.0,63639.0,64989.0,63761.0,66019.0,67857.0,68169.0,66513.0,68655.0,69564.0,69331.0,70551.0]);
    tl.add_column("x1", [83.0,88.5,88.2,89.5,96.2,98.1,99.0,100.0,101.2,104.6,108.4,110.8,112.6,114.2,115.7,116.9]);
    tl.add_column("x2", [234289.0,259426.0,258054.0,284599.0,328975.0,346999.0,365385.0,363112.0,397469.0,419180.0,442769.0,444546.0,482704.0,502601.0,518173.0,554894.0]);
    tl.add_column("x3", [2356.0,2325.0,3682.0,3351.0,2099.0,1932.0,1870.0,3578.0,2904.0,2822.0,2936.0,4681.0,3813.0,3931.0,4806.0,4007.0]);
    tl.add_column("x4", [1590.0,1456.0,1616.0,1650.0,3099.0,3594.0,3547.0,3350.0,3048.0,2857.0,2798.0,2637.0,2552.0,2514.0,2572.0,2827.0]);
    tl.add_column("x5", [107608.0,108632.0,109773.0,110929.0,112075.0,113270.0,115094.0,116219.0,117388.0,118734.0,120445.0,121950.0,123366.0,125368.0,127852.0,130081.0]);
    tl.add_column("x6", [1947.0,1948.0,1949.0,1950.0,1951.0,1952.0,1953.0,1954.0,1955.0,1956.0,1957.0,1958.0,1959.0,1960.0,1961.0,1962.0]);
    out += run_report_try(s, "nist_longley", tl, "linear-model", [#{ response: "y", predictors: ["x1","x2","x3","x4","x5","x6"], options: #{ show_anova: true } }]);

    let tw = new_table("NIST_Wampler1");
    let wx = []; let wx2 = []; let wx3 = []; let wx4 = []; let wx5 = []; let wy = [];
    for i in 0..21 {
        let x = i.to_float();
        wx.push(x); wx2.push(x*x); wx3.push(x*x*x); wx4.push(x*x*x*x); wx5.push(x*x*x*x*x);
        wy.push(1.0 + x + x*x + x*x*x + x*x*x*x + x*x*x*x*x);
    }
    tw.add_column("y", wy); tw.add_column("x1", wx); tw.add_column("x2", wx2);
    tw.add_column("x3", wx3); tw.add_column("x4", wx4); tw.add_column("x5", wx5);
    out += run_report_try(s, "nist_wampler1", tw, "linear-model", [#{ response: "y", predictors: ["x1","x2","x3","x4","x5"] }]);

    let hy = [78.5, 74.3, 104.3, 87.6, 95.9, 109.2, 102.7, 72.5, 93.1, 115.9, 83.8, 113.3, 109.4];
    let hx = #{
        x1: [7.0,1.0,11.0,11.0,7.0,11.0,3.0,1.0,2.0,21.0,1.0,11.0,10.0],
        x2: [26.0,29.0,56.0,31.0,52.0,55.0,71.0,31.0,54.0,47.0,40.0,66.0,68.0],
        x3: [6.0,15.0,8.0,8.0,6.0,9.0,17.0,22.0,18.0,4.0,23.0,9.0,8.0],
        x4: [60.0,52.0,20.0,47.0,33.0,22.0,6.0,44.0,22.0,26.0,34.0,12.0,12.0],
    };
    try {
        for m in best_subsets(hy, hx, #{ models_per_size: 1 }) {
            let key = `${m.predictors}`;
            out.push(rec(s, "hald_best_subsets", "DIRECT", m.size, key, "rss", m.rss, "", "CAPTURED"));
            out.push(rec(s, "hald_best_subsets", "DIRECT", m.size, key, "cp", m.cp, "", "CAPTURED"));
        }
    } catch (e) { out.push(rec(s, "hald_best_subsets", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }
    out
}

// ----------------------------------------------------------------------------
// SUITE 5: GLMs (Logistic & Poisson)
// ----------------------------------------------------------------------------
fn suite_glms() {
    let out = [];
    let s = "05_glms";
    let tlog = new_table("GLM_Logistic");
    tlog.add_column("x", [-2.5,-2.1,-1.8,-1.5,-1.2,-0.9,-0.6,-0.3,-0.1,0.1,0.3,0.6,0.9,1.2,1.5,1.8,2.1,2.5,0.0,0.5]);
    tlog.add_column("y", [0,0,0,0,0,1,0,0,1,0,1,1,0,1,1,1,1,1,1,1], "nominal");
    out += run_report_try(s, "glm_logistic", tlog, "generalized-linear-model", [#{ response: "y", predictors: ["x"], family: "binomial", link: "logit" }]);

    let tpois = new_table("GLM_Poisson");
    tpois.add_column("x", [0.0,0.5,1.0,1.5,2.0,2.5,3.0,3.5,4.0,4.5,5.0,5.5,6.0,6.5,7.0]);
    tpois.add_column("y", [1.0,2.0,1.0,3.0,4.0,3.0,6.0,8.0,7.0,11.0,13.0,18.0,22.0,27.0,35.0]);
    out += run_report_try(s, "glm_poisson", tpois, "generalized-linear-model", [#{ response: "y", predictors: ["x"], family: "poisson", link: "log" }]);
    out
}

// ----------------------------------------------------------------------------
// SUITE 6: Categorical, Contingency 2x2, GOF, Stratified CMH
// ----------------------------------------------------------------------------
fn suite_categorical() {
    let out = [];
    let s = "06_categorical";
    let tc = new_table("Contingency_2x2");
    let rcol = []; let ccol = [];
    for i in 0..12 { rcol.push("R1"); ccol.push("C1"); }
    for i in 0..5  { rcol.push("R1"); ccol.push("C2"); }
    for i in 0..4  { rcol.push("R2"); ccol.push("C1"); }
    for i in 0..14 { rcol.push("R2"); ccol.push("C2"); }
    tc.add_column("RowVar", rcol); tc.add_column("ColVar", ccol);
    out += run_report_try(s, "contingency_2x2_biv", tc, "bivariate", [#{ x: "RowVar", y: "ColVar" }]);
    out += run_report_try(s, "contingency_2x2_exact", tc, "stratified-tables", [#{ row: "RowVar", column: "ColVar", strata: [], exact: true }]);

    let tg = new_table("Mendel_GOF");
    tg.add_column("Type", ["RY", "RG", "WY", "WG"]);
    tg.add_column("Count", [315.0, 108.0, 101.0, 32.0]);
    out += run_report_try(s, "goodness_of_fit_mendel", tg, "goodness-of-fit", [#{
        column: "Type", frequency: "Count", model: "proportions",
        proportions: [#{ level: "RY", proportion: 9.0/16.0 }, #{ level: "RG", proportion: 3.0/16.0 }, #{ level: "WY", proportion: 3.0/16.0 }, #{ level: "WG", proportion: 1.0/16.0 }]
    }]);

    let ts = new_table("Stratified_CMH");
    ts.add_column("Stratum", ["S1","S1","S1","S1", "S2","S2","S2","S2"]);
    ts.add_column("Treat",   ["T","T","C","C", "T","T","C","C"]);
    ts.add_column("Outcome", ["Yes","No","Yes","No", "Yes","No","Yes","No"]);
    ts.add_column("Freq",    [10.0, 5.0, 4.0, 11.0, 14.0, 6.0, 7.0, 13.0]);
    out += run_report_try(s, "stratified_cmh", ts, "stratified-tables", [#{ row: "Treat", column: "Outcome", strata: ["Stratum"], frequency: "Freq", exact: true }]);
    out
}

// ----------------------------------------------------------------------------
// SUITE 7: Direct Nonparametric, Outlier, Multiple Testing, Tolerance (FIXED runs p)
// ----------------------------------------------------------------------------
fn suite_direct_functions() {
    let out = [];
    let s = "07_direct_functions";

    let rdata = [30.0, 10.0, 20.0, 20.0, (), 40.0, 20.0];
    try {
        let r_avg = ranks(rdata, "average"); let r_min = ranks(rdata, "min");
        let r_max = ranks(rdata, "max"); let r_dense = ranks(rdata, "dense"); let r_first = ranks(rdata, "first");
        out.push(check_num(s, "ranks_avg_tie",   "idx2", r_avg[2],   3.0, 1e-12));
        out.push(check_num(s, "ranks_avg_40",    "idx5", r_avg[5],   6.0, 1e-12));
        out.push(check_num(s, "ranks_min_tie",   "idx2", r_min[2],   2.0, 1e-12));
        out.push(check_num(s, "ranks_max_tie",   "idx2", r_max[2],   4.0, 1e-12));
        out.push(check_num(s, "ranks_dense_40",  "idx5", r_dense[5], 4.0, 1e-12));
        out.push(check_num(s, "ranks_first_tie", "idx6", r_first[6], 4.0, 1e-12));
        out.push(rec(s, "ranks_missing_kept", "DIRECT", 0, "idx4", "value", `${r_avg[4]}`, "()", if r_avg[4] == () { "PASS" } else { "FAIL" }));
    } catch (e) { out.push(rec(s, "ranks", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }

    let pv = [0.001, 0.01, 0.04, 0.05, 0.20, 0.80];
    try {
        out.push(check_num(s, "padj_bonf_0", "p0", p_adjust(pv, "bonferroni")[0], 0.006, 1e-12));
        out.push(check_num(s, "padj_bonf_4", "p4", p_adjust(pv, "bonferroni")[4], 1.0, 1e-12));
        out.push(check_num(s, "padj_sidak_0","p0", p_adjust(pv, "sidak")[0],      0.005985019985006, 1e-12));
        out.push(check_num(s, "padj_holm_1", "p1", p_adjust(pv, "holm")[1],       0.05, 1e-12));
        out.push(check_num(s, "padj_hoch_2", "p2", p_adjust(pv, "hochberg")[2],   0.15, 1e-12));
        out.push(check_num(s, "padj_bh_2",   "p2", p_adjust(pv, "bh")[2],         0.075, 1e-12));
        out.push(check_num(s, "padj_by_0",   "p0", p_adjust(pv, "by")[0],         0.0147, 1e-12));
        let comb = combine_p_values(pv, #{ weights: [1.0, 2.0, 1.0, 1.0, 2.0, 1.0] });
        out.push(check_num(s, "combine_fisher_stat", "stat", comb.fisher.statistic, 39.12023005428146, 1e-10));
        out.push(check_num(s, "combine_fisher_p",    "p",    comb.fisher.p_value,   0.0001005396818805071, 1e-8));
        out.push(check_num(s, "combine_stouffer_z",  "z",    comb.stouffer.statistic, 3.4583538004989056, 1e-9));
        out.push(check_num(s, "combine_stouffer_p",  "p",    comb.stouffer.p_value,   0.0002717435777377434, 1e-8));
    } catch (e) { out.push(rec(s, "p_adjust_combine", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }

    let x_out = [10.1, 10.3, 10.2, 10.4, 10.0, 10.2, 10.3, 10.1, 10.2, 14.5];
    try {
        let g = grubbs_test(x_out, #{ side: "two-sided", alpha: 0.05 });
        out.push(check_num(s, "grubbs_G", "statistic", g.statistic, 2.835843478296883, 1e-10));
        out.push(check_num(s, "grubbs_p", "p_value",   g.p_value,   7.204948544541446e-09, 1e-10));
        out.push(check_num(s, "grubbs_idx", "index",   g.index,     9.0, 1e-12));
        let d10 = dixon_test(x_out, #{ ratio: "r10", side: "two-sided", alpha: 0.05 });
        out.push(check_num(s, "dixon_r10", "statistic", d10.statistic, 4.1 / 4.5, 1e-10));
        let esd = esd_test(x_out, #{ max_outliers: 2, alpha: 0.05 });
        out.push(check_num(s, "esd_count", "outliers", esd.outliers, 1.0, 1e-12));
    } catch (e) { out.push(rec(s, "outliers", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }

    // Fixed two-sided exact runs p-value: 4 / 252 = 2 / 126
    try {
        let rt = runs_test([1.0,1.0,1.0,1.0,1.0,10.0,10.0,10.0,10.0,10.0], #{ reference: 5.0, alternative: "two-sided" });
        out.push(check_num(s, "runs_count",    "runs",     rt.runs,     2.0, 1e-12));
        out.push(check_num(s, "runs_expected", "expected", rt.expected, 6.0, 1e-12));
        out.push(check_num(s, "runs_p_fewer",  "p_fewer",  rt.p_fewer,  2.0 / 252.0, 1e-10));
        out.push(check_num(s, "runs_p_exact",  "p_value",  rt.p_value,  4.0 / 252.0, 1e-10));
    } catch (e) { out.push(rec(s, "runs_test", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }

    try {
        let x30 = []; for i in 1..31 { x30.push(i.to_float()); }
        let ti_df = tolerance_interval(x30, #{ proportion: 0.90, confidence: 0.80, sides: "two-sided", method: "distribution-free" });
        let ti_norm = tolerance_interval(x30, #{ proportion: 0.90, confidence: 0.95, sides: "two-sided", method: "normal" });
        out.push(check_num(s, "tol_df_conf", "achieved_confidence", ti_df.achieved_confidence, 0.8163049808073963, 1e-12));
        out.push(check_num(s, "tol_norm_k",  "factor",              ti_norm.factor,            2.145111091945,     1e-10));
    } catch (e) { out.push(rec(s, "tolerance_interval", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }

    try {
        let ctrl = [12.0,14.0,13.0,15.0]; let g1 = [18.0,20.0,19.0,21.0,17.0]; let g2 = [14.0,16.0,15.0,17.0,15.0,13.0];
        let dun = dunnett_test(ctrl, [g1, g2], #{ level: 0.95, alternative: "two-sided" });
        out.push(check_num(s, "dunnett_df",  "df",  dun.df,  12.0, 1e-12));
        out.push(check_num(s, "dunnett_mse", "mse", dun.mse, 2.0833333333333335, 1e-10));
        out.push(check_num(s, "dunnett_t0",  "t0",  dun.comparisons[0].t, (19.0-13.5)/sqrt(2.0833333333333335*(0.25+0.2)), 1e-10));
        let med = median_test([ctrl, g1, g2], #{ ties: "below" });
        out.push(check_num(s, "median_test_med",  "median",     med.median,     15.0, 1e-12));
        out.push(check_num(s, "median_test_chi2", "chi_square", med.chi_square, 9.642857142857142, 1e-12));
        let bst = best_test([ctrl, g1, g2], #{ best: "largest", level: 0.95 });
        out.push(check_num(s, "best_test_df",  "df",  bst.df,  12.0, 1e-12));
        out.push(check_num(s, "best_test_mse", "mse", bst.mse, 2.0833333333333335, 1e-10));
    } catch (e) { out.push(rec(s, "dunnett_median_best", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }
    out
}

// ----------------------------------------------------------------------------
// SUITE 8: Multivariate (Correlations, PCA, Cronbach's Alpha, MANOVA)
// ----------------------------------------------------------------------------
fn suite_multivariate() {
    let out = [];
    let s = "08_multivariate";
    let tm = new_table("Multiv_3Var");
    tm.add_column("X", [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0,11.0,12.0]);
    tm.add_column("Y", [2.1,3.9,6.2,7.8,10.5,11.4,14.2,15.8,18.1,19.5,22.4,23.9]);
    tm.add_column("Z", [5.0,4.2,6.1,5.5,8.0,7.2,9.5,8.8,11.2,10.4,13.0,12.1]);
    out += run_report_try(s, "correlations_3var", tm, "correlations", [#{ columns: ["X","Y","Z"], missing: "listwise", level: 0.95, spearman: true, partial: true, covariance: true }]);
    out += run_report_try(s, "pca_cor_3var", tm, "principal-components", [#{ columns: ["X","Y","Z"], standardize: true }]);
    out += run_report_try(s, "pca_cov_3var", tm, "principal-components", [#{ columns: ["X","Y","Z"], standardize: false }]);

    let ti = new_table("ItemAnalysis");
    ti.add_column("I1", [4.0,5.0,3.0,2.0,5.0,4.0,3.0,1.0,5.0,4.0]);
    ti.add_column("I2", [4.0,5.0,4.0,2.0,4.0,4.0,3.0,2.0,5.0,3.0]);
    ti.add_column("I3", [3.0,4.0,3.0,1.0,5.0,3.0,2.0,1.0,4.0,4.0]);
    ti.add_column("I4", [5.0,5.0,3.0,2.0,5.0,4.0,4.0,2.0,5.0,4.0]);
    out += run_report_try(s, "item_analysis_alpha", ti, "item-analysis", [#{ items: ["I1","I2","I3","I4"], level: 0.95 }]);

    let tman = new_table("MANOVA_2x3");
    tman.add_column("Group", ["G1","G1","G1","G1","G1","G2","G2","G2","G2","G2","G3","G3","G3","G3","G3"]);
    tman.add_column("Y1", [10.0,11.0,9.0,10.5,9.5,15.0,16.0,14.0,15.5,14.5,12.0,13.0,11.0,12.5,11.5]);
    tman.add_column("Y2", [20.0,22.0,19.0,21.0,20.5,25.0,24.0,26.0,25.5,24.5,30.0,32.0,29.0,31.0,30.5]);
    out += run_report_try(s, "manova_oneway", tman, "manova", [#{ responses: ["Y1","Y2"], predictors: ["Group"] }]);
    out
}

// ----------------------------------------------------------------------------
// SUITE 9: Survival & Reliability
// ----------------------------------------------------------------------------
fn suite_survival() {
    let out = [];
    let s = "09_survival";
    let tsurv = new_table("Freireich_1963");
    let trt = []; let trt_num = [];
    for i in 0..21 { trt.push("6-MP"); trt_num.push(1.0); }
    for i in 0..21 { trt.push("Placebo"); trt_num.push(0.0); }
    tsurv.add_column("Treatment", trt); tsurv.add_column("TrtNum", trt_num);
    tsurv.add_column("Weeks", [6.0,6.0,6.0,6.0,7.0,9.0,10.0,10.0,11.0,13.0,16.0,17.0,19.0,20.0,22.0,23.0,25.0,32.0,32.0,34.0,35.0,1.0,1.0,2.0,2.0,3.0,4.0,4.0,5.0,5.0,8.0,8.0,8.0,8.0,11.0,11.0,12.0,12.0,15.0,17.0,22.0,23.0]);
    tsurv.add_column("Censored", [0.0,0.0,0.0,1.0,0.0,1.0,0.0,1.0,1.0,0.0,0.0,1.0,1.0,1.0,0.0,0.0,1.0,1.0,1.0,1.0,1.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0]);
    out += run_report_try(s, "survival_km_logrank", tsurv, "survival", [#{ time: "Weeks", status: "Censored", status_coding: "nonzero-censored", group: "Treatment", options: #{ show_table: true } }]);
    out += run_report_try(s, "cox_ph_efron", tsurv, "proportional-hazards", [#{ time: "Weeks", censor: "Censored", censor_coding: "nonzero-censored", predictors: ["TrtNum"], ties: "efron" }]);
    out += run_report_try(s, "cox_ph_breslow", tsurv, "proportional-hazards", [#{ time: "Weeks", censor: "Censored", censor_coding: "nonzero-censored", predictors: ["TrtNum"], ties: "breslow" }]);

    let tpl = new_table("Placebo_Weibull");
    tpl.add_column("Weeks", [1.0,1.0,2.0,2.0,3.0,4.0,4.0,5.0,5.0,8.0,8.0,8.0,8.0,11.0,11.0,12.0,12.0,15.0,17.0,22.0,23.0]);
    out += run_report_try(s, "weibull_mle_placebo", tpl, "life-distributions", [#{ layout: "times", time: "Weeks", families: ["weibull"], detail: "weibull" }]);
    out
}

// ----------------------------------------------------------------------------
// SUITE 10: Quality & Power
// ----------------------------------------------------------------------------
fn suite_quality_and_power() {
    let out = [];
    let s = "10_quality_power";
    let tspc = new_table("SPC_XbarR");
    tspc.add_column("Weight", [10.02,9.98,10.05,10.01,9.99,10.04,10.00,9.96,10.02,10.03,9.95,10.01,10.03,9.98,9.98,10.06,10.02,10.01,9.99,10.02,9.97,9.99,10.00,10.04,10.00,10.01,10.05,9.98,10.02,9.99,9.96,9.97,10.02,10.01,9.99,10.03,10.01,10.04,9.97,10.00,9.98,10.00,10.02,10.03,9.97,10.02,9.99,10.01,10.00,9.98]);
    out += run_report_try(s, "control_chart_xbar_r", tspc, "control-chart", [#{ column: "Weight", chart: "mean-range", subgroup_size: 5 }]);
    out += run_report_try(s, "process_capability", tspc, "process-capability", [#{ column: "Weight", lower: 9.90, upper: 10.10, target: 10.00, subgroup_size: 5, within: "average-range" }]);
    out += run_report_try(s, "power_one_sample_z", tspc, "power", [#{ design: "one-sample-z", solve: "power", n: 32, alpha: 0.05, parameters: #{ difference: 0.5, std_dev: 1.0 } }]);
    out += run_report_try(s, "power_one_sample_z_n", tspc, "power", [#{ design: "one-sample-z", solve: "sample-size", target: 0.80, alpha: 0.05, parameters: #{ difference: 0.5, std_dev: 1.0 } }]);
    out
}

// ----------------------------------------------------------------------------
// SUITE 11: Signal & Numerical Primitives
// ----------------------------------------------------------------------------
fn suite_signal_numerical() {
    let out = [];
    let s = "11_signal_numerical";
    try {
        let sig = [1.0,0.0,-1.0,0.0,1.0,0.0,-1.0,0.0];
        let f = fft(sig);
        out.push(check_num(s, "fft_cos_k2_re", "re[2]", f.re[2], 4.0, 1e-12));
        out.push(check_num(s, "fft_cos_k2_im", "im[2]", f.im[2], 0.0, 1e-12));
        let inv = ifft(f.re, f.im);
        let max_rt = 0.0;
        for i in 0..sig.len() { let d = abs(inv.re[i] - sig[i]); if d > max_rt { max_rt = d; } }
        out.push(check_num(s, "fft_ifft_roundtrip_n8", "max_err", max_rt, 0.0, 1e-12));
        let p7 = [1.5,-2.0,0.5,3.2,-1.1,0.8,2.4];
        let fp7 = fft(p7);
        let e_time = 0.0; let e_freq = 0.0;
        for i in 0..7 { e_time += p7[i]*p7[i]; e_freq += (fp7.re[i]*fp7.re[i] + fp7.im[i]*fp7.im[i])/7.0; }
        out.push(check_num(s, "fft_parseval_prime7", "energy", e_freq, e_time, 1e-11));
        let cv = convolve([1.0,2.0,3.0], [1.0,2.0,3.0], "full");
        out.push(check_num(s, "convolve_full_2", "cv[2]", cv[2], 10.0, 1e-12));
        out.push(check_num(s, "convolve_full_4", "cv[4]", cv[4], 9.0, 1e-12));
        let x5 = [0.0,1.0,2.0,3.0,4.0]; let y_sq = [0.0,1.0,4.0,9.0,16.0]; let y_cu = [0.0,1.0,8.0,27.0,64.0];
        out.push(check_num(s, "deriv_x2_at_2", "dy[2]", derivative(x5, y_sq)[2], 4.0, 1e-12));
        out.push(check_num(s, "integral_trap_x3", "trap[4]", cumulative_integral(x5, y_cu, #{ rule: "trapezoid" })[4], 68.0, 1e-12));
        out.push(check_num(s, "integral_simp_x3", "simp[4]", cumulative_integral(x5, y_cu, #{ rule: "simpson" })[4], 64.0, 1e-12));
        out.push(check_num(s, "interp_linear", "y(2.5)", interpolate(x5, y_sq, 2.5, #{ method: "linear" }), 6.5, 1e-12));
        out.push(check_num(s, "interp_spline", "y(2.5)", interpolate(x5, y_sq, 2.5, #{ method: "spline" }), 6.25, 1e-10));
    } catch (e) { out.push(rec(s, "signal_primitives", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR")); }
    out
}

// ============================================================================
// PHASE 2 SUITES (Suites 12 - 18)
// ============================================================================

// ----------------------------------------------------------------------------
// SUITE 12: Noncentral & Studentized Range & Additional Distributions
// ----------------------------------------------------------------------------
fn suite_phase2_distributions() {
    let out = [];
    let s = "12_p2_noncentral_dists";
    let tests = [
        // Noncentral t: at 0 equals Phi(-ncp) EXACTLY; at 2 verified by high-res quadrature
        ["nct_10_1.5_cdf_0",     "cdf", "noncentral-t", [10.0, 1.5], 0.0, 0.06680720126885807, 1e-9],
        ["nct_10_1.5_cdf_2",     "cdf", "noncentral-t", [10.0, 1.5], 2.0, 0.659154072442191,   1e-7],
        ["nct_10_0_cdf_2",       "cdf", "noncentral-t", [10.0, 0.0], 2.0, 0.9633059826146297,  1e-9],
        // Noncentral chi-square: exact Poisson-weighted series
        ["ncchi2_4_5_cdf_10",    "cdf", "noncentral-chi-square", [4.0, 5.0], 10.0, 0.638228859582311, 1e-8],
        // Noncentral F: exact Poisson-weighted series
        ["ncf_3_12_6_cdf_3",     "cdf", "noncentral-f", [3.0, 12.0, 6.0], 3.0, 0.5321116779914865, 1e-8],
        // Studentized range Q(k, df): k=2 exact identity Q_{2,df} = sqrt(2)|t_df|; k=4, df=12 Tukey 95%
        ["q_2_10_cdf_3",         "cdf", "studentized-range", [2.0, 10.0], 3.0,     0.9401096755744405, 1e-7],
        ["q_2_10_q_0.95",        "q",   "studentized-range", [2.0, 10.0], 0.95,    3.151064183329407,  1e-6],
        ["q_4_12_cdf_4.19866",   "cdf", "studentized-range", [4.0, 12.0], 4.19866, 0.9499999858824645, 1e-5],
        // Gamma, Uniform, Triangular
        ["gamma_2_3_cdf_6",      "cdf", "gamma", [2.0, 3.0], 6.0, 0.5939941502901619, 1e-11],
        ["uniform_2_10_cdf_5",   "cdf", "uniform", [2.0, 10.0], 5.0, 0.375, 1e-12],
        ["tri_0_10_4_cdf_4",     "cdf", "triangular", [0.0, 4.0, 10.0], 4.0, 0.4, 1e-12],
    ];
    for tc in tests {
        try {
            let val = if tc[1] == "cdf" { dist_cdf(tc[2], tc[3], tc[4]) } else { dist_quantile(tc[2], tc[3], tc[4]) };
            out.push(check_num(s, tc[0], tc[1], val, tc[5], tc[6]));
        } catch (e) {
            out.push(rec(s, tc[0], "DIRECT", 0, tc[1], "error", `${e}`, `${tc[5]}`, "ERROR"));
        }
    }
    // Round-trip cdf(quantile(p)) == p for noncentral t, chi2, F, studentized range
    let rts = [
        ["rt_nct",    "noncentral-t",          [10.0, 1.5],     0.80],
        ["rt_ncchi2", "noncentral-chi-square", [4.0, 5.0],      0.75],
        ["rt_ncf",    "noncentral-f",          [3.0, 12.0, 6.0],0.85],
        ["rt_q",      "studentized-range",     [4.0, 12.0],     0.95],
    ];
    for rt in rts {
        try {
            let qv = dist_quantile(rt[1], rt[2], rt[3]);
            let pv = dist_cdf(rt[1], rt[2], qv);
            out.push(check_num(s, rt[0], "roundtrip", pv, rt[3], 1e-6));
        } catch (e) {
            out.push(rec(s, rt[0], "DIRECT", 0, "roundtrip", "error", `${e}`, `${rt[3]}`, "ERROR"));
        }
    }
    out
}

// ----------------------------------------------------------------------------
// SUITE 13: Mixed Models (REML + Satterthwaite df)
// ----------------------------------------------------------------------------
fn suite_phase2_mixed() {
    let out = [];
    let s = "13_p2_mixed_models";

    // 13a. Balanced Random-Intercept One-Way Model (6 batches x 4 obs = 24)
    let tm1 = new_table("Mixed_OneWay");
    tm1.add_column("Batch", ["B1","B1","B1","B1","B2","B2","B2","B2","B3","B3","B3","B3","B4","B4","B4","B4","B5","B5","B5","B5","B6","B6","B6","B6"]);
    tm1.add_column("Y",     [10.0,11.0,9.0,10.0, 14.0,15.0,13.0,14.0, 12.0,13.0,11.0,12.0, 16.0,17.0,15.0,16.0, 11.0,12.0,10.0,11.0, 15.0,16.0,14.0,15.0]);
    out += run_report_try(s, "mixed_oneway_reml", tm1, "mixed-model", [
        #{ response: "Y", predictors: [], random: [#{ group: "Batch", intercept: true, slopes: [] }], family: "normal", reml: true },
        #{ response: "Y", predictors: [], random: [#{ group: "Batch" }], family: "normal", reml: true },
    ]);

    // 13b. Balanced Paired Mixed Model (8 subjects x 2 treatments = 16; exact REML + Satterthwaite df = 7)
    let tm2 = new_table("Mixed_Paired");
    tm2.add_column("Subject", ["S1","S2","S3","S4","S5","S6","S7","S8", "S1","S2","S3","S4","S5","S6","S7","S8"]);
    tm2.add_column("Trt",     ["T1","T1","T1","T1","T1","T1","T1","T1", "T2","T2","T2","T2","T2","T2","T2","T2"]);
    tm2.add_column("Y",       [10.0,12.0,14.0,16.0,11.0,13.0,15.0,17.0, 13.2,14.8,17.4,18.6,14.1,16.3,17.7,20.3]);
    out += run_report_try(s, "mixed_paired_reml", tm2, "mixed-model", [
        #{ response: "Y", predictors: ["Trt"], random: [#{ group: "Subject", intercept: true, slopes: [] }], family: "normal", reml: true, df_method: "satterthwaite" },
        #{ response: "Y", predictors: ["Trt"], random: [#{ group: "Subject" }], family: "normal", reml: true },
    ]);

    out
}

// ----------------------------------------------------------------------------
// SUITE 14: Nonlinear Regression (Michaelis-Menten & Exponential)
// ----------------------------------------------------------------------------
fn suite_phase2_nonlinear() {
    let out = [];
    let s = "14_p2_nonlinear";

    let tmm = new_table("NL_MichaelisMenten");
    tmm.add_column("S", [0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0]);
    tmm.add_column("V", [18.5, 31.2, 50.8, 72.1, 84.5, 92.0, 101.8, 108.5, 114.2, 117.6]);
    out += run_report_try(s, "nl_michaelis_menten", tmm, "nonlinear-regression", [
        #{ response: "V", form: "michaelis_menten", predictor: "S" },
        #{ response: "V", formula: "Vmax * S / (Km + S)", parameters: [#{ name: "Vmax", start: 120.0 }, #{ name: "Km", start: 3.0 }] },
    ]);

    let texp = new_table("NL_Exponential");
    texp.add_column("x", [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    texp.add_column("y", [2.05, 2.95, 4.48, 6.72, 10.15, 15.10, 22.85, 34.10, 51.40]);
    out += run_report_try(s, "nl_exponential", texp, "nonlinear-regression", [
        #{ response: "y", form: "exponential", predictor: "x" },
        #{ response: "y", formula: "a * exp(b * x)", parameters: [#{ name: "a", start: 2.0 }, #{ name: "b", start: 0.4 }] },
    ]);

    out
}

// ----------------------------------------------------------------------------
// SUITE 15: Ordinal & Nominal Logistic Regression
// ----------------------------------------------------------------------------
fn suite_phase2_ordinal_nominal() {
    let out = [];
    let s = "15_p2_ordinal_nominal";

    let x = [-3.0,-2.5,-2.2,-1.8,-1.5,-1.2,-0.8,-0.5,-0.3,0.0,0.2,0.4,0.6,0.8,1.0,1.2,1.5,1.8,2.0,2.3,2.6,3.0,-0.1,0.9];
    let y_ord = ["Low","Low","Low","Low","Low","Mid","Low","Mid","Low","Mid","Mid","Mid","Low","Mid","High","Mid","High","Mid","High","High","High","High","Mid","High"];
    let y_nom = ["A","A","A","A","A","B","A","B","A","B","B","B","A","B","C","B","C","B","C","C","C","C","B","C"];

    let to = new_table("Ordinal_Logit");
    to.add_column("x", x);
    to.add_column("y", y_ord, "ordinal");
    out += run_report_try(s, "ordinal_logistic", to, "ordinal-logistic", [
        #{ response: "y", predictors: ["x"], order: ["Low", "Mid", "High"] },
    ]);

    let tn = new_table("Nominal_Logit");
    tn.add_column("x", x);
    tn.add_column("y", y_nom, "nominal");
    out += run_report_try(s, "nominal_logistic", tn, "nominal-logistic", [
        #{ response: "y", predictors: ["x"], reference: "A" },
    ]);

    out
}

// ----------------------------------------------------------------------------
// SUITE 16: Time Series (ACF/Ljung-Box, AR(1) MLE, ETS, Decomposition)
// ----------------------------------------------------------------------------
fn suite_phase2_timeseries() {
    let out = [];
    let s = "16_p2_timeseries";

    let tar = new_table("TS_AR1");
    tar.add_column("y", [
        10.2, 10.9, 11.4, 11.0, 10.5, 9.8, 9.5, 9.9, 10.6, 11.2,
        11.8, 11.5, 10.9, 10.1, 9.6, 9.3, 9.7, 10.4, 11.1, 11.6,
        11.2, 10.7, 10.0, 9.4, 9.8, 10.3, 10.8, 11.3, 11.0, 10.4
    ]);
    out += run_report_try(s, "ts_series_desc", tar, "series-description", [
        #{ column: "y", max_lag: 6 },
    ]);
    out += run_report_try(s, "ts_arima_100", tar, "arima", [
        #{ column: "y", orders: [1, 0, 0], constant: true, horizon: 3 },
    ]);
    out += run_report_try(s, "ts_ets_simple", tar, "exponential-smoothing", [
        #{ column: "y", model: "simple", alpha: 0.3, horizon: 3 },
    ]);

    // Classical additive decomposition: exact y_t = 10 + 0.5*t + [-2, 1, 3, -2] (16 obs = 4 cycles)
    let td = new_table("TS_Decomp");
    let seas = [-2.0, 1.0, 3.0, -2.0];
    let yd = [];
    for t in 0..16 {
        yd.push(10.0 + 0.5 * t.to_float() + seas[t % 4]);
    }
    td.add_column("y", yd);
    out += run_report_try(s, "ts_decomp_add", td, "decomposition", [
        #{ column: "y", period: 4, method: "classical-additive" },
    ]);

    out
}

// ----------------------------------------------------------------------------
// SUITE 17: Bayesian Estimation & Bayes Factors
// ----------------------------------------------------------------------------
fn suite_phase2_bayesian() {
    let out = [];
    let s = "17_p2_bayesian";

    // 17a. Bayesian proportion: 14 successes in 20 trials (flat & Jeffreys)
    let tbp = new_table("Bayes_Prop");
    let ev = [];
    for i in 0..14 { ev.push("Yes"); }
    for i in 0..6  { ev.push("No"); }
    tbp.add_column("Success", ev);
    out += run_report_try(s, "bayes_prop_flat", tbp, "bayesian-estimation", [
        #{ parameter: "proportion", response: "Success", event: "Yes", prior: "flat", level: 0.95 },
    ]);
    out += run_report_try(s, "bayes_prop_jeffreys", tbp, "bayesian-estimation", [
        #{ parameter: "proportion", response: "Success", event: "Yes", prior: "default", level: 0.95 },
    ]);

    // 17b. Bayesian mean (Jeffreys) & Bayes Factor (JZS one-sample t) on OneSample data
    let tbm = new_table("Bayes_Mean");
    tbm.add_column("x", [10.2, 9.8, 10.5, 11.1, 9.9, 10.7, 10.3, 10.0, 10.8, 10.7]);
    out += run_report_try(s, "bayes_mean_jeffreys", tbm, "bayesian-estimation", [
        #{ parameter: "mean", response: "x", prior: "default", level: 0.95 },
    ]);
    out += run_report_try(s, "bf_onesample_jzs", tbm, "bayes-factor", [
        #{ test: "one-sample", first: "x", "null": 10.0, scale: 0.7071067811865476, direction: "two-sided" },
    ]);

    // 17c. Bayesian rate: 25 events over exposure 10
    let tbr = new_table("Bayes_Rate");
    tbr.add_column("Events",   [5.0, 7.0, 4.0, 6.0, 3.0]);
    tbr.add_column("Exposure", [2.0, 2.0, 2.0, 2.0, 2.0]);
    out += run_report_try(s, "bayes_rate_jeffreys", tbr, "bayesian-estimation", [
        #{ parameter: "rate", response: "Events", denominator: "Exposure", prior: "default", level: 0.95 },
    ]);

    out
}

// ----------------------------------------------------------------------------
// SUITE 18: Adversarial & Numerical Edge Cases
// ----------------------------------------------------------------------------
fn suite_phase2_adversarial() {
    let out = [];
    let s = "18_p2_adversarial";

    // 18a. Rank-deficient / perfectly collinear OLS: x2 = 2*x1 + 3
    let tcol = new_table("Adv_Collinear");
    tcol.add_column("x1", [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    tcol.add_column("x2", [5.0, 7.0, 9.0, 11.0, 13.0, 15.0, 17.0, 19.0]);
    tcol.add_column("y",  [2.1, 4.0, 6.2, 7.9, 10.1, 12.0, 14.2, 15.9]);
    out += run_adversarial(s, "adv_collinear_lm", tcol, "linear-model", #{ response: "y", predictors: ["x1", "x2"] });

    // 18b. Complete separation in logistic regression
    let tsep = new_table("Adv_Separation");
    tsep.add_column("x", [-5.0,-4.0,-3.0,-2.0,-1.0, 1.0,2.0,3.0,4.0,5.0]);
    tsep.add_column("y", [0,0,0,0,0, 1,1,1,1,1], "nominal");
    out += run_adversarial(s, "adv_logistic_separation", tsep, "generalized-linear-model", #{ response: "y", predictors: ["x"], family: "binomial", link: "logit" });

    // 18c. Extreme scale 1e100 & 1e-100 in distribution
    let tsc = new_table("Adv_ExtremeScale");
    tsc.add_column("huge", [1e100, 2e100, 3e100, 4e100, 5e100]);
    tsc.add_column("tiny", [1e-100, 2e-100, 3e-100, 4e-100, 5e-100]);
    out += run_report_try(s, "adv_scale_1e100",  tsc, "distribution", [#{ column: "huge" }]);
    out += run_report_try(s, "adv_scale_1e_100", tsc, "distribution", [#{ column: "tiny" }]);

    // 18d. Exact n=2 one-sample t-test ([10, 12] vs 10 -> t=1, df=1, p=0.5 EXACT)
    let tn2 = new_table("Adv_N2");
    tn2.add_column("x", [10.0, 12.0]);
    out += run_report_try(s, "adv_n2_onesample", tn2, "one-sample", [#{ column: "x", null_mean: 10.0, alternative: "two-sided", level: 0.95 }]);

    // 18e. Single-observation distribution (n=1)
    let tn1 = new_table("Adv_N1");
    tn1.add_column("x", [42.0]);
    out += run_adversarial(s, "adv_n1_distribution", tn1, "distribution", #{ column: "x" });

    // 18f. Zero-variance identical two groups
    let tzv = new_table("Adv_ZeroVarGroups");
    tzv.add_column("g", ["A","A","A","A","B","B","B","B"]);
    tzv.add_column("y", [5.0,5.0,5.0,5.0, 5.0,5.0,5.0,5.0]);
    out += run_adversarial(s, "adv_zero_var_bivariate", tzv, "bivariate", #{ x: "g", y: "y" });

    // 18g. 100% censored survival group
    let tcs = new_table("Adv_AllCensored");
    tcs.add_column("t", [5.0, 10.0, 15.0, 20.0, 3.0, 6.0, 9.0, 12.0]);
    tcs.add_column("c", [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
    tcs.add_column("g", ["AllCens","AllCens","AllCens","AllCens", "Events","Events","Events","Events"]);
    out += run_adversarial(s, "adv_all_censored_survival", tcs, "survival", #{ time: "t", status: "c", status_coding: "nonzero-censored", group: "g" });

    out
}

// ============================================================================
// SUITE 19: Biostat, Clinical & Core Inference (14 remaining + 3 wrappers + 2 tab)
// ============================================================================
fn suite_19_biostat_core() {
    let out = [];
    let s = "19_biostat_core";

    // 19a. Proportions (k=14, n=20 vs p0=0.50; uses `outcome` key!)
    let tp = new_table("Props");
    let ev = []; for i in 0..14 { ev.push("Yes"); } for i in 0..6 { ev.push("No"); }
    let pg = []; for i in 0..10 { pg.push("G1"); } for i in 0..10 { pg.push("G2"); }
    tp.add_column("Outcome", ev);
    tp.add_column("Grp", pg);
    let prop_cands = [
        #{ comparison: "one-sample", outcome: "Outcome", event: "Yes", null_proportion: 0.5, level: 0.95 },
        #{ comparison: "one", outcome: "Outcome", event: "Yes", null_proportion: 0.5, level: 0.95 },
        #{ comparison: "value", outcome: "Outcome", event: "Yes", null_proportion: 0.5, level: 0.95 },
        #{ comparison: "groups", outcome: "Outcome", group: "Grp", event: "Yes", level: 0.95 },
    ];
    out += run_report_try(s, "proportions_one_sample", tp, "proportions", prop_cands);

    // 19b. Event Rates (25 events / 10 exposure vs null_rate=1.5)
    let tr = new_table("Rates");
    tr.add_column("Events", [5.0, 7.0, 4.0, 6.0, 3.0]);
    tr.add_column("Exposure", [2.0, 2.0, 2.0, 2.0, 2.0]);
    out += run_report_try(s, "rates_one_sample", tr, "rates", [
        #{ comparison: "one", count: "Events", exposure: "Exposure", null_rate: 1.5, level: 0.95 },
    ]);

    // 19c. 2x2 AB/BA Bioequivalence Crossover (12 subjects)
    let txo = new_table("Crossover_2x2");
    txo.add_column("Subject", [1,1,2,2,3,3,4,4,5,5,6,6, 7,7,8,8,9,9,10,10,11,11,12,12], "nominal");
    txo.add_column("Period",  ["P1","P2","P1","P2","P1","P2","P1","P2","P1","P2","P1","P2", "P1","P2","P1","P2","P1","P2","P1","P2","P1","P2","P1","P2"]);
    txo.add_column("Trt",     ["R","T","R","T","R","T","R","T","R","T","R","T", "T","R","T","R","T","R","T","R","T","R","T","R"]);
    txo.add_column("AUC",     [100.0,102.0, 110.0,108.0, 95.0,99.0, 105.0,103.0, 120.0,118.0, 90.0,94.0,
                               104.0,100.0, 112.0,114.0, 98.0,96.0, 107.0,105.0, 115.0,118.0, 93.0,91.0]);
    out += run_report_try(s, "crossover_bioeq", txo, "crossover", [
        #{ response: "AUC", subject: "Subject", period: "Period", treatment: "Trt", reference: "R", scale: "ratio", bounds: [0.80, 1.25], alpha: 0.05 },
    ]);

    // 19d. Factorial Repeated Measures (8 subjects x 3 within conditions)
    let trm = new_table("RepeatedMeasures");
    trm.add_column("Subj", [1,1,1, 2,2,2, 3,3,3, 4,4,4, 5,5,5, 6,6,6, 7,7,7, 8,8,8], "nominal");
    trm.add_column("Cond", ["C1","C2","C3","C1","C2","C3","C1","C2","C3","C1","C2","C3","C1","C2","C3","C1","C2","C3","C1","C2","C3","C1","C2","C3"]);
    trm.add_column("Y",    [10.0,12.0,15.0, 12.0,15.0,17.0, 9.0,11.0,16.0, 11.0,14.0,18.0,
                            13.0,15.0,19.0, 8.0,12.0,14.0, 10.0,13.0,17.0, 11.0,14.0,16.0]);
    out += run_report_try(s, "factorial_rm", trm, "factorial-repeated-measures", [
        #{ response: "Y", subject: "Subj", within: ["Cond"], between: [] },
    ]);

    // 19e. Nested Comparison (2 groups x 3 subjects x 3 reps)
    let tne = new_table("Nested");
    tne.add_column("Group", ["T1","T1","T1","T1","T1","T1","T1","T1","T1", "T2","T2","T2","T2","T2","T2","T2","T2","T2"]);
    tne.add_column("Subj",  ["S1","S1","S1","S2","S2","S2","S3","S3","S3", "S1","S1","S1","S2","S2","S2","S3","S3","S3"]);
    tne.add_column("Y",     [10.0,11.0,9.0, 12.0,13.0,11.0, 11.0,10.0,12.0, 16.0,17.0,15.0, 18.0,19.0,17.0, 17.0,16.0,18.0]);
    out += run_report_try(s, "nested_comparison", tne, "nested-comparison", [
        #{ response: "Y", group: "Group", subject: "Subj", level: 0.95 },
    ]);

    // 19f. Method Comparison (Deming lambda=1 & Passing-Bablok)
    let tmc = new_table("MethodComp");
    tmc.add_column("Ref",  [10.0,20.0,30.0,40.0,50.0,60.0,70.0,80.0,90.0,100.0]);
    tmc.add_column("Test", [12.5,22.0,34.0,43.5,56.0,65.5,78.0,87.0,99.5,110.0]);
    out += run_report_try(s, "method_comparison", tmc, "method-comparison", [
        #{ reference: "Ref", test: "Test", deming: true, passing_bablok: true, variance_ratio: 1.0, level: 0.95 },
    ]);

    // 19g. Dose-Response Probit (log10)
    let tdr = new_table("DoseResp");
    tdr.add_column("Dose", [1.0, 2.0, 4.0, 8.0, 16.0]);
    tdr.add_column("Resp", [1.0, 4.0, 10.0, 16.0, 19.0]);
    tdr.add_column("N",    [20.0, 20.0, 20.0, 20.0, 20.0]);
    out += run_report_try(s, "dose_response_probit", tdr, "dose-response", [
        #{ dose: "Dose", response: "Resp", trials: "N", link: "probit", scale: "log10", probabilities: [0.5], level: 0.95 },
    ]);

    // 19h. Shelf-Life (single batch linear degradation vs lower=90)
    let tsl = new_table("ShelfLife");
    tsl.add_column("Month", [0.0, 3.0, 6.0, 9.0, 12.0, 18.0, 24.0]);
    tsl.add_column("Potency", [100.0, 99.1, 98.3, 97.2, 96.4, 94.5, 92.8]);
    out += run_report_try(s, "shelf_life", tsl, "shelf-life", [
        #{ time: "Month", response: "Potency", lower: 90.0, level: 0.95, time_unit: "months" },
    ]);

    // 19i. Pharmacokinetics (NCA, linear trapezoid, 100 mg oral)
    let tpk = new_table("PK_NCA");
    tpk.add_column("Subj", ["S1","S1","S1","S1","S1","S1","S1","S1"]);
    tpk.add_column("Time", [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 12.0, 24.0]);
    tpk.add_column("Conc", [0.0, 5.0, 12.0, 10.0, 6.4, 3.2, 1.6, 0.4]);
    out += run_report_try(s, "pk_nca_linear", tpk, "pharmacokinetics", [
        #{ subject: "Subj", time: "Time", concentration: "Conc", dose: 100.0, auc_method: "linear", administration: "extravascular", terminal: "last-points", terminal_points: 4 },
    ]);

    // 19j. Area under Curve (trapezoid + Bailer SE)
    let tauc = new_table("AUC_Bailer");
    tauc.add_column("t", [0.0,0.0, 1.0,1.0, 2.0,2.0, 4.0,4.0]);
    tauc.add_column("y", [0.0,0.0, 3.0,5.0, 7.0,9.0, 1.0,3.0]);
    out += run_report_try(s, "auc_bailer", tauc, "area-under-curve", [
        #{ x: "t", y: "y", baseline: 0.0, level: 0.95 },
    ]);

    // 19k. Treatment Effects (IPW & Doubly Robust)
    let tte = new_table("TreatEff");
    tte.add_column("Trt", ["C","C","C","C","C","C","C","C","C","C", "T","T","T","T","T","T","T","T","T","T"]);
    tte.add_column("Cov", [1.0,2.0,3.0,4.0,5.0,1.5,2.5,3.5,4.5,5.5, 1.2,2.2,3.2,4.2,5.2,1.8,2.8,3.8,4.8,5.8]);
    // Exact Y = 10 + 2*Cov + 5*I(Trt=="T") + tiny balanced noise -> ATE = 5.0!
    tte.add_column("Y",   [12.1,13.9,16.1,17.9,20.0,13.0,15.1,16.9,19.1,20.9,
                           17.4,19.5,21.3,23.5,25.3,18.6,20.5,22.7,24.5,26.7]);
    out += run_report_try(s, "treatment_effects_dr", tte, "treatment-effects", [
        #{ treatment: "Trt", treated_level: "T", outcome: "Y", outcome_kind: "continuous", covariates: ["Cov"], method: "doubly-robust", estimand: "ate", intervals: "sandwich" },
    ]);

    // 19l. Many-Tests & Screening
    let tmt = new_table("ManyTests");
    tmt.add_column("Grp", ["A","A","A","A","A","A", "B","B","B","B","B","B"]);
    tmt.add_column("G1",  [10.0,10.2,9.8,10.1,9.9,10.0, 15.0,15.2,14.8,15.1,14.9,15.0]);
    tmt.add_column("G2",  [10.0,11.0,9.0,10.5,9.5,10.0, 10.1,11.1,9.1,10.4,9.6,10.0]);
    tmt.add_column("G3",  [5.0,5.1,4.9,5.2,4.8,5.0,     7.0,7.1,6.9,7.2,6.8,7.0]);
    out += run_report_try(s, "many_tests_welch", tmt, "many-tests", [
        #{ columns: ["G1","G2","G3"], group: "Grp", test: "welch", adjust: "bh" },
    ]);
    out += run_report_try(s, "screening_linear", tmt, "screening", [
        #{ responses: ["G1","G2","G3"], factors: ["Grp"], model: "linear", fdr: "bh" },
    ]);

    // 19m. Distribution Identification, Multiway Table, Multiple Response, Report Wrappers
    let tdi = new_table("DistId");
    tdi.add_column("x", [2.1,3.5,4.2,5.0,5.8,6.4,7.1,8.3,9.2,10.5,12.0,14.1,16.5,19.0,23.2]);
    out += run_report_try(s, "distribution_identification", tdi, "distribution-identification", [
        #{ column: "x", distributions: ["normal", "weibull", "lognormal", "gamma"], transformations: false, plots: 2 },
    ]);
    let tmw = new_table("Multiway");
    tmw.add_column("R", ["E","E","E","W","W","W"]);
    tmw.add_column("C", ["X","Y","X","X","Y","Y"]);
    tmw.add_column("V", [10.0,20.0,30.0,40.0,50.0,60.0]);
    out += run_report_try(s, "multiway_table", tmw, "multiway-table", [
        #{ rows: ["R"], columns: ["C"], measures: ["V"], statistics: ["n", "mean"] },
    ]);
    let tmr = new_table("MultiResp");
    tmr.add_column("Heard", ["Web;Email", "Web", "Email;Radio", "Web;Radio", "Email", "Web;Email;Radio"]);
    out += run_report_try(s, "multiple_response", tmr, "multiple-response", [
        #{ column: "Heard", delimiter: ";" },
    ]);
    let tap = new_table("AdjP");
    tap.add_column("p", [0.001, 0.01, 0.04, 0.05, 0.20, 0.80]);
    out += run_report_try(s, "adjust_p_values_rep", tap, "adjust-p-values", [#{ p_values: "p" }]);
    out += run_report_try(s, "dist_calculator_rep", tap, "distribution-calculator", [
        #{ family: "normal", parameters: #{ mean: 0.0, sd: 1.0 }, region: "below", a: 1.96, probability: 0.975 },
    ]);
    let tbs = new_table("BestSubRep");
    tbs.add_column("y",  [78.5,74.3,104.3,87.6,95.9,109.2,102.7,72.5,93.1,115.9,83.8,113.3,109.4]);
    tbs.add_column("x1", [7.0,1.0,11.0,11.0,7.0,11.0,3.0,1.0,2.0,21.0,1.0,11.0,10.0]);
    tbs.add_column("x2", [26.0,29.0,56.0,31.0,52.0,55.0,71.0,31.0,54.0,47.0,40.0,66.0,68.0]);
    tbs.add_column("x3", [6.0,15.0,8.0,8.0,6.0,9.0,17.0,22.0,18.0,4.0,23.0,9.0,8.0]);
    tbs.add_column("x4", [60.0,52.0,20.0,47.0,33.0,22.0,6.0,44.0,22.0,26.0,34.0,12.0,12.0]);
    out += run_report_try(s, "best_subsets_rep", tbs, "best-subsets", [
        #{ response: "y", predictors: ["x1","x2","x3","x4"], models_per_size: 1 },
    ]);

    out
}

// ============================================================================
// SUITE 20: Quality, SPC & Measurement Systems (ALL 19 remaining)
// ============================================================================
fn suite_20_quality_msa() {
    let out = [];
    let s = "20_quality_msa";

    let tq = new_table("SPC_Data");
    tq.add_column("x", [10.0,10.2,9.8,10.1,9.9,10.3,9.7,10.0,10.1,9.9,10.2,9.8,10.0,10.1,9.9,10.2,9.8,10.0,10.1,9.9]);
    tq.add_column("x2",[20.1,20.3,19.8,20.2,19.9,20.4,19.6,20.0,20.2,19.8,20.3,19.7,20.1,20.0,19.9,20.3,19.8,20.1,20.0,19.9]);
    tq.add_column("Sub", [1,1,1,1, 2,2,2,2, 3,3,3,3, 4,4,4,4, 5,5,5,5], "nominal");
    out += run_report_try(s, "ewma_chart", tq, "ewma-chart", [#{ column: "x", lambda: 0.2, width: 3.0 }]);
    out += run_report_try(s, "cusum_chart", tq, "cusum-chart", [#{ column: "x", k: 0.5, h: 5.0 }]);
    out += run_report_try(s, "between_within_cap", tq, "between-within-capability", [
        #{ column: "x", subgroup: "Sub", lower: 9.0, upper: 11.0, target: 10.0 },
    ]);
    out += run_report_try(s, "multivariate_chart_t2", tq, "multivariate-chart", [
        #{ chart: "hotelling-t2", columns: ["x","x2"], subgroup_size: 1 },
    ]);
    out += run_report_try(s, "pca_chart", tq, "pca-chart", [
        #{ columns: ["x","x2"], components: 1 },
    ]);

    // Attribute chart (p-chart), Attribute capability, Acceptance sampling, Monitoring limits
    let ta = new_table("Attr_SPC");
    ta.add_column("Defects", [3.0, 5.0, 2.0, 4.0, 6.0, 3.0, 4.0, 5.0, 2.0, 6.0]);
    ta.add_column("Size",    [100.0,100.0,100.0,100.0,100.0,100.0,100.0,100.0,100.0,100.0]);
    out += run_report_try(s, "attribute_chart_p", ta, "attribute-chart", [
        #{ chart: "p", count: "Defects", size: "Size" },
    ]);
    out += run_report_try(s, "attribute_capability", ta, "attribute-capability", [
        #{ model: "binomial", count: "Defects", size: "Size", level: 0.95 },
    ]);
    out += run_report_try(s, "acceptance_sampling", ta, "acceptance-sampling", [
        #{ design: "none", model: "binomial", aql: 0.02, alpha: 0.05, ltpd: 0.10, beta: 0.10, plans: [#{ "type": "single", n: 50, c: 2 }] },
        #{ design: "single", model: "binomial", aql: 0.02, alpha: 0.05, ltpd: 0.10, beta: 0.10 },
    ]);
    out += run_report_try(s, "monitoring_limits", ta, "monitoring-limits", [
        #{ value: "Defects", readings: "counts", family: "poisson" },
    ]);

    // ANOM (Analysis of Means), Pareto, Multi-Vari, Cause-and-Effect
    let tan = new_table("ANOM_Data");
    tan.add_column("Grp", ["G1","G1","G1","G1","G1", "G2","G2","G2","G2","G2", "G3","G3","G3","G3","G3", "G4","G4","G4","G4","G4"]);
    tan.add_column("Y",   [10.0,11.0,9.0,10.5,9.5, 12.0,13.0,11.0,12.5,11.5, 10.2,10.8,9.8,10.1,9.9, 14.0,15.0,13.0,14.5,13.5]);
    out += run_report_try(s, "anom_means", tan, "analysis-of-means", [
        #{ data: "means", response: "Y", group: "Grp", alpha: 0.05 },
    ]);
    out += run_report_try(s, "multi_vari", tan, "multi-vari", [
        #{ response: "Y", factors: ["Grp"] },
    ]);
    let tpar = new_table("Pareto_CE");
    tpar.add_column("Branch", ["Machine","Machine","Method","Material","People"]);
    tpar.add_column("Cause",  ["Wear","Vibration","Setup","Moisture","Training"]);
    tpar.add_column("Freq",   [45.0, 25.0, 15.0, 10.0, 5.0]);
    out += run_report_try(s, "pareto_chart", tpar, "pareto-chart", [#{ category: "Cause", frequency: "Freq" }]);
    out += run_report_try(s, "cause_and_effect", tpar, "cause-and-effect", [#{ causes: ["Branch","Cause"], effect: "Defects" }]);

    // MSA: Gauge R&R (crossed), Gauge Linearity, Gauge Repeatability (Cg/Cgk), ICC, Attribute Agreement, Attribute Gauge
    let tgrr = new_table("Gauge_RR");
    tgrr.add_column("Part", ["P1","P1","P2","P2","P3","P3","P4","P4","P5","P5", "P1","P1","P2","P2","P3","P3","P4","P4","P5","P5"]);
    tgrr.add_column("Op",   ["O1","O1","O1","O1","O1","O1","O1","O1","O1","O1", "O2","O2","O2","O2","O2","O2","O2","O2","O2","O2"]);
    tgrr.add_column("Meas", [10.1,10.3, 15.0,15.2, 20.2,20.0, 25.1,25.3, 30.0,30.2,
                             10.5,10.7, 15.6,15.4, 20.6,20.8, 25.5,25.7, 30.6,30.4]);
    out += run_report_try(s, "gauge_study_crossed", tgrr, "gauge-study", [
        #{ part: "Part", operator: "Op", measurement: "Meas", design: "crossed", study_multiplier: 6.0, tolerance: 30.0, pool_interaction: false },
    ]);

    let tgl = new_table("Gauge_Lin");
    tgl.add_column("Ref",  [2.0,2.0, 4.0,4.0, 6.0,6.0, 8.0,8.0, 10.0,10.0]);
    tgl.add_column("Meas", [2.01,1.99, 4.11,4.09, 6.21,6.19, 8.31,8.29, 10.41,10.39]);
    out += run_report_try(s, "gauge_linearity", tgl, "gauge-linearity", [
        #{ reference: "Ref", measurement: "Meas", confidence: 0.95 },
    ]);

    let tgrep = new_table("Gauge_Rep");
    tgrep.add_column("Meas", [10.01,10.03,9.99,10.02,10.00,10.04,9.98,10.01,10.02,10.00]);
    out += run_report_try(s, "gauge_repeatability", tgrep, "gauge-repeatability", [
        #{ measurement: "Meas", reference: 10.0, tolerance: 2.0, percent_of_tolerance: 20.0, spread: 6.0 },
    ]);

    let ticc = new_table("ICC_Data");
    ticc.add_column("Part", ["P1","P1","P1","P2","P2","P2","P3","P3","P3","P4","P4","P4","P5","P5","P5"]);
    ticc.add_column("Op",   ["R1","R2","R3","R1","R2","R3","R1","R2","R3","R1","R2","R3","R1","R2","R3"]);
    ticc.add_column("Y",    [10.1,10.4,11.1, 13.9,14.6,14.9, 18.2,18.4,19.1, 21.8,22.7,22.9, 26.1,26.4,27.2]);
    out += run_report_try(s, "intraclass_corr", ticc, "intraclass-correlation", [
        #{ part: "Part", operator: "Op", measurement: "Y", confidence: 0.95 },
    ]);

    // Attribute agreement: 2 raters x 20 parts, contingency [[9,1],[2,8]] -> kappa = 0.70 exact!
    let taa = new_table("Attr_Agree");
    let ap = []; let ar = []; let av = [];
    for i in 1..21 {
        ap.push(`P${i}`); ar.push("A1"); av.push(if i <= 10 { "Pass" } else { "Fail" });
        ap.push(`P${i}`); ar.push("A2");
        let v2 = if i <= 9 { "Pass" } else if i == 10 { "Fail" } else if i <= 12 { "Pass" } else { "Fail" };
        av.push(v2);
    }
    taa.add_column("Part", ap); taa.add_column("Appraiser", ar); taa.add_column("Rating", av);
    out += run_report_try(s, "attribute_agreement", taa, "attribute-agreement", [
        #{ part: "Part", appraiser: "Appraiser", rating: "Rating", ordinal: false },
    ]);

    let tag = new_table("Attr_Gauge");
    tag.add_column("Ref", [9.6, 9.8, 9.9, 10.0, 10.1, 10.2, 10.4]);
    tag.add_column("Acc", [0.0, 2.0, 6.0, 10.0, 14.0, 18.0, 20.0]);
    tag.add_column("Chk", [20.0, 20.0, 20.0, 20.0, 20.0, 20.0, 20.0]);
    out += run_report_try(s, "attribute_gauge", tag, "attribute-gauge", [
        #{ reference: "Ref", acceptance: "Acc", checks: "Chk", limit: 10.0 },
    ]);

    out
}

// ============================================================================
// SUITE 21: Reliability & Survival Extensions (ALL 9 remaining)
// ============================================================================
fn suite_21_reliability() {
    let out = [];
    let s = "21_reliability";

    // 21a. Survival Regression (Weibull AFT, uncensored)
    let tsr = new_table("SurvReg");
    tsr.add_column("x", [0.0,0.0,0.0,0.0, 1.0,1.0,1.0,1.0, 2.0,2.0,2.0,2.0]);
    tsr.add_column("t", [10.0,15.0,22.0,30.0, 6.0,9.0,13.0,18.0, 3.5,5.0,7.5,10.5]);
    out += run_report_try(s, "survival_regression_weib", tsr, "survival-regression", [
        #{ layout: "times", time: "t", predictors: ["x"], distribution: "weibull" },
    ]);

    // 21b. Life-Stress (Arrhenius Weibull)
    let tls = new_table("LifeStress");
    tls.add_column("Temp", [80.0,80.0,80.0,80.0, 100.0,100.0,100.0,100.0, 120.0,120.0,120.0,120.0]);
    tls.add_column("Hours",[1200.0,1500.0,1800.0,2100.0, 420.0,510.0,630.0,740.0, 140.0,180.0,220.0,270.0]);
    out += run_report_try(s, "life_stress_arrhenius", tls, "life-stress", [
        #{ layout: "times", time: "Hours", stresses: [#{ column: "Temp", relationship: "arrhenius", unit: "celsius" }], "use": [40.0], distribution: "weibull" },
    ]);

    // 21c. Fatigue (Basquin S-N)
    let tfat = new_table("Fatigue");
    tfat.add_column("Stress", [400.0,400.0, 350.0,350.0, 300.0,300.0, 250.0,250.0]);
    tfat.add_column("Cycles", [12000.0,15000.0, 41000.0,48000.0, 180000.0,220000.0, 1100000.0,1400000.0]);
    out += run_report_try(s, "fatigue_basquin", tfat, "fatigue", [
        #{ cycles: "Cycles", stress: "Stress", form: "basquin", distribution: "lognormal" },
    ]);

    // 21d. Degradation (linear repeated paths -> threshold 10)
    let tdeg = new_table("Degradation");
    tdeg.add_column("Unit", ["U1","U1","U1","U1", "U2","U2","U2","U2", "U3","U3","U3","U3", "U4","U4","U4","U4"]);
    tdeg.add_column("Time", [0.0,1.0,2.0,3.0, 0.0,1.0,2.0,3.0, 0.0,1.0,2.0,3.0, 0.0,1.0,2.0,3.0]);
    tdeg.add_column("Deg",  [0.0,2.0,4.0,6.0, 0.0,2.5,5.0,7.5, 0.0,1.8,3.6,5.4, 0.0,2.2,4.4,6.6]);
    out += run_report_try(s, "degradation_linear", tdeg, "degradation", [
        #{ layout: "repeated", unit: "Unit", time: "Time", response: "Deg", path: "linear", threshold: 10.0, direction: "rising", method: "pseudo-failure-times", distribution: "weibull" },
    ]);

    // 21e. Competing Risks (exact Aalen-Johansen CIF1(14) = 0.472222)
    let tcr = new_table("CompRisks");
    tcr.add_column("Time",  [2.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 20.0]);
    tcr.add_column("Cause", ["C1","C2","C1","Cens","C1","C2","Cens","C1","C2","Cens"]);
    out += run_report_try(s, "competing_risks", tcr, "competing-risks", [
        #{ time: "Time", cause: "Cause", censor_value: "Cens", times: [5.0, 14.0] },
    ]);

    // 21f. Reliability Growth (Crow-AMSAA, exact closed-form beta)
    let trg = new_table("RelGrowth");
    trg.add_column("Time", [5.0, 12.0, 21.0, 33.0, 48.0, 64.0, 81.0, 100.0]);
    out += run_report_try(s, "reliability_growth", trg, "reliability-growth", [
        #{ time: "Time", beta: "unbiased" },
    ]);

    // 21g. Repairable Systems (MCF)
    let trep = new_table("Repairable");
    trep.add_column("Sys",   ["S1","S1","S1", "S2","S2","S2", "S3","S3"]);
    trep.add_column("Age",   [10.0, 25.0, 50.0, 15.0, 35.0, 50.0, 20.0, 50.0]);
    trep.add_column("Event", [1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0]);
    out += run_report_try(s, "repairable_systems", trep, "repairable-systems", [
        #{ system: "Sys", time: "Age", event: "Event" },
    ]);

    // 21h. Warranty Returns (triangular calendar layout: upper-right triangle, empty before shipment!)
    let twar = new_table("Warranty");
    twar.add_column("Period",  ["M1","M2","M3","M4"]);
    twar.add_column("Shipped", [1000.0, 1200.0, 1100.0, 1300.0]);
    twar.add_column("R1",      [5.0,  (),   (),   ()]);
    twar.add_column("R2",      [8.0,  7.0,  (),   ()]);
    twar.add_column("R3",      [11.0, 10.0, 6.0,  ()]);
    twar.add_column("R4",      [14.0, 13.0, 9.0,  8.0]);
    out += run_report_try(s, "warranty_returns", twar, "warranty-returns", [
        #{ layout: "triangular", label: "Period", shipped: "Shipped", returns: ["R1","R2","R3","R4"], families: ["weibull"], detail: "weibull", horizon: 3 },
    ]);

    // 21i. Reliability Test Plan (demonstration: R=0.90, C=0.95, beta=1.5, c=0 -> n=29)
    out += run_report_try(s, "reliability_test_plan", twar, "reliability-test-plan", [
        #{ plan: "demonstration", reliability: 0.90, time: 100.0, confidence: 0.95, shape: 1.5, failures: 0, test_time: 100.0 },
    ]);

    out
}

// ============================================================================
// SUITE 22: Multivariate, Clustering, Latent, Functional & Text (ALL 13 remaining)
// ============================================================================
fn suite_22_multivariate_text() {
    let out = [];
    let s = "22_multivariate_text";

    // 22a. Outlier Distances (Mahalanobis exact row 10 = 2.84596)
    let tod = new_table("OutlierDist");
    tod.add_column("x", [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,25.0]);
    tod.add_column("y", [2.0,4.1,5.9,8.2,10.0,11.8,14.1,16.0,17.9,5.0]);
    out += run_report_try(s, "outlier_distances", tod, "outlier-distances", [
        #{ columns: ["x","y"], distance: "mahalanobis", alpha: 0.05 },
    ]);

    // 22b. Correspondence Analysis (3x3 table, exact chi2=65.3493, total inertia=0.435662)
    let tca = new_table("CorrAnal");
    let cr = []; let cc = [];
    let counts = [[30,10,5],[10,25,15],[5,10,40]];
    let rlabs = ["R1","R2","R3"]; let clabs = ["C1","C2","C3"];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..counts[i][j] { cr.push(rlabs[i]); cc.push(clabs[j]); }
        }
    }
    tca.add_column("RowCat", cr); tca.add_column("ColCat", cc);
    out += run_report_try(s, "correspondence_anal", tca, "correspondence", [
        #{ rows: "RowCat", columns: "ColCat" },
    ]);

    // 22c. Two clear multivariate clusters (for Clustering, GMM, LDA, Factor, PCoA, Embedding)
    let tmv = new_table("MultiBlobs");
    tmv.add_column("Cls", ["A","A","A","A","A","A","A","A", "B","B","B","B","B","B","B","B"]);
    tmv.add_column("X1",  [1.0,1.2,0.8,1.1,0.9,1.3,0.7,1.0,  10.0,10.2,9.8,10.1,9.9,10.3,9.7,10.0]);
    tmv.add_column("X2",  [2.0,2.3,1.8,2.1,1.9,2.2,1.7,2.0,  12.0,12.3,11.8,12.1,11.9,12.2,11.7,12.0]);
    tmv.add_column("X3",  [5.0,5.2,4.9,5.1,4.8,5.3,4.7,5.0,  1.0,1.2,0.9,1.1,0.8,1.3,0.7,1.0]);
    tmv.add_column("X4",  [5.1,5.3,4.8,5.0,4.9,5.2,4.8,5.1,  1.1,1.3,0.8,1.0,0.9,1.2,0.8,1.1]);
    out += run_report_try(s, "clustering_kmeans", tmv, "clustering", [
        #{ columns: ["X1","X2","X3"], standardize: false, method: "k-means", k: 2, seed: 1 },
    ]);
    out += run_report_try(s, "clustering_hier", tmv, "clustering", [
        #{ columns: ["X1","X2","X3"], standardize: false, method: "hierarchical", k: 2, linkage: "ward" },
    ]);
    out += run_report_try(s, "gaussian_mixture", tmv, "gaussian-mixture", [
        #{ columns: ["X1","X2"], structures: ["EII","VVV"], min_components: 1, max_components: 3, starts: 3, seed: 1 },
    ]);
    out += run_report_try(s, "discriminant_lda", tmv, "discriminant-analysis", [
        #{ response: "Cls", predictors: ["X1","X2","X3"], rule: "linear", priors: "equal" },
    ]);
    out += run_report_try(s, "factor_analysis_ml", tmv, "factor-analysis", [
        #{ columns: ["X1","X2","X3","X4"], factors: 1, extraction: "principal-axis", rotation: "none" },
    ]);
    out += run_report_try(s, "principal_coords", tmv, "principal-coordinates", [
        #{ columns: ["X1","X2","X3"], distances: false, metric: "euclidean" },
    ]);
    out += run_report_try(s, "embedding_mds", tmv, "embedding", [
        #{ method: "classical-mds", columns: ["X1","X2","X3"], distances: false, dimensions: 2 },
    ]);

    // 22d. Latent Class Analysis (3 binary items, 2 clear classes)
    let tlc = new_table("LatentClass");
    tlc.add_column("I1", ["Y","Y","Y","Y","Y","Y","Y","N", "N","N","N","N","N","N","N","Y"]);
    tlc.add_column("I2", ["Y","Y","Y","Y","Y","Y","N","Y", "N","N","N","N","N","N","Y","N"]);
    tlc.add_column("I3", ["Y","Y","Y","Y","Y","N","Y","Y", "N","N","N","N","N","Y","N","N"]);
    out += run_report_try(s, "latent_class", tlc, "latent-class", [
        #{ items: ["I1","I2","I3"], min_classes: 1, max_classes: 2, starts: 4, seed: 1 },
    ]);

    // 22e. Functional Data Analysis (4 smooth curves x 8 time points)
    let tfd = new_table("FuncData");
    let fc = []; let ft = []; let fv = [];
    let amps = [1.0, 1.5, 2.0, 2.5];
    for ci in 0..4 {
        for ti in 0..8 {
            let x = ti.to_float() / 7.0;
            fc.push(`C${ci+1}`);
            ft.push(x);
            fv.push(amps[ci] * sin(3.141592653589793 * x) + 0.05 * ci.to_float());
        }
    }
    tfd.add_column("Curve", fc); tfd.add_column("Time", ft); tfd.add_column("Val", fv);
    out += run_report_try(s, "functional_data", tfd, "functional-data", [
        #{ curve: "Curve", time: "Time", value: "Val", basis: "b-spline", functions: 5, smoothing: "gcv", components: 2 },
    ]);

    // 22f. Text Exploration, Topic Model, Sentiment
    let ttx = new_table("TextDocs");
    ttx.add_column("Review", [
        "great coffee excellent flavor and rich crema",
        "excellent espresso rich flavor love this machine",
        "wonderful coffee aroma smooth espresso very happy",
        "terrible leak broken pump awful noise disappointed",
        "broken heater terrible machine awful quality leak",
        "bad pump loud noise broken valve very disappointed",
        "great flavor smooth espresso machine works well",
        "awful leak loud pump terrible broken coffee maker",
    ]);
    out += run_report_try(s, "text_exploration", ttx, "text-exploration", [
        #{ column: "Review", min_document_frequency: 2, dimensions: 2, clusters: 2, seed: 1 },
    ]);
    out += run_report_try(s, "topic_model_lda", ttx, "topic-model", [
        #{ column: "Review", min_document_frequency: 2, topics: 2, iterations: 150, burn_in: 50, seed: 1 },
    ]);
    out += run_report_try(s, "sentiment_analysis", ttx, "sentiment", [
        #{ column: "Review", negation: true },
    ]);

    out
}

// ============================================================================
// SUITE 23: Model Selection, Penalized, Bayesian MCMC, Imputation & ML (ALL 15)
// ============================================================================
fn suite_23_ml_bayes_impute() {
    let out = [];
    let s = "23_ml_bayes_impute";

    // Clean regression dataset (n=24): y = 2 + 3*x1 - 1.5*x2 + tiny noise
    let tml = new_table("ML_Reg");
    let x1 = []; let x2 = []; let x3 = []; let y = []; let cls = [];
    for i in 0..24 {
        let a = (i - 12).to_float() * 0.5;
        let b = ((i * 7) % 11 - 5).to_float() * 0.4;
        let c = ((i * 5) % 9 - 4).to_float() * 0.3;
        let noise = ((i % 3) - 1).to_float() * 0.05;
        let yv = 2.0 + 3.0 * a - 1.5 * b + noise;
        x1.push(a); x2.push(b); x3.push(c); y.push(yv);
        cls.push(if yv >= 2.0 { "High" } else { "Low" });
    }
    tml.add_column("x1", x1); tml.add_column("x2", x2); tml.add_column("x3", x3);
    tml.add_column("y", y); tml.add_column("cls", cls);

    out += run_report_try(s, "stepwise_aic", tml, "stepwise", [
        #{ response: "y", predictors: ["x1","x2","x3"], direction: "forward", criterion: "aic" },
    ]);
    out += run_report_try(s, "penalized_ridge", tml, "penalized-regression", [
        #{ response: "y", predictors: ["x1","x2","x3"], alpha: 0.0, folds: 4, seed: 1 },
    ]);
    out += run_report_try(s, "penalized_lasso", tml, "penalized-regression", [
        #{ response: "y", predictors: ["x1","x2","x3"], alpha: 1.0, folds: 4, seed: 1 },
    ]);
    out += run_report_try(s, "pls_simpls", tml, "partial-least-squares", [
        #{ response: "y", predictors: ["x1","x2","x3"], factors: 3, algorithm: "simpls", scale: true },
    ]);
    out += run_report_try(s, "bayesian_linear_model", tml, "bayesian-linear-model", [
        #{ response: "y", predictors: ["x1","x2","x3"], draws: 500, seed: 1 },
    ]);
    out += run_report_try(s, "bayesian_model_hmc", tml, "bayesian-model", [
        #{ response: "y", predictors: ["x1","x2"], family: "normal", chains: 2, warmup: 200, draws: 200, seed: 1 },
    ]);

    // Predictive ML models (fast compact settings)
    out += run_report_try(s, "decision_tree", tml, "decision-tree", [
        #{ response: "y", predictors: ["x1","x2","x3"], max_depth: 4, pruning: "none" },
    ]);
    out += run_report_try(s, "random_forest", tml, "random-forest", [
        #{ response: "y", predictors: ["x1","x2","x3"], trees: 25, seed: 1 },
    ]);
    out += run_report_try(s, "boosted_trees", tml, "boosted-trees", [
        #{ response: "y", predictors: ["x1","x2","x3"], rounds: 25, learning_rate: 0.1, max_depth: 3, seed: 1 },
    ]);
    out += run_report_try(s, "neural_network", tml, "neural-network", [
        #{ response: "y", predictors: ["x1","x2"], hidden: [3], activation: "tanh", penalty: 0.01, starts: 2, max_iter: 200, seed: 1 },
    ]);
    out += run_report_try(s, "gaussian_process", tml, "gaussian-process", [
        #{ response: "y", predictors: ["x1","x2"], kernel: "matern52", starts: 2, seed: 1 },
    ]);
    out += run_report_try(s, "svm_linear", tml, "support-vector-machine", [
        #{ response: "y", predictors: ["x1","x2"], kernel: "linear", cost: 1.0, seed: 1 },
    ]);
    // MARS / adaptive-splines on exact hinge y = max(0, x - 5)
    let tmars = new_table("MARS_Hinge");
    let mx = []; let my = [];
    for i in 0..21 { let xv = i.to_float() * 0.5; mx.push(xv); my.push(if xv > 5.0 { 2.0 * (xv - 5.0) } else { 0.0 }); }
    tmars.add_column("x", mx); tmars.add_column("y", my);
    out += run_report_try(s, "adaptive_splines_mars", tmars, "adaptive-splines", [
        #{ response: "y", predictors: ["x"], degree: 1 },
    ]);

    // Model comparison (compare two prediction columns) & Model search (2 fast models)
    let tmcmp = new_table("ModelComp");
    tmcmp.add_column("y", y);
    tmcmp.add_column("p_good", y.map(|v| v + 0.01));
    tmcmp.add_column("p_bad",  y.map(|v| v + 2.5));
    out += run_report_try(s, "model_comparison", tmcmp, "model-comparison", [
        #{ response: "y", models: ["p_good", "p_bad"] },
    ]);
    out += run_report_try(s, "model_search", tml, "model-search", [
        #{ response: "y", predictors: ["x1","x2"], models: ["decision-tree", "partial-least-squares"], validation: #{ method: "k-fold", folds: 3, seed: 1 }, seed: 1 },
    ]);

    // Imputation (normal-em)
    let timp = new_table("Impute");
    timp.add_column("a", [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0, (), 10.0]);
    timp.add_column("b", [2.1,3.9,6.0,8.1,(),12.0,14.1,15.9,18.0,20.0]);
    out += run_report_try(s, "imputation_em", timp, "imputation", [
        #{ columns: ["a","b"], method: "normal-em" },
    ]);

    out
}

// ============================================================================
// SUITE 24: DOE & Response Optimization (ALL 8 remaining + 3 generators)
// ============================================================================
fn suite_24_doe() {
    let out = [];
    let s = "24_doe";

    // 24a. Response Surface: exact y = 10 - (x1 - 1)^2 - 2*(x2 + 0.5)^2 (CCD, 11 runs)
    let trsm = new_table("RSM_Exact");
    let rx1 = [-1.0,1.0,-1.0,1.0, -1.5,1.5,0.0,0.0, 0.0,0.0,0.0];
    let rx2 = [-1.0,-1.0,1.0,1.0, 0.0,0.0,-1.5,1.5, 0.0,0.0,0.0];
    let ry = [];
    for i in 0..rx1.len() {
        let a = rx1[i] - 1.0; let b = rx2[i] + 0.5;
        ry.push(10.0 - a*a - 2.0*b*b);
    }
    trsm.add_column("x1", rx1); trsm.add_column("x2", rx2); trsm.add_column("y", ry);
    trsm.add_column("y2", rx1.map(|v| 5.0 + 2.0 * v));
    out += run_report_try(s, "response_surface", trsm, "response-surface", [
        #{ response: "y", factors: ["x1","x2"] },
    ]);
    out += run_report_try(s, "several_responses", trsm, "several-responses", [
        #{ responses: ["y","y2"], predictors: ["x1","x2"], model: "quadratic" },
    ]);
    out += run_report_try(s, "declared_design", trsm, "declared-design", [
        #{ factors: ["x1","x2"], responses: ["y"] },
    ]);
    out += run_report_try(s, "design_evaluation", trsm, "design-evaluation", [
        #{ factors: ["x1","x2"], model: "quadratic" },
    ]);
    out += run_report_try(s, "sequential_opt", trsm, "sequential-optimization", [
        #{ responses: ["y"], factors: ["x1","x2"], batch: 2, candidates: 150, starts: 2, seed: 1 },
    ]);

    // 24b. Mixture Model: exact Scheffe quadratic y = 10*x1 + 20*x2 + 30*x3 + 12*x1*x2
    let tmix = new_table("Mixture_Exact");
    let m1 = [1.0,0.0,0.0, 0.5,0.5,0.0, 1.0/3.0, 0.6,0.2,0.2];
    let m2 = [0.0,1.0,0.0, 0.5,0.0,0.5, 1.0/3.0, 0.2,0.6,0.2];
    let m3 = [0.0,0.0,1.0, 0.0,0.5,0.5, 1.0/3.0, 0.2,0.2,0.6];
    let my = [];
    for i in 0..m1.len() { my.push(10.0*m1[i] + 20.0*m2[i] + 30.0*m3[i] + 12.0*m1[i]*m2[i]); }
    tmix.add_column("x1", m1); tmix.add_column("x2", m2); tmix.add_column("x3", m3); tmix.add_column("y", my);
    out += run_report_try(s, "mixture_model_quad", tmix, "mixture-model", [
        #{ response: "y", components: ["x1","x2","x3"], model: "quadratic" },
    ]);

    // 24c. Exact 2^3 Factorial (effects: A=4, B=-6, C=2, AB=3 -> half-effects 2, -3, 1, 1.5)
    let tfac = new_table("Factorial_2_3");
    let fa = [-1.0,1.0,-1.0,1.0,-1.0,1.0,-1.0,1.0];
    let fb = [-1.0,-1.0,1.0,1.0,-1.0,-1.0,1.0,1.0];
    let fc = [-1.0,-1.0,-1.0,-1.0,1.0,1.0,1.0,1.0];
    let fy = [];
    for i in 0..8 { fy.push(20.0 + 2.0*fa[i] - 3.0*fb[i] + 1.0*fc[i] + 1.5*fa[i]*fb[i]); }
    tfac.add_column("A", fa); tfac.add_column("B", fb); tfac.add_column("C", fc); tfac.add_column("Y", fy);
    out += run_report_try(s, "factorial_analysis", tfac, "factorial-analysis", [
        #{ factors: ["A","B","C"], response: "Y", terms: "all" },
    ]);

    // 24d. Taguchi Signal-to-Noise (larger-is-better: row 0 = [10, 12, 11] -> S/N = 20.755672)
    let tsn = new_table("Taguchi_SN");
    tsn.add_column("F1", [-1.0,-1.0,1.0,1.0]);
    tsn.add_column("F2", [-1.0,1.0,-1.0,1.0]);
    tsn.add_column("R1", [10.0, 15.0, 12.0, 18.0]);
    tsn.add_column("R2", [12.0, 16.0, 13.0, 19.0]);
    tsn.add_column("R3", [11.0, 14.0, 11.0, 20.0]);
    out += run_report_try(s, "signal_to_noise", tsn, "signal-to-noise", [
        #{ factors: ["F1","F2"], responses: ["R1","R2","R3"], ratio: "larger" },
    ]);

    // 24e. DOE Design Generators (direct functions)
    try {
        let dsd = definitive_screening_design(#{ factors: 4, center_runs: 1, seed: 1 });
        out.push(check_num(s, "gen_dsd_rows", "rows", dsd.rows(), 13.0, 1e-12)); // Jones-Nachtsheim m=6 conference matrix -> 2*6+1=13!
        let scr = screening_design(#{ factors: [#{ name: "A", low: -1.0, high: 1.0 }, #{ name: "B", low: -1.0, high: 1.0 }, #{ name: "C", low: -1.0, high: 1.0 }], runs: 8, seed: 1 });
        out.push(check_num(s, "gen_scr_rows", "rows", scr.rows(), 8.0, 1e-12));
        let spd = split_plot_design(#{ factors: [#{ name: "Temp", low: 100.0, high: 200.0, changes: "hard" }, #{ name: "Time", low: 1.0, high: 5.0, changes: "easy" }], runs: 12, whole_plots: 4, seed: 1 });
        out.push(check_num(s, "gen_spd_rows", "rows", spd.rows(), 12.0, 1e-12));
    } catch (e) {
        out.push(rec(s, "doe_generators", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    out
}

// ============================================================================
// SUITE 25: Resampling, Time Series Ext, Signals, Images + ALL 20 Direct Fns
// ============================================================================
fn suite_25_resampling_signals_images() {
    let out = [];
    let s = "25_resamp_sig_img";

    // --- PART A: ALL 20 remaining direct statistical & signal functions ---
    try {
        // 1. up_down_runs_test: [1,3,5,2,1,4,6,3] -> signs +,+, -,-, +,+, - -> 4 runs!
        let ud = up_down_runs_test([1.0, 3.0, 5.0, 2.0, 1.0, 4.0, 6.0, 3.0], #{ alternative: "two-sided" });
        out.push(check_num(s, "fn_up_down_runs", "runs", ud.runs, 4.0, 1e-12));

        // 2. q_values: exact pi0 = 1.0, q[0] = 0.008
        let qv = q_values([0.001, 0.01, 0.04, 0.20, 0.60, 0.80, 0.90, 0.95], #{ lambda: 0.5 });
        out.push(check_num(s, "fn_q_values_pi0", "pi0", qv.pi0, 1.0, 1e-12));
        out.push(check_num(s, "fn_q_values_0",   "q0",  qv.q_values[0], 0.008, 1e-12));

        // 3. random_values: seeded reproducibility
        let rv1 = random_values("normal", [0.0, 1.0], 10, 42);
        let rv2 = random_values("normal", [0.0, 1.0], 10, 42);
        out.push(check_num(s, "fn_random_repro", "diff0", abs(rv1[0] - rv2[0]), 0.0, 1e-15));

        // 4. noise_level: exact (1 / Phi^-1(0.75)) * 3.0 / sqrt(2) = 3.1450742475225915
        let nl = noise_level([0.0, 1.0, 0.0, 2.0, 0.0, 3.0, 0.0, 4.0, 0.0, 5.0]);
        out.push(check_num(s, "fn_noise_level", "sigma", nl, 3.1450742475225915, 1e-12));

        // 5. smooth (moving-average window 3 on [1,2,3,4,5] -> mid=3.0)
        let sm = smooth([1.0, 2.0, 3.0, 4.0, 5.0], #{ method: "moving-average", window: 3 });
        out.push(check_num(s, "fn_smooth_ma", "sm[2]", sm[2], 3.0, 1e-12));

        // 6. baseline (constant 5.0 + single peak -> baseline near 5.0 at flat ends)
        let bsig = [];
        for i in 0..40 {
            let d = (i - 20).to_float();
            bsig.push(5.0 + 10.0 * exp(-0.5 * d * d / 4.0));
        }
        let bl = baseline(bsig, #{ method: "arpls", lambda: 1e4 });
        out.push(check_num(s, "fn_baseline_flat", "bl[5]", bl[5], 5.0, 0.05));

        // 7. find_peaks & 8. fit_peaks on exact Gaussian peak height=5, center=10, FWHM=2
        let gx = []; let gy = [];
        for i in 0..41 {
            let xv = i.to_float() * 0.5;
            gx.push(xv);
            let u = (xv - 10.0) / 2.0;
            gy.push(5.0 * exp(-4.0 * ln(2.0) * u * u));
        }
        let pks = find_peaks(gy, #{ min_height: 1.0 });
        out.push(check_num(s, "fn_find_peaks_idx", "idx", pks[0].index, 20.0, 1e-12));
        out.push(check_num(s, "fn_find_peaks_h",   "h",   pks[0].height, 5.0, 1e-12));
        let fp = fit_peaks(gx, gy, #{ shape: "gaussian", baseline: "none", centres: [10.0], fwhm: 2.0 });
        out.push(check_num(s, "fn_fit_peaks_ctr",  "centre", fp.peaks[0].centre, 10.0, 1e-5));
        out.push(check_num(s, "fn_fit_peaks_fwhm", "fwhm",   fp.peaks[0].fwhm,   2.0,  1e-5));

        // 9. circular_convolve([1,2,3,4], [1,0,1,0]) == [4,6,4,6]
        let cc = circular_convolve([1.0, 2.0, 3.0, 4.0], [1.0, 0.0, 1.0, 0.0]);
        out.push(check_num(s, "fn_circ_conv_0", "cc[0]", cc[0], 4.0, 1e-12));
        out.push(check_num(s, "fn_circ_conv_1", "cc[1]", cc[1], 6.0, 1e-12));

        // 10. autocorrelation (max non-zero lag = lag 1 = 8/12 = 2/3) & 11. cross_correlation (lag-2 shift!)
        let ac = autocorrelation([1.0, 2.0, 3.0, 2.0, 1.0, 0.0, -1.0, 0.0], #{ scaling: "coefficient" });
        out.push(check_num(s, "fn_autocorr_lag0", "max_val", ac.max_value, 2.0 / 3.0, 1e-12));
        let ys = [0.0, 0.0, 1.0, 3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let xs = [0.0, 0.0, 0.0, 0.0, 1.0, 3.0, 1.0, 0.0, 0.0, 0.0]; // x(t) = y(t-2) -> lag_of_max = 2!
        let xc = cross_correlation(xs, ys, #{ scaling: "coefficient" });
        out.push(check_num(s, "fn_xcorr_lag", "lag_of_max", xc.lag_of_max, 2.0, 1e-12));

        // 12. spectrum, 13. welch_spectrum, 14. spectrogram on pure 4 Hz cosine (fs=32 Hz, N=64)
        let cos64 = [];
        for i in 0..64 { cos64.push(cos(2.0 * 3.141592653589793 * 4.0 * i.to_float() / 32.0)); }
        let sp = spectrum(cos64, #{ sampling_rate: 32.0, window: "rectangular" });
        let best_i = 0; let best_p = -1.0;
        for i in 0..sp.power.len() { if sp.power[i] > best_p { best_p = sp.power[i]; best_i = i; } }
        out.push(check_num(s, "fn_spectrum_peak_hz", "freq", sp.frequency[best_i], 4.0, 1e-10));
        let wsp = welch_spectrum(cos64, #{ sampling_rate: 32.0, segment_length: 32, overlap: 16 });
        let wb = 0; let wp = -1.0;
        for i in 0..wsp.power.len() { if wsp.power[i] > wp { wp = wsp.power[i]; wb = i; } }
        out.push(check_num(s, "fn_welch_peak_hz", "freq", wsp.frequency[wb], 4.0, 1e-10));
        let sgram = spectrogram(cos64, #{ sampling_rate: 32.0, segment_length: 32, overlap: 16 });
        out.push(check_num(s, "fn_spectrogram_segs", "segs", sgram.time.len(), 3.0, 1e-12));

        // 15. design_filter & 16. filter_signal (Butterworth lowpass DC gain == 1.0)
        let flt = design_filter(#{ design: "butterworth", band: "lowpass", low: 4.0, order: 4, sampling_rate: 32.0 });
        out.push(check_num(s, "fn_design_filter_dc", "gain[0]", flt.gain[0], 1.0, 1e-6));
        let ones = []; for i in 0..32 { ones.push(1.0); }
        let fout = filter_signal(ones, #{ design: "butterworth", band: "lowpass", low: 4.0, order: 2, sampling_rate: 32.0 });
        out.push(check_num(s, "fn_filter_dc_pass", "mid", fout[16], 1.0, 1e-3));

        // 17. deconvolve (delta kernel identity!)
        let dec = deconvolve([1.0, 2.0, 5.0, 2.0, 1.0], [1.0], #{ method: "wiener", noise_ratio: 1e-9 });
        out.push(check_num(s, "fn_deconvolve_id", "dec[2]", dec[2], 5.0, 1e-4));

        // 18. hilbert (envelope of pure cosine == 1.0 at interior points!)
        let h = hilbert(cos64, #{ sampling_rate: 32.0 });
        out.push(check_num(s, "fn_hilbert_env", "env[32]", h.envelope[32], 1.0, 1e-6));

        // 19. wavelet_decompose & 20. wavelet_reconstruct (exact perfect reconstruction!)
        let wd = wavelet_decompose(cos64, #{ wavelet: "db4", extension: "symmetric", levels: 3 });
        let wr = wavelet_reconstruct(wd);
        let max_werr = 0.0;
        for i in 0..64 { let d = abs(wr[i] - cos64[i]); if d > max_werr { max_werr = d; } }
        out.push(check_num(s, "fn_wavelet_perfect_rt", "max_err", max_werr, 0.0, 1e-10));
    } catch (e) {
        out.push(rec(s, "direct_p3_fns", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    // --- PART B: Resampling & Time Series Extension Analyses ---
    // Exact permutation test: [1,2,3] vs [10,11,12] -> exact two-sided p = 2/20 = 0.10!
    let tperm = new_table("PermTest");
    tperm.add_column("G", ["A","A","A", "B","B","B"]);
    tperm.add_column("Y", [1.0, 2.0, 3.0, 10.0, 11.0, 12.0]);
    out += run_report_try(s, "permutation_test_exact", tperm, "permutation-test", [
        #{ design: "two-groups", response: "Y", group: "G", statistic: "mean", alternative: "two-sided" },
    ]);
    out += run_report_try(s, "bootstrap_dist", tperm, "bootstrap", [
        #{ report: #{ analysis: "distribution", column: "Y" }, section: "Summary Statistics", columns: ["Value"], rows: ["Mean"], replicates: 200, seed: 1 },
    ]);

    // Trend model (exact y_t = 5 + 2*t) & Cross-correlation (exact lag 2)
    let ttr = new_table("TS_Trend_XCorr");
    let ty = []; let tx_in = []; let ty_out = [];
    for t in 0..16 {
        ty.push(5.0 + 2.0 * t.to_float());
        tx_in.push(sin(t.to_float() * 0.8));
        ty_out.push(if t >= 2 { sin((t - 2).to_float() * 0.8) } else { 0.0 });
    }
    ttr.add_column("y", ty); ttr.add_column("xin", tx_in); ttr.add_column("yout", ty_out);
    out += run_report_try(s, "trend_models_lin", ttr, "trend-models", [
        #{ column: "y", model: "linear", horizon: 2 },
    ]);
    out += run_report_try(s, "ts_cross_corr", ttr, "cross-correlation", [
        #{ column: "yout", input: "xin", max_lag: 5, prewhiten: "none" },
    ]);

    // --- PART C: Signal Analysis Reports (7) ---
    let tsig = new_table("Signal_64");
    let st = []; let sy = []; let sy2 = [];
    for i in 0..64 {
        let tv = i.to_float() / 32.0;
        st.push(tv);
        sy.push(cos(2.0 * 3.141592653589793 * 4.0 * tv));
        sy2.push(cos(2.0 * 3.141592653589793 * 4.0 * (tv - 2.0/32.0)));
    }
    tsig.add_column("t", st); tsig.add_column("y", sy); tsig.add_column("y2", sy2);
    out += run_report_try(s, "fourier_spectrum_rep", tsig, "fourier-spectrum", [
        #{ column: "y", x: "t", window: "rectangular", detrend: "none" },
    ]);
    out += run_report_try(s, "digital_filter_rep", tsig, "digital-filter", [
        #{ column: "y", x: "t", design: "butterworth", band: "lowpass", low: 6.0, order: 2 },
    ]);
    out += run_report_try(s, "signal_corr_rep", tsig, "signal-correlation", [
        #{ column: "y2", x: "t", operation: "cross-correlation", other: "y", max_lag: 8 },
    ]);
    out += run_report_try(s, "wavelet_analysis_rep", tsig, "wavelet-analysis", [
        #{ column: "y", x: "t", wavelet: "db4", levels: 3, denoise: true },
    ]);
    out += run_report_try(s, "signal_smoothing_rep", tsig, "signal-smoothing", [
        #{ y: "y", x: "t", method: "savitzky-golay", window: 7, order: 3 },
    ]);
    out += run_report_try(s, "curve_calculus_rep", tsig, "curve-calculus", [
        #{ x: "t", y: "y", derivative: "central", integral: "simpson" },
    ]);
    let tpk_sig = new_table("SpecPeaks");
    let px = []; let py = [];
    for i in 0..41 {
        let xv = i.to_float() * 0.5; px.push(xv);
        let u = (xv - 10.0) / 2.0; py.push(5.0 * exp(-4.0 * ln(2.0) * u * u) + 0.01 * ((i % 3) - 1).to_float());
    }
    tpk_sig.add_column("x", px); tpk_sig.add_column("y", py);
    out += run_report_try(s, "spectrum_peaks_rep", tpk_sig, "spectrum-peaks", [
        #{ x: "x", y: "y", baseline: "none", smooth_window: (), fit: #{ shape: "gaussian", baseline: "none", centres: [10.0] } },
    ]);

    // --- PART D: Image Processing Reports (3) + Visual Smoke (4) ---
    let timg = new_table("Img_8x8");
    let ix = []; let iy = []; let iv = []; let iv2 = [];
    for r in 0..8 {
        for c in 0..8 {
            ix.push(c.to_float()); iy.push(r.to_float());
            let val = cos(2.0 * 3.141592653589793 * 2.0 * c.to_float() / 8.0) + 2.0;
            iv.push(val);
            iv2.push(cos(2.0 * 3.141592653589793 * 2.0 * ((c + 1) % 8).to_float() / 8.0) + 2.0);
        }
    }
    timg.add_column("x", ix); timg.add_column("y", iy); timg.add_column("v", iv); timg.add_column("v2", iv2);
    out += run_report_try(s, "image_spectrum", timg, "image-spectrum", [
        #{ column: "v", x: "x", y: "y", window: "none", remove_mean: true },
    ]);
    out += run_report_try(s, "image_filter", timg, "image-filter", [
        #{ column: "v", x: "x", y: "y", band: "lowpass", low: 0.25, shape: "butterworth", order: 2 },
    ]);
    out += run_report_try(s, "image_restoration", timg, "image-restoration", [
        #{ column: "v", x: "x", y: "y", operation: "deblur", method: "wiener", sigma_x: 0.5, sigma_y: 0.5 },
    ]);

    // Pure visualization reports (structural smoke checks)
    out += run_report_try(s, "vis_image_plot", timg, "image-plot", [#{ x: "x", y: "y", value: "v" }]);
    out += run_report_try(s, "vis_scatter_3d", timg, "scatter-3d", [#{ x: "x", y: "y", z: "v" }]);
    out += run_report_try(s, "vis_data_surface", timg, "data-surface", [#{ x: "x", y: "y", z: "v", method: "triangulation", grid: 10 }]);
    out += run_report_try(s, "vis_graph", timg, "graph", [#{ encoding: #{ x: ["x"], y: ["v"] }, layers: [#{ kind: "points" }] }]);

    out
}

// ============================================================================
// SUITE 26: All Major Sub-Variants & Alternative Modes
// ============================================================================
fn suite_26_subvariants() {
    let out = [];
    let s = "26_subvariants";

    // 26a. Remaining Attribute Control Charts (np, c, u, laney-p, laney-u, g, t)
    let tac = new_table("Attr_Sub");
    tac.add_column("Defects", [3.0, 5.0, 2.0, 4.0, 6.0, 3.0, 4.0, 5.0, 2.0, 6.0]);
    tac.add_column("Size",    [100.0,100.0,100.0,100.0,100.0,100.0,100.0,100.0,100.0,100.0]);
    tac.add_column("Rare",    [12.0, 8.0, 15.0, 6.0, 20.0, 11.0, 9.0, 14.0, 18.0, 10.0]);
    out += run_report_try(s, "attr_chart_np",      tac, "attribute-chart", [#{ chart: "np",      count: "Defects", size: "Size" }]);
    out += run_report_try(s, "attr_chart_c",       tac, "attribute-chart", [#{ chart: "c",       count: "Defects" }]);
    out += run_report_try(s, "attr_chart_u",       tac, "attribute-chart", [#{ chart: "u",       count: "Defects", size: "Size" }]);
    out += run_report_try(s, "attr_chart_laney_p", tac, "attribute-chart", [#{ chart: "laney-p", count: "Defects", size: "Size" }]);
    out += run_report_try(s, "attr_chart_laney_u", tac, "attribute-chart", [#{ chart: "laney-u", count: "Defects", size: "Size" }]);
    out += run_report_try(s, "attr_chart_g",       tac, "attribute-chart", [#{ chart: "g",       count: "Rare" }]);
    out += run_report_try(s, "attr_chart_t",       tac, "attribute-chart", [#{ chart: "t",       count: "Rare" }]);

    // 26b. Remaining Control Charts (Xbar-S, I-MR, Moving Average, Three-way, Zone, Short-Run)
    let tcc = new_table("CC_Sub");
    tcc.add_column("x", [10.02,9.98,10.05,10.01, 10.04,10.00,9.96,10.02, 9.95,10.01,10.03,9.98, 10.06,10.02,10.01,9.99, 9.97,9.99,10.00,10.04]);
    tcc.add_column("Part", ["P1","P1","P1","P1","P1","P1","P1","P1","P1","P1", "P2","P2","P2","P2","P2","P2","P2","P2","P2","P2"]);
    out += run_report_try(s, "cc_xbar_s",     tcc, "control-chart", [#{ column: "x", chart: "mean-std-dev", subgroup_size: 4 }]);
    out += run_report_try(s, "cc_imr",        tcc, "control-chart", [#{ column: "x", chart: "individuals-moving-range", subgroup_size: 1 }]);
    out += run_report_try(s, "cc_ma",         tcc, "control-chart", [#{ column: "x", chart: "moving-average", subgroup_size: 1, span: 3 }]);
    out += run_report_try(s, "cc_three_way",  tcc, "control-chart", [#{ column: "x", chart: "three-way-range", subgroup_size: 4 }]);
    out += run_report_try(s, "cc_zone",       tcc, "control-chart", [#{ column: "x", chart: "zone", subgroup_size: 1 }]);
    out += run_report_try(s, "cc_short_run",  tcc, "control-chart", [#{ column: "x", chart: "short-run", subgroup_size: 1, part: "Part" }]);

    // 26c. Gauge Study Sub-Variants (nested & expanded REML)
    let tgn = new_table("Gauge_Nested");
    tgn.add_column("Part", ["P1","P1","P2","P2","P3","P3", "P4","P4","P5","P5","P6","P6"]);
    tgn.add_column("Op",   ["O1","O1","O1","O1","O1","O1", "O2","O2","O2","O2","O2","O2"]);
    tgn.add_column("Meas", [10.1,10.3, 15.0,15.2, 20.1,19.9, 10.4,10.6, 15.5,15.3, 20.5,20.7]);
    out += run_report_try(s, "gauge_nested", tgn, "gauge-study", [
        #{ part: "Part", operator: "Op", measurement: "Meas", design: "nested", study_multiplier: 6.0, tolerance: 30.0 },
    ]);
    let tge = new_table("Gauge_Expanded");
    tge.add_column("Part", ["P1","P1","P2","P2","P3","P3","P4","P4", "P1","P1","P2","P2","P3","P3","P4","P4"]);
    tge.add_column("Op",   ["O1","O1","O1","O1","O1","O1","O1","O1", "O2","O2","O2","O2","O2","O2","O2","O2"]);
    tge.add_column("Meas", [10.1,10.3, 15.0,15.2, 20.2,20.0, 25.1,25.3, 10.5,10.7, 15.6,15.4, 20.6,20.8, 25.5,25.7]);
    out += run_report_try(s, "gauge_expanded", tge, "gauge-study", [
        #{ part: "Part", operator: "Op", measurement: "Meas", design: "expanded", study_multiplier: 6.0, tolerance: 30.0 },
    ]);

    // 26d. GLM Sub-Variants: Gamma (log link), Binomial (probit & cloglog), Normal + Natural Spline
    let tgam = new_table("GLM_Gamma");
    tgam.add_column("x", [0.0,0.2,0.4,0.6,0.8,1.0,1.2,1.4,1.6,1.8,2.0,2.2]);
    tgam.add_column("y", [2.65,3.08,3.25,3.72,4.00,4.55,4.90,5.55,6.00,6.75,7.30,8.25]);
    out += run_report_try(s, "glm_gamma_log", tgam, "generalized-linear-model", [
        #{ response: "y", predictors: ["x"], family: "gamma", link: "log" },
    ]);
    out += run_report_try(s, "glm_normal_spline", tgam, "generalized-linear-model", [
        #{ response: "y", predictors: ["x"], family: "normal", link: "identity", splines: [#{ kind: "natural", degree: 3, knots: 2 }] },
    ]);
    let tbin = new_table("GLM_BinLinks");
    tbin.add_column("x", [-2.5,-2.1,-1.8,-1.5,-1.2,-0.9,-0.6,-0.3,-0.1,0.1,0.3,0.6,0.9,1.2,1.5,1.8,2.1,2.5,0.0,0.5]);
    tbin.add_column("y", [0,0,0,0,0,1,0,0,1,0,1,1,0,1,1,1,1,1,1,1], "nominal");
    out += run_report_try(s, "glm_probit",  tbin, "generalized-linear-model", [#{ response: "y", predictors: ["x"], family: "binomial", link: "probit" }]);
    out += run_report_try(s, "glm_cloglog", tbin, "generalized-linear-model", [#{ response: "y", predictors: ["x"], family: "binomial", link: "cloglog" }]);

    // 26e. Mixed-Model Sub-Variants: GLMM Binomial, GLMM Poisson, Ordinal Mixed, CR2 Robust SE, Heteroscedastic residual_groups
    let tglmm = new_table("GLMM_Data");
    tglmm.add_column("Clust", ["C1","C1","C1","C1","C2","C2","C2","C2","C3","C3","C3","C3","C4","C4","C4","C4","C5","C5","C5","C5"]);
    tglmm.add_column("x",     [-1.0,0.0,1.0,2.0, -1.0,0.0,1.0,2.0, -1.0,0.0,1.0,2.0, -1.0,0.0,1.0,2.0, -1.0,0.0,1.0,2.0]);
    tglmm.add_column("y_bin", [0,0,1,1, 0,1,1,1, 0,0,0,1, 0,1,1,1, 0,0,1,1], "nominal");
    tglmm.add_column("y_cnt", [1.0,2.0,5.0,11.0, 2.0,3.0,7.0,15.0, 1.0,1.0,4.0,9.0, 2.0,4.0,8.0,16.0, 1.0,2.0,6.0,12.0]);
    tglmm.add_column("y_ord", ["Low","Low","Mid","High", "Low","Mid","Mid","High", "Low","Low","Mid","Mid", "Low","Mid","High","High", "Low","Mid","Mid","High"], "ordinal");
    tglmm.add_column("y_con", [1.0,3.1,5.0,7.2, 2.1,4.0,6.2,8.1, 0.5,2.6,4.4,6.7, 2.5,4.4,6.6,8.5, 1.4,3.5,5.3,7.6]);
    tglmm.add_column("Grp2",  ["A","A","B","B","A","A","B","B","A","A","B","B","A","A","B","B","A","A","B","B"]);
    out += run_report_try(s, "glmm_binomial",   tglmm, "mixed-model", [#{ response: "y_bin", predictors: ["x"], random: [#{ group: "Clust", intercept: true, slopes: [] }], family: "binomial", quadrature_points: 5 }]);
    out += run_report_try(s, "glmm_poisson",    tglmm, "mixed-model", [#{ response: "y_cnt", predictors: ["x"], random: [#{ group: "Clust", intercept: true, slopes: [] }], family: "poisson",  quadrature_points: 5 }]);
    out += run_report_try(s, "glmm_ordinal",    tglmm, "mixed-model", [#{ response: "y_ord", predictors: ["x"], random: [#{ group: "Clust", intercept: true, slopes: [] }], family: "ordinal",  order: ["Low","Mid","High"], quadrature_points: 5 }]);
    out += run_report_try(s, "mixed_cr2_robust",tglmm, "mixed-model", [#{ response: "y_con", predictors: ["x"], random: [#{ group: "Clust", intercept: true, slopes: [] }], family: "normal", reml: true, robust: true }]);
    out += run_report_try(s, "mixed_het_resid", tglmm, "mixed-model", [#{ response: "y_con", predictors: ["x"], random: [#{ group: "Clust", intercept: true, slopes: [] }], family: "normal", reml: true, residual_groups: "Grp2" }]);

    // 26f. Life-Distributions (interval-censored & threshold) & Survival Regression (lognormal, loglogistic, exponential)
    let tint = new_table("Life_Interval");
    tint.add_column("Lo", [(),   10.0, 20.0, 20.0, 30.0, 40.0, 50.0, 60.0]);
    tint.add_column("Hi", [10.0, 20.0, 30.0, 30.0, 40.0, 50.0, (),   ()]);
    out += run_report_try(s, "life_dist_interval", tint, "life-distributions", [
        #{ layout: "intervals", start: "Lo", end: "Hi", families: ["weibull", "lognormal"], detail: "weibull" },
    ]);
    let tlt = new_table("Life_Thresh");
    tlt.add_column("t", [11.0,12.0,13.5,15.0,17.0,19.5,22.0,26.0,31.0,38.0]);
    out += run_report_try(s, "life_dist_multi_fam", tlt, "life-distributions", [
        #{ layout: "times", time: "t", families: ["exponential", "lognormal", "log-logistic", "gamma", "weibull-threshold"], detail: "weibull-threshold" },
    ]);
    let tsrv = new_table("SurvReg_Sub");
    tsrv.add_column("x", [0.0,0.0,0.0,0.0, 1.0,1.0,1.0,1.0, 2.0,2.0,2.0,2.0]);
    tsrv.add_column("t", [10.0,15.0,22.0,30.0, 6.0,9.0,13.0,18.0, 3.5,5.0,7.5,10.5]);
    out += run_report_try(s, "surv_reg_exp",     tsrv, "survival-regression", [#{ layout: "times", time: "t", predictors: ["x"], distribution: "exponential" }]);
    out += run_report_try(s, "surv_reg_lognorm", tsrv, "survival-regression", [#{ layout: "times", time: "t", predictors: ["x"], distribution: "lognormal" }]);
    out += run_report_try(s, "surv_reg_loglog",  tsrv, "survival-regression", [#{ layout: "times", time: "t", predictors: ["x"], distribution: "loglogistic" }]);

    // 26g. Embedding Sub-Variants (metric-mds, t-sne, umap)
    let temb = new_table("Emb_Sub");
    temb.add_column("X1", [1.0,1.2,0.8,1.1,0.9,1.3, 10.0,10.2,9.8,10.1,9.9,10.3]);
    temb.add_column("X2", [2.0,2.3,1.8,2.1,1.9,2.2, 12.0,12.3,11.8,12.1,11.9,12.2]);
    temb.add_column("X3", [5.0,5.2,4.9,5.1,4.8,5.3,  1.0, 1.2,0.9, 1.1, 0.8, 1.3]);
    out += run_report_try(s, "emb_metric_mds", temb, "embedding", [#{ method: "metric-mds", columns: ["X1","X2","X3"], distances: false, dimensions: 2, iterations: 60 }]);
    out += run_report_try(s, "emb_tsne",       temb, "embedding", [#{ method: "t-sne",      columns: ["X1","X2","X3"], distances: false, dimensions: 2, perplexity: 3.0, iterations: 100, seed: 1 }]);
    out += run_report_try(s, "emb_umap",       temb, "embedding", [#{ method: "umap",       columns: ["X1","X2","X3"], distances: false, dimensions: 2, neighbours: 4, iterations: 60, seed: 1 }]);

    // 26h. Compare-groups & Paired Sub-Variants (Dunnett, Hsu MCB, Games-Howell, Dunn, Fieller ratio, Paired TOST)
    let t2s = new_table("TwoSample_Fieller");
    t2s.add_column("group", ["A","A","A","A","A","A","A","A", "B","B","B","B","B","B","B","B","B","B","B","B"]);
    t2s.add_column("y", [10.0,10.5,10.5,11.0,11.2,10.8,10.4,10.6, 12.0,15.5,11.0,18.0,14.0,16.5,10.5,19.0,13.5,17.0,12.5,14.5]);
    out += run_report_try(s, "cmp_fieller", t2s, "compare-groups", [#{ layout: "stacked", response: "y", group: "group", ratio_of_means: true, level: 0.95 }]);
    let t3g = new_table("ThreeGrp_Sub");
    t3g.add_column("Group", ["A","A","A","A", "B","B","B","B","B", "C","C","C","C","C","C"]);
    t3g.add_column("Y",     [12.0,14.0,13.0,15.0, 18.0,20.0,19.0,21.0,17.0, 14.0,16.0,15.0,17.0,15.0,13.0]);
    out += run_report_try(s, "cmp_dunnett_mcb", t3g, "compare-groups", [#{ layout: "stacked", response: "Y", group: "Group", control: "A", best: "largest", method: "games-howell" }]);
    out += run_report_try(s, "cmp_dunn",        t3g, "compare-groups", [#{ layout: "stacked", response: "Y", group: "Group", method: "dunn" }]);
    let tpe = new_table("Paired_Equiv");
    tpe.add_column("Ref",  [100.0,102.0,98.0,105.0,99.0,101.0,103.0,97.0]);
    tpe.add_column("Test", [100.5,101.8,98.4,104.7,99.3,101.2,102.8,97.3]);
    out += run_report_try(s, "paired_tost_ratio", tpe, "paired", [#{ layout: "columns", columns: ["Test", "Ref"], equivalence: [0.80, 1.25], ratio_equivalence: true, level: 0.95 }]);

    // 26i. Distribution Sub-Variants (Left-censored non-detects + Tolerance/Outliers/Runs options)
    let tnd = new_table("Dist_Censored");
    tnd.add_column("Conc", [0.5, 0.5, 1.2, 1.8, 2.5, 3.1, 4.0, 5.2, 6.8, 9.0]);
    tnd.add_column("ND",   [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    out += run_report_try(s, "dist_left_censored", tnd, "distribution", [#{ column: "Conc", censor: "ND", censor_direction: "left" }]);
    out += run_report_try(s, "dist_full_options",  tnd, "distribution", [#{
        column: "Conc",
        options: #{
            tolerance: #{ proportion: 0.90, confidence: 0.95, sides: "two-sided", method: "normal" },
            outliers:  #{ method: "grubbs", side: "two-sided", alpha: 0.05 },
            runs:      #{ alternative: "two-sided" }
        }
    }]);

    // 26j. Power Sub-Variants (1-sample t, 2-sample t, 1-way ANOVA, 2-proportions, 2-rates, 2-variances, tolerance, factorial)
    out += run_report_try(s, "power_t1",        tnd, "power", [#{ design: "one-sample-t",       solve: "power", n: 20, alpha: 0.05, parameters: #{ difference: 0.5, std_dev: 1.0 } }]);
    out += run_report_try(s, "power_t2",        tnd, "power", [#{ design: "two-sample-t",       solve: "power", n: 30, alpha: 0.05, parameters: #{ difference: 0.5, std_dev: 1.0, ratio: 1.0 } }]);
    out += run_report_try(s, "power_anova",     tnd, "power", [#{ design: "one-way-anova",      solve: "power", n: 10, alpha: 0.05, parameters: #{ groups: 3, max_difference: 1.0, std_dev: 1.0 } }]);
    out += run_report_try(s, "power_two_prop",  tnd, "power", [#{ design: "two-proportions",    solve: "power", n: 100, alpha: 0.05, parameters: #{ first: 0.5, second: 0.7, ratio: 1.0 } }, #{ design: "two-proportions", solve: "power", n: 100, alpha: 0.05, parameters: #{ p1: 0.5, p2: 0.7, ratio: 1.0 } }]);
    out += run_report_try(s, "power_two_rates", tnd, "power", [#{ design: "two-rates",          solve: "power", n: 10, alpha: 0.05, parameters: #{ first: 1.0, second: 2.0, exposure: 1.0, ratio: 1.0 } }]);
    out += run_report_try(s, "power_tol_int",   tnd, "power", [#{ design: "tolerance-interval", solve: "sample-size", target: 0.90, parameters: #{ proportion: 0.90, confidence: 0.95, max_proportion: 0.95, two_sided: 1 } }]);
    out += run_report_try(s, "power_factorial", tnd, "power", [#{ design: "two-level-factorial",solve: "power", n: 2, alpha: 0.05, parameters: #{ factors: 3, fraction: 0, center_points: 0, interactions: 1, effect: 2.0, std_dev: 1.0 } }]);

    // 26k. Time Series Sub-Variants (STL, Multiplicative Decomp, Holt-Winters, Differenced & Seasonal ARIMA)
    let tsea = new_table("TS_Seasonal");
    let ys = [];
    let mult = [0.8, 1.1, 1.3, 0.8];
    // A little fixed noise: an exactly multiplicative series leaves the
    // Holt-Winters fit no residual variation, which it refuses.
    for t in 0..24 { ys.push((20.0 + 0.5 * t.to_float()) * mult[t % 4] * (1.0 + 0.01 * (1.7 * t.to_float()).sin())); }
    tsea.add_column("y", ys);
    out += run_report_try(s, "decomp_mult",  tsea, "decomposition", [#{ column: "y", period: 4, method: "classical-multiplicative" }]);
    out += run_report_try(s, "decomp_stl",   tsea, "decomposition", [#{ column: "y", period: 4, method: "stl", seasonal_window: "periodic" }]);
    out += run_report_try(s, "ets_hw_mult",  tsea, "exponential-smoothing", [#{ column: "y", period: 4, model: "holt-winters-multiplicative", horizon: 4 }]);
    out += run_report_try(s, "ets_holt_dmp", tsea, "exponential-smoothing", [#{ column: "y", model: "damped-trend", horizon: 4 }]);
    out += run_report_try(s, "arima_011",    tsea, "arima", [#{ column: "y", orders: [0, 1, 1], horizon: 2 }]);
    out += run_report_try(s, "arima_seas",   tsea, "arima", [#{ column: "y", period: 4, orders: [1, 0, 0], seasonal_orders: [1, 0, 0], constant: true, horizon: 2 }]);

    // 26l. Bayesian Sub-Variants (two-group mean, two-proportion diff+ROPE, BF paired/two-sample/correlation/contingency)
    let tbp2 = new_table("Bayes_TwoProp");
    tbp2.add_column("Grp", ["G1","G1","G1","G1","G1","G1","G1","G1","G1","G1", "G2","G2","G2","G2","G2","G2","G2","G2","G2","G2"]);
    tbp2.add_column("Ev",  ["Y","Y","Y","Y","Y","Y","Y","Y","N","N",           "Y","Y","Y","Y","N","N","N","N","N","N"]);
    out += run_report_try(s, "bayes_two_prop_diff", tbp2, "bayesian-estimation", [
        #{ parameter: "proportion", response: "Ev", group: "Grp", event: "Y", prior: "flat", contrast: "difference", rope: [-0.1, 0.1], level: 0.95 },
    ]);
    out += run_report_try(s, "bf_contingency", tbp2, "bayes-factor", [#{ test: "contingency", first: "Grp", second: "Ev", sampling: "fixed-rows" }]);
    out += run_report_try(s, "bf_two_sample",  t2s,  "bayes-factor", [#{ test: "two-sample", first: "y", second: "group" }]);
    out += run_report_try(s, "bf_paired",      tpe,  "bayes-factor", [#{ test: "paired", first: "Test", second: "Ref" }]);
    out += run_report_try(s, "bf_correlation", tpe,  "bayes-factor", [#{ test: "correlation", first: "Test", second: "Ref" }]);

    // 26m. compare_definitive_screening helper
    try {
        let cds = compare_definitive_screening(#{ factors: 4 });
        out.push(check_num(s, "fn_compare_dsd", "has_rows", if cds.rows() > 0 { 1.0 } else { 0.0 }, 1.0, 1e-12));
    } catch (e) {
        out.push(rec(s, "fn_compare_dsd", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    out
}

// ============================================================================
// SUITE 27: Data Engine, Formula Language, Table Ops, MI Pooling & Row States
// ============================================================================
fn suite_27_data_formulas_mi() {
    let out = [];
    let s = "27_data_formulas_mi";

    // 27a. Formula Columns & Prediction Formula Round-Trip
    try {
        let tf = new_table("Formulas");
        tf.add_column("x", [1.0, 2.0, 3.0, 4.0, 5.0]);
        tf.add_column("y", [4.0, 9.0, 16.0, 25.0, 36.0]);
        tf.add_column("tags", ["Web;Email", "Radio", "Web", "Email;Radio", "Web;Email;Radio"]);
        tf.set_formula("calc", "2 * x + sqrt(y)");
        tf.set_formula("pct",  "percent_of_range(\"x\")");
        tf.set_formula("hasw", "has_item(tags, \"Web\")");
        tf.set_formula("cnt",  "item_count(tags)");
        // Row 2: x=3, y=16 -> 2*3 + 4 = 10; pct(3 on 1..5) = 50.0; item_count("Web;Email;Radio") = 3
        out.push(check_num(s, "formula_arith_sqrt", "calc[2]", tf.cell(2, "calc"), 10.0, 1e-12));
        out.push(check_num(s, "formula_pct_range",  "pct[2]",  tf.cell(2, "pct"),  50.0, 1e-12));
        out.push(check_num(s, "formula_item_count", "cnt[4]",  tf.cell(4, "cnt"),   3.0, 1e-12));

        // Linear model prediction_formula vs predicted numerical agreement
        let lm = tf.analyze("linear-model", #{ response: "y", predictors: ["x"] });
        let saved = lm.save_columns(["predicted", "prediction_formula"]);
        let pcol = tf.column(saved[0]);
        let fcol = tf.column(saved[1]);
        let max_diff = 0.0;
        for i in 0..5 { let d = abs(pcol[i] - fcol[i]); if d > max_diff { max_diff = d; } }
        out.push(check_num(s, "formula_pred_roundtrip", "max_diff", max_diff, 0.0, 1e-10));
    } catch (e) {
        out.push(rec(s, "formulas_block", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    // 27b. Table Operations: sort, remove_duplicates, subset, stack/unstack, transpose, summarize, join, combine_rows, distance-matrix
    try {
        let tbase = new_table("TabOps");
        tbase.add_column("ID",  [1.0, 2.0, 3.0, 3.0]);
        tbase.add_column("Grp", ["A", "A", "B", "B"]);
        tbase.add_column("Val", [10.0, 20.0, 30.0, 30.0]);
        let td = tbase.remove_duplicates(#{ columns: ["ID", "Grp", "Val"] });
        out.push(check_num(s, "tab_remove_dups", "rows", td.rows(), 3.0, 1e-12));

        let ts = td.sorted([#{ column: "Val", descending: true }]);
        out.push(check_num(s, "tab_sort_desc", "first_val", ts.cell(0, "Val"), 30.0, 1e-12));

        let tsum = td.summarize(#{ groups: ["Grp"], columns: ["Val"], statistics: ["n", "mean", "sum"] });
        out.push(check_num(s, "tab_summarize_groups", "rows", tsum.rows(), 2.0, 1e-12));

        // Stack -> Unstack round-trip
        let twide = new_table("Wide");
        twide.add_column("Subj", ["S1", "S2"]);
        twide.add_column("M1",   [10.0, 20.0]);
        twide.add_column("M2",   [15.0, 25.0]);
        let tlong = twide.stack(#{ columns: ["M1", "M2"], label: "Metric", value: "Score" });
        out.push(check_num(s, "tab_stack_rows", "rows", tlong.rows(), 4.0, 1e-12));
        let tback = tlong.unstack(#{ label: "Metric", values: ["Score"], ids: ["Subj"] });
        out.push(check_num(s, "tab_unstack_rows", "rows", tback.rows(), 2.0, 1e-12));

        // Join (inner) & Combine rows
        let tright = new_table("Right");
        tright.add_column("ID", [1.0, 3.0]);
        tright.add_column("Bonus", [100.0, 300.0]);
        let tj = td.join(tright, #{ keys: ["ID"], kind: "inner" });
        out.push(check_num(s, "tab_join_inner", "rows", tj.rows(), 2.0, 1e-12));
        let tc = td.combine_rows([td]);
        out.push(check_num(s, "tab_combine_rows", "rows", tc.rows(), 6.0, 1e-12));

        // Distance matrix: (0,0) to (3,4) -> Euclidean = 5.0, Manhattan = 7.0!
        let tpt = new_table("Points");
        tpt.add_column("Name", ["P0", "P1"]);
        tpt.add_column("x", [0.0, 3.0]);
        tpt.add_column("y", [0.0, 4.0]);
        let dm_euc = tpt.derive(#{ operation: "distance-matrix", columns: ["x","y"], metric: "euclidean", label: "Name" });
        let dm_man = tpt.derive(#{ operation: "distance-matrix", columns: ["x","y"], metric: "manhattan", label: "Name" });
        out.push(check_num(s, "tab_dist_euclid",    "d(P0,P1)", dm_euc.cell(0, "P1"), 5.0, 1e-12));
        out.push(check_num(s, "tab_dist_manhattan", "d(P0,P1)", dm_man.cell(0, "P1"), 7.0, 1e-12));
    } catch (e) {
        out.push(rec(s, "table_ops_block", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    // 27c. Row Exclusion, Named Subsets & Per-Report Row Filter
    try {
        let tex = new_table("RowStates");
        tex.add_column("x",   [1.0, 2.0, 3.0, 4.0, 5.0, 1000.0]);
        tex.add_column("Grp", ["Keep","Keep","Keep","Keep","Keep","Drop"]);
        // Exclude row 5 (1000.0) -> exact mean = 3.0, SD = sqrt(2.5) = 1.58114!
        tex.exclude_rows([5]);
        let d_ex = tex.analyze("distribution", #{ column: "x" });
        out.push(check_num(s, "row_exclude_mean", "mean", d_ex.value("Summary Statistics", "Mean"), 3.0, 1e-5));
        tex.include_all();
        // Per-report row_filter keeps only "Keep" -> exact mean = 3.0!
        let d_rf = tex.analyze("distribution", #{ column: "x", row_filter: [#{ column: "Grp", levels: ["Keep"] }] });
        out.push(check_num(s, "row_filter_mean", "mean", d_rf.value("Summary Statistics", "Mean"), 3.0, 1e-5));
    } catch (e) {
        out.push(rec(s, "row_states_block", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    // 27d. Multiple Imputation + Rubin's Rules Pooled Linear Model
    try {
        let tmi = new_table("MI_Data");
        tmi.add_column("x", [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0, 11.0,12.0,13.0,14.0,15.0]);
        tmi.add_column("y", [3.1,4.9,7.0,9.1,(),13.0,15.1,16.9,19.0,(), 23.1,24.9,27.0,29.1,31.0]);
        let stacked = tmi.multiple_imputation(#{ columns: ["x","y"], engine: "chained-equations", imputations: 5, iterations: 5, seed: 1 });
        out.push(check_num(s, "mi_stacked_rows", "rows", stacked.rows(), 90.0, 1e-12)); // (1 original + 5 imp) * 15 = 90
        out += run_report_try(s, "mi_pooled_lm", stacked, "linear-model", [
            #{ response: "y", predictors: ["x"], pool_imputations: "Imputation" },
        ]);
    } catch (e) {
        out.push(rec(s, "mi_rubin_block", "DIRECT", 0, "error", "error", `${e}`, "", "ERROR"));
    }

    out
}

// ============================================================================
// MAIN RUNNER — ALL 27 SUITES (Phases 1 + 2 + 3 + Sub-Variants + Data Engine)
// ============================================================================
let t0 = timestamp();
let all_rows = [];

// Phase 1 (Suites 1–11)
all_rows += suite_distributions();
all_rows += suite_descriptive();
all_rows += suite_hypothesis_tests();
all_rows += suite_linear_models();
all_rows += suite_glms();
all_rows += suite_categorical();
all_rows += suite_direct_functions();
all_rows += suite_multivariate();
all_rows += suite_survival();
all_rows += suite_quality_and_power();
all_rows += suite_signal_numerical();

// Phase 2 (Suites 12–18)
all_rows += suite_phase2_distributions();
all_rows += suite_phase2_mixed();
all_rows += suite_phase2_nonlinear();
all_rows += suite_phase2_ordinal_nominal();
all_rows += suite_phase2_timeseries();
all_rows += suite_phase2_bayesian();
all_rows += suite_phase2_adversarial();

// Phase 3 (Suites 19–25)
all_rows += suite_19_biostat_core();
all_rows += suite_20_quality_msa();
all_rows += suite_21_reliability();
all_rows += suite_22_multivariate_text();
all_rows += suite_23_ml_bayes_impute();
all_rows += suite_24_doe();
all_rows += suite_25_resampling_signals_images();

// Phase 4 (Suites 26–27: All Sub-Variants + Data/Formulas/MI Pooling)
all_rows += suite_26_subvariants();
all_rows += suite_27_data_formulas_mi();

let suites = []; let test_ids = []; let sections = []; let row_idxs = [];
let row_labels = []; let col_labels = []; let actuals = []; let expecteds = []; let statuses = [];

let n_direct_pass = 0; let n_direct_fail = 0;
let n_status_ok = 0; let n_adv_pass = 0;
let n_err = 0; let n_cap = 0;

for r in all_rows {
    suites.push(r.suite); test_ids.push(r.test_id); sections.push(r.section);
    row_idxs.push(r.row_idx); row_labels.push(r.row_label); col_labels.push(r.col_label);
    actuals.push(r.actual); expecteds.push(r.expected); statuses.push(r.status);

    if r.section == "DIRECT" && r.status == "PASS" { n_direct_pass += 1; }
    else if r.section == "DIRECT" && r.status == "FAIL" { n_direct_fail += 1; }
    else if r.section == "STATUS" && r.status == "PASS" { n_status_ok += 1; }
    else if r.section == "ADVERSARIAL" && r.status == "PASS" { n_adv_pass += 1; }
    else if r.status == "CAPTURED" { n_cap += 1; }
    else { n_err += 1; }
}

let out_tbl = new_table("AnovaCraft_Full_Validation");
out_tbl.add_column("suite", suites);
out_tbl.add_column("test_id", test_ids);
out_tbl.add_column("section", sections);
out_tbl.add_column("row_idx", row_idxs);
out_tbl.add_column("row_label", row_labels);
out_tbl.add_column("col_label", col_labels);
out_tbl.add_column("actual", actuals);
out_tbl.add_column("expected", expecteds);
out_tbl.add_column("status", statuses);
out_tbl.show();

let elapsed_ms = (t0.elapsed * 1000.0).to_int();
print("==========================================================");
print(`AnovaCraft FULL Validation (Suites 1-27) finished in ${elapsed_ms} ms`);
print(`Total rows captured       : ${all_rows.len()}`);
print(`Direct fn checks PASS     : ${n_direct_pass}`);
print(`Direct fn checks FAIL     : ${n_direct_fail}`);
print(`Report analyses OK        : ${n_status_ok}`);
print(`Adversarial edge cases OK : ${n_adv_pass}`);
print(`Report cells captured     : ${n_cap}`);
print(`Errors                    : ${n_err}`);
print("==========================================================");

if n_direct_fail > 0 || n_err > 0 {
    print("--- FAILURES & ERRORS ---");
    for r in all_rows {
        if r.status != "PASS" && r.status != "CAPTURED" {
            print(`[${r.status}] ${r.suite} / ${r.test_id} / ${r.section} / ${r.row_label}.${r.col_label}: actual=${r.actual}, expected=${r.expected}`);
        }
    }
}

// A path given on the command line (anovacraft-run script.rhai <path>) is
// where the results go, and a failed save there stops the run with an error,
// so a caller never audits an older file. Without one (run inside the app)
// the results are saved next to this script when the app may write there.
if args.len() > 0 {
    out_tbl.save(args[0]);
    print(`Saved ${args[0]}`);
} else {
    try {
        out_tbl.save("AnovaCraft_Full_Validation.csv");
        print("Saved AnovaCraft_Full_Validation.csv next to this script!");
    } catch (e) {
        print(`Could not save the results (${e}); the App Store/TestFlight build may not write next to the script.`);
        print("Next step: select the AnovaCraft_Full_Validation tab -> File > Save As... -> blackbox-validation/AnovaCraft_Full_Validation.csv");
    }
}
