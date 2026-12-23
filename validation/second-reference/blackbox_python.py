#!/usr/bin/env python3
"""Second reference for the black-box oracles, computed with established Python
libraries (SciPy, statsmodels, scikit-learn, lifelines) and mpmath at 50 digits.

The black-box oracles (blackbox-validation/build_oracle*.py) are hand-written
standard-library solvers. This script recomputes the same quantities on the same
data with library implementations, so that a bug in one oracle cannot hide a bug
in the engine. The data are read from the oracle scripts' own variables (they are
the inputs, not the method); every number here comes from a different
implementation of the method.

Writes validation/second-reference/blackbox_python.json:

    {"tools": {...versions...},
     "values": {"<oracle file>": {"<section>": {"<key>": {"value": v, "via": "..."}}}}}

where <oracle file> is reference_oracle, reference_oracle_complete,
reference_oracle_p3, or "direct" for the expected values written into
anovacraft_validate_all.rhai (keyed by test id). A key may carry two entries,
"<key>" (SciPy or statsmodels) and "<key>@mpmath" (50-digit mpmath).

Usage:  python3 validation/second-reference/blackbox_python.py
Needs:  pip install scipy statsmodels scikit-learn mpmath lifelines pandas
"""
import contextlib
import io
import itertools
import json
import math
import os
import sys
import tempfile
import types
import warnings
from pathlib import Path

import mpmath as mp
import numpy as np
import pandas as pd
import scipy
import scipy.integrate as si
import scipy.optimize as so
import scipy.spatial.distance as ssd
import scipy.stats as st
import sklearn
import statsmodels
import statsmodels.api as sm
import statsmodels.formula.api as smf
from statsmodels.miscmodels.ordinal_model import OrderedModel
from statsmodels.stats.multitest import multipletests
from statsmodels.stats.power import NormalIndPower, TTestPower
from statsmodels.stats.proportion import proportion_confint

warnings.filterwarnings("ignore")
HERE = Path(__file__).resolve().parent
BB = HERE.parent.parent / "blackbox-validation"
mp.mp.dps = 50

OUT = {}


def put(file, section, key, value, via, needed=None):
    if isinstance(value, (np.ndarray, list, tuple)):
        value = [float(v) for v in value]
    elif isinstance(value, mp.mpf):
        value = float(value)
    else:
        value = float(value)
    entry = {"value": value, "via": via}
    if needed is not None:
        entry["needed"] = needed  # agreement this source can show (its own stopping tolerance)
    OUT.setdefault(file, {}).setdefault(section, {})[key] = entry


def oracle_namespace(script):
    """Run an oracle script with its output redirected to a scratch folder and
    return its variables (the data it was given)."""
    src = (BB / script).read_text()
    with tempfile.TemporaryDirectory() as tmp:
        ns = {"__file__": str(Path(tmp) / script), "__name__": "oracle"}
        with contextlib.redirect_stdout(io.StringIO()):
            exec(compile(src, script, "exec"), ns)
    if script == "build_oracle.py":
        # The other oracle scripts import helpers from build_oracle; give them this
        # namespace so the import does not re-run it (which would rewrite its JSON).
        mod = types.ModuleType("build_oracle")
        mod.__dict__.update(ns)
        sys.modules["build_oracle"] = mod
    return ns


def first_assignment(script, name):
    """The literal first assigned to `name` in an oracle script (for names the
    script later reuses as scratch variables)."""
    import ast
    for node in ast.parse((BB / script).read_text()).body:
        if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id == name for t in node.targets):
            return ast.literal_eval(node.value)
    raise KeyError(name)


A = oracle_namespace("build_oracle.py")
NC = oracle_namespace("build_oracle_complete.py")
P = oracle_namespace("build_oracle_p3.py")
O1, OC, O3 = "reference_oracle", "reference_oracle_complete", "reference_oracle_p3"
MPM = "mpmath 50 digits"


def f(v):
    return mp.mpf(float(v))


# ---------------------------------------------------------------------------
# Distributions: SciPy and mpmath
# ---------------------------------------------------------------------------
def mp_t_cdf(x, df):
    x, df = f(x), f(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + x * x), regularized=True) / 2
    return 1 - tail if x >= 0 else tail


def mp_t_pdf(x, df):
    x, df = f(x), f(df)
    return mp.gamma((df + 1) / 2) / (mp.sqrt(df * mp.pi) * mp.gamma(df / 2)) * (1 + x * x / df) ** (-(df + 1) / 2)


def mp_chi2_cdf(x, k):
    return mp.gammainc(f(k) / 2, 0, f(x) / 2, regularized=True)


def mp_f_cdf(x, d1, d2):
    x, d1, d2 = f(x), f(d1), f(d2)
    return mp.betainc(d1 / 2, d2 / 2, 0, d1 * x / (d1 * x + d2), regularized=True)


def mp_quantile(cdf, p, guess):
    p = f(p)
    return mp.findroot(lambda x: cdf(x) - p, mp.mpf(guess), tol=mp.mpf(10) ** -80, verify=False)


def mp_norm_q(p, mu=0, s=1):
    return f(mu) + f(s) * mp.sqrt(2) * mp.erfinv(2 * f(p) - 1)


def mp_nct_cdf(t, df, ncp):
    t, df, ncp = f(t), f(df), f(ncp)
    if t == 0:
        return mp.ncdf(-ncp)
    dens = lambda u: u ** (df / 2 - 1) * mp.exp(-u / 2) / (2 ** (df / 2) * mp.gamma(df / 2))
    return mp.quad(lambda u: mp.ncdf(t * mp.sqrt(u / df) - ncp) * dens(u), [0, df, 4 * df, mp.inf])


def mp_ncchi2_cdf(x, k, lam):
    x, k, lam = f(x), f(k), f(lam)
    total, j = mp.mpf(0), 0
    while True:
        w = mp.exp(-lam / 2) * (lam / 2) ** j / mp.factorial(j)
        total += w * mp.gammainc(k / 2 + j, 0, x / 2, regularized=True)
        if j > lam and w < mp.mpf(10) ** -45:
            return total
        j += 1


def mp_ncf_cdf(x, d1, d2, lam):
    x, d1, d2, lam = f(x), f(d1), f(d2), f(lam)
    z = d1 * x / (d1 * x + d2)
    total, j = mp.mpf(0), 0
    while True:
        w = mp.exp(-lam / 2) * (lam / 2) ** j / mp.factorial(j)
        total += w * mp.betainc(d1 / 2 + j, d2 / 2, 0, z, regularized=True)
        if j > lam and w < mp.mpf(10) ** -45:
            return total
        j += 1


def mp_srange_cdf(q, k, df):
    """Studentized range CDF by double quadrature (Hartley's integral) at 25 digits."""
    with mp.workdps(25):
        q, k, df = f(q), f(k), f(df)

        def inner(s):
            return k * mp.quad(lambda z: mp.npdf(z) * (mp.ncdf(z) - mp.ncdf(z - q * s)) ** (k - 1), [-mp.inf, 0, mp.inf])

        # density of s = chi_df / sqrt(df)
        c = df ** (df / 2) / (mp.gamma(df / 2) * 2 ** (df / 2 - 1))
        dens = lambda s: c * s ** (df - 1) * mp.exp(-df * s * s / 2)
        return +mp.quad(lambda s: dens(s) * inner(s), [0, 1, 2, mp.inf])


DIST = {
    # key: (scipy value, mpmath value)
    "normal_0_1_pdf_0": (st.norm.pdf(0), lambda: mp.npdf(0)),
    "normal_0_1_pdf_1.96": (st.norm.pdf(1.96), lambda: mp.npdf(f(1.96))),
    "normal_0_1_cdf_1.96": (st.norm.cdf(1.96), lambda: mp.ncdf(f(1.96))),
    "normal_0_1_cdf_-6": (st.norm.cdf(-6), lambda: mp.ncdf(-6)),
    "normal_0_1_q_0.975": (st.norm.ppf(0.975), lambda: mp_norm_q(0.975)),
    "normal_0_1_q_1e-12": (st.norm.ppf(1e-12), lambda: mp_norm_q(1e-12)),
    "normal_100_15_cdf_130": (st.norm.cdf(130, 100, 15), lambda: mp.ncdf(130, 100, 15)),
    "normal_100_15_q_0.975": (st.norm.ppf(0.975, 100, 15), lambda: mp_norm_q(0.975, 100, 15)),
    "t_1_pdf_2": (st.t.pdf(2, 1), lambda: mp_t_pdf(2, 1)),
    "t_1_cdf_1": (st.t.cdf(1, 1), lambda: mp_t_cdf(1, 1)),
    "t_1_q_1e-12": (st.t.ppf(1e-12, 1), lambda: mp_quantile(lambda x: mp_t_cdf(x, 1), 1e-12, st.t.ppf(1e-12, 1))),
    "t_2_cdf_2": (st.t.cdf(2, 2), lambda: mp_t_cdf(2, 2)),
    "t_2_q_0.975": (st.t.ppf(0.975, 2), lambda: mp_quantile(lambda x: mp_t_cdf(x, 2), 0.975, 4.3)),
    "t_10_pdf_1.5": (st.t.pdf(1.5, 10), lambda: mp_t_pdf(1.5, 10)),
    "t_10_cdf_2.228138851986274": (st.t.cdf(2.228138851986274, 10), lambda: mp_t_cdf(2.228138851986274, 10)),
    "t_10_q_0.975": (st.t.ppf(0.975, 10), lambda: mp_quantile(lambda x: mp_t_cdf(x, 10), 0.975, 2.2)),
    "chi2_1_q_0.95": (st.chi2.ppf(0.95, 1), lambda: mp_quantile(lambda x: mp_chi2_cdf(x, 1), 0.95, 3.8)),
    "chi2_2_cdf_4": (st.chi2.cdf(4, 2), lambda: mp_chi2_cdf(4, 2)),
    "chi2_2_q_0.95": (st.chi2.ppf(0.95, 2), lambda: mp_quantile(lambda x: mp_chi2_cdf(x, 2), 0.95, 6)),
    "chi2_10_q_0.95": (st.chi2.ppf(0.95, 10), lambda: mp_quantile(lambda x: mp_chi2_cdf(x, 10), 0.95, 18)),
    "f_2_2_cdf_3": (st.f.cdf(3, 2, 2), lambda: mp_f_cdf(3, 2, 2)),
    "f_2_2_q_0.95": (st.f.ppf(0.95, 2, 2), lambda: mp_quantile(lambda x: mp_f_cdf(x, 2, 2), 0.95, 19)),
    "f_4_12_cdf_3.2591667269012454": (st.f.cdf(3.2591667269012454, 4, 12), lambda: mp_f_cdf(3.2591667269012454, 4, 12)),
    "f_4_12_q_0.95": (st.f.ppf(0.95, 4, 12), lambda: mp_quantile(lambda x: mp_f_cdf(x, 4, 12), 0.95, 3.26)),
    "weibull_2_10_cdf_5": (st.weibull_min.cdf(5, 2, scale=10), lambda: 1 - mp.exp(-(mp.mpf(5) / 10) ** 2)),
    "weibull_2_10_q_0.5": (st.weibull_min.ppf(0.5, 2, scale=10), lambda: 10 * mp.sqrt(mp.log(2))),
    "beta_2_3_pdf_0.4": (st.beta.pdf(0.4, 2, 3), lambda: f(0.4) * (1 - f(0.4)) ** 2 / mp.beta(2, 3)),
    "beta_2_3_cdf_0.4": (st.beta.cdf(0.4, 2, 3), lambda: mp.betainc(2, 3, 0, f(0.4), regularized=True)),
    "lognormal_1_0.5_cdf_3": (st.lognorm.cdf(3, 0.5, scale=math.e), lambda: mp.ncdf((mp.log(3) - 1) / f(0.5))),
    "lognormal_1_0.5_q_0.5": (st.lognorm.ppf(0.5, 0.5, scale=math.e), lambda: mp.e),
    "logistic_2_3_cdf_5": (st.logistic.cdf(5, 2, 3), lambda: 1 / (1 + mp.exp(-1))),
    "binom_10_0.3_pmf_3": (st.binom.pmf(3, 10, 0.3), lambda: mp.binomial(10, 3) * f(0.3) ** 3 * f(0.7) ** 7),
    "binom_10_0.3_cdf_3": (st.binom.cdf(3, 10, 0.3), lambda: mp.fsum(mp.binomial(10, k) * f(0.3) ** k * (1 - f(0.3)) ** (10 - k) for k in range(4))),
    "pois_4.5_pmf_4": (st.poisson.pmf(4, 4.5), lambda: mp.exp(-f(4.5)) * f(4.5) ** 4 / 24),
    "pois_4.5_cdf_4": (st.poisson.cdf(4, 4.5), lambda: mp.gammainc(5, f(4.5), mp.inf, regularized=True)),
    "hyper_20_7_5_pmf_2": (st.hypergeom.pmf(2, 20, 7, 5), lambda: mp.binomial(7, 2) * mp.binomial(13, 3) / mp.binomial(20, 5)),
    "hyper_20_7_5_cdf_2": (st.hypergeom.cdf(2, 20, 7, 5), lambda: mp.fsum(mp.binomial(7, k) * mp.binomial(13, 5 - k) for k in range(3)) / mp.binomial(20, 5)),
}
MPV = {}
for key, (sv, mv) in DIST.items():
    MPV[key] = mv()
    put(O1, "distributions", key, sv, f"SciPy {scipy.__version__} scipy.stats")
    put(O1, "distributions", key + "@mpmath", MPV[key], MPM)

PH2 = {
    "nct_10_1.5_cdf_0": (st.nct.cdf(0, 10, 1.5), lambda: mp_nct_cdf(0, 10, 1.5)),
    "nct_10_1.5_cdf_2": (st.nct.cdf(2, 10, 1.5), lambda: mp_nct_cdf(2, 10, 1.5)),
    "nct_10_0_cdf_2": (st.t.cdf(2, 10), lambda: mp_t_cdf(2, 10)),
    "ncchi2_4_5_cdf_10": (st.ncx2.cdf(10, 4, 5), lambda: mp_ncchi2_cdf(10, 4, 5)),
    "ncf_3_12_6_cdf_3": (st.ncf.cdf(3, 3, 12, 6), lambda: mp_ncf_cdf(3, 3, 12, 6)),
    "q_2_10_cdf_3": (st.studentized_range.cdf(3, 2, 10), lambda: mp_srange_cdf(3, 2, 10)),
    "q_2_10_q_0.95": (st.studentized_range.ppf(0.95, 2, 10),
                      lambda: mp.sqrt(2) * mp_quantile(lambda x: mp_t_cdf(x, 10), 0.975, 2.2)),
    "q_4_12_cdf_4.19866": (st.studentized_range.cdf(4.19866, 4, 12), lambda: mp_srange_cdf(4.19866, 4, 12)),
    "gamma_2_3_cdf_6": (st.gamma.cdf(6, 2, scale=3), lambda: mp.gammainc(2, 0, 2, regularized=True)),
    "uniform_2_10_cdf_5": (st.uniform.cdf(5, 2, 8), lambda: mp.mpf(3) / 8),
    "triangular_0_10_4_cdf_4": (st.triang.cdf(4, 0.4, 0, 10), lambda: mp.mpf(4) / 10),
}
for key, (sv, mv) in PH2.items():
    MPV[key] = mv()
    put(O1, "phase2_distributions", key, sv, f"SciPy {scipy.__version__} scipy.stats")
    put(O1, "phase2_distributions", key + "@mpmath", MPV[key], MPM)

# ---------------------------------------------------------------------------
# Descriptive statistics and quantiles
# ---------------------------------------------------------------------------
methods = {1: "inverted_cdf", 2: "averaged_inverted_cdf", 3: "closest_observation", 4: "interpolated_inverted_cdf",
           5: "hazen", 6: "weibull", 7: "linear", 8: "median_unbiased", 9: "normal_unbiased"}
xq = np.array(A["x_q"])
for t, m in methods.items():
    for p, k in [(0.25, "q25"), (0.5, "q50"), (0.75, "q75")]:
        put(O1, "quantiles", f"type_{t}.{k}", np.quantile(xq, p, method=m), f"NumPy {np.__version__} quantile method={m}")

numacc = [mp.mpf("10000000.2")] + [mp.mpf(v) for _ in range(50) for v in ("10000000.1", "10000000.3")]
mean = mp.fsum(numacc) / len(numacc)
put(O1, "numacc", "mean", mean, MPM + " on the decimal data")
put(O1, "numacc", "sd", mp.sqrt(mp.fsum((v - mean) ** 2 for v in numacc) / (len(numacc) - 1)), MPM + " on the decimal data")
put(O1, "numacc", "n", len(numacc), "count")

# ---------------------------------------------------------------------------
# t tests, ANOVA, nonparametric
# ---------------------------------------------------------------------------
SCI = f"SciPy {scipy.__version__}"
SM = f"statsmodels {statsmodels.__version__}"
x1 = np.array(A["x_one"])
r = st.ttest_1samp(x1, 10.0)
ci = r.confidence_interval(0.95)
for k, v in {"n": len(x1), "mean": x1.mean(), "sd": x1.std(ddof=1), "se": st.sem(x1), "t": r.statistic, "df": r.df,
             "p_two_sided": r.pvalue, "ci_low": ci.low, "ci_high": ci.high}.items():
    put(O1, "one_sample", k, v, SCI + " ttest_1samp")

ga, gb = np.array(A["g_a"]), np.array(A["g_b"])
rs, rw = st.ttest_ind(ga, gb), st.ttest_ind(ga, gb, equal_var=False)
for k, v in {"mean_a": ga.mean(), "mean_b": gb.mean(), "diff_a_minus_b": ga.mean() - gb.mean(), "sd_a": ga.std(ddof=1),
             "sd_b": gb.std(ddof=1), "student_t": rs.statistic, "student_df": rs.df, "student_p": rs.pvalue,
             "welch_t": rw.statistic, "welch_df": rw.df, "welch_p": rw.pvalue}.items():
    put(O1, "two_sample", k, v, SCI + " ttest_ind")

d1, d2 = np.array(first_assignment("build_oracle.py", "d1")), np.array(first_assignment("build_oracle.py", "d2"))
r = st.ttest_rel(d2, d1)
ci = r.confidence_interval(0.95)
d = d2 - d1
for k, v in {"n": len(d), "mean_diff": d.mean(), "sd_diff": d.std(ddof=1), "se_diff": st.sem(d), "t": r.statistic,
             "df": r.df, "p_two_sided": r.pvalue, "ci_low": ci.low, "ci_high": ci.high}.items():
    put(O1, "paired", k, v, SCI + " ttest_rel")

ag = A["anova_g"]
df_a = pd.DataFrame([(g, v) for g, vs in ag.items() for v in vs], columns=["g", "y"])
tab = sm.stats.anova_lm(smf.ols("y ~ C(g)", df_a).fit(), typ=1)
ssb, ssw = tab["sum_sq"].iloc[0], tab["sum_sq"].iloc[1]
msw = tab["mean_sq"].iloc[1]
kw = st.kruskal(*ag.values())
for k, v in {"ss_between": ssb, "ss_within": ssw, "df_between": tab["df"].iloc[0], "df_within": tab["df"].iloc[1],
             "ms_between": tab["mean_sq"].iloc[0], "ms_within": msw, "F": tab["F"].iloc[0], "p": tab["PR(>F)"].iloc[0],
             "eta_sq": ssb / (ssb + ssw), "omega_sq": (ssb - 2 * msw) / (ssb + ssw + msw),
             "kw_H": kw.statistic, "kw_p": kw.pvalue}.items():
    put(O1, "oneway_anova", k, v, SM + " anova_lm; SciPy kruskal")


# ---------------------------------------------------------------------------
# Least squares at 50 digits
# ---------------------------------------------------------------------------
def mp_ols(X, y):
    X = mp.matrix([[f(v) for v in row] for row in X])
    y = mp.matrix([f(v) for v in y])
    beta, _ = mp.qr_solve(X, y)
    res = y - X * beta
    n, p = X.rows, X.cols
    rss = mp.fsum(res[i] ** 2 for i in range(n))
    ybar = mp.fsum(y) / n
    tss = mp.fsum((y[i] - ybar) ** 2 for i in range(n))
    xtxi = mp.inverse(X.T * X)
    s2 = rss / (n - p)
    return {"beta": [beta[i] for i in range(p)], "se": [mp.sqrt(s2 * xtxi[i, i]) for i in range(p)],
            "rss": rss, "tss": tss, "rmse": mp.sqrt(s2), "r2": 1 - rss / tss,
            "adj_r2": 1 - (rss / (n - p)) / (tss / (n - 1)), "df_res": n - p}


def put_ols(file, section, fit, via):
    for k, v in fit.items():
        if isinstance(v, list):
            for i, e in enumerate(v):
                put(file, section, f"{k}[{i}]", e, via)
        else:
            put(file, section, k, v, via)


put_ols(O1, "nist_norris", mp_ols([[1.0, x] for x in A["norris_x"]], A["norris_y"]), MPM + " Householder QR (qr_solve)")
put_ols(O1, "nist_longley", mp_ols(A["longley_X"], A["longley_y"]), MPM + " Householder QR (qr_solve)")
hx = [[1, A["hald_x1"][i], A["hald_x2"][i], A["hald_x3"][i], A["hald_x4"][i]] for i in range(13)]
full = mp_ols(hx, A["hald_y"])
sub = mp_ols([[r_[0], r_[1], r_[2]] for r_ in hx], A["hald_y"])
for k, v in {"full_rss": full["rss"], "full_r2": full["r2"], "x1_x2_rss": sub["rss"], "x1_x2_r2": sub["r2"],
             "x1_x2_adj_r2": sub["adj_r2"], "x1_x2_cp": sub["rss"] / (full["rss"] / full["df_res"]) - (13 - 2 * 3)}.items():
    put(O1, "hald_best_subsets", k, v, MPM + " least squares")
wx = list(range(21))
wfit = sm.OLS([1 + x + x**2 + x**3 + x**4 + x**5 for x in wx], np.vander(wx, 6, increasing=True)).fit()
for i, b in enumerate(wfit.params):
    put(O1, "nist_wampler1", f"beta[{i}]", b, SM + " OLS (pinv)")
put(O1, "nist_wampler1", "rss", wfit.ssr, SM + " OLS (pinv)")
put(O1, "nist_wampler1", "r2", wfit.rsquared, SM + " OLS (pinv)")


# ---------------------------------------------------------------------------
# GLMs and tables
# ---------------------------------------------------------------------------
def glm(y, x, family):
    X = sm.add_constant(np.asarray(x, float))
    return sm.GLM(np.asarray(y, float), X, family=family).fit(tol=1e-14, maxiter=200)


g = glm(A["log_y"], A["log_x"], sm.families.Binomial())
for k, v in {"beta0": g.params[0], "beta1": g.params[1], "se0": g.bse[0], "se1": g.bse[1], "loglik": g.llf,
             "deviance": g.deviance, "aic": g.aic}.items():
    put(O1, "glm_logistic", k, v, SM + " GLM Binomial logit (IRLS)")
g = glm(A["pois_y"], A["pois_x"], sm.families.Poisson())
for k, v in {"beta0": g.params[0], "beta1": g.params[1], "se0": g.bse[0], "se1": g.bse[1], "loglik": g.llf,
             "deviance": g.deviance, "aic": g.aic}.items():
    put(O1, "glm_poisson", k, v, SM + " GLM Poisson log (IRLS)")

t22 = np.array([[12, 5], [4, 14]])
c = st.chi2_contingency(t22, correction=False)
gl = st.chi2_contingency(t22, correction=False, lambda_="log-likelihood")
put(O1, "contingency_2x2", "pearson_chi2", c.statistic, SCI + " chi2_contingency")
put(O1, "contingency_2x2", "pearson_p", c.pvalue, SCI + " chi2_contingency")
put(O1, "contingency_2x2", "lr_g2", gl.statistic, SCI + " chi2_contingency(lambda_=log-likelihood)")
put(O1, "contingency_2x2", "lr_p", gl.pvalue, SCI + " chi2_contingency(lambda_=log-likelihood)")
put(O1, "contingency_2x2", "fisher_p", st.fisher_exact(t22).pvalue, SCI + " fisher_exact")
put(O1, "contingency_2x2", "odds_ratio", st.contingency.odds_ratio(t22, kind="sample").statistic, SCI + " odds_ratio(kind=sample)")

gof = st.chisquare(A["mendel_obs"], np.array(A["mendel_p"]) * 556)
put(O1, "goodness_of_fit", "chi2", gof.statistic, SCI + " chisquare")
put(O1, "goodness_of_fit", "df", 3, "categories - 1")
put(O1, "goodness_of_fit", "p", gof.pvalue, SCI + " chisquare")

strat = sm.stats.StratifiedTable([np.array([[a, b], [c_, d_]]) for a, b, c_, d_ in A["strata"]])
put(O1, "stratified_cmh", "mh_odds_ratio", strat.oddsratio_pooled, SM + " StratifiedTable")
put(O1, "stratified_cmh", "cmh_chi2_nocorr", strat.test_null_odds(correction=False).statistic, SM + " StratifiedTable")
put(O1, "stratified_cmh", "cmh_chi2_corr", strat.test_null_odds(correction=True).statistic, SM + " StratifiedTable")


# Wald-Wolfowitz runs on [1]*5 + [10]*5 about 5: exact distribution by enumeration
def runs_of(seq):
    return 1 + sum(1 for a, b in zip(seq, seq[1:]) if a != b)


arr = [tuple(1 if i in pos else 0 for i in range(10)) for pos in itertools.combinations(range(10), 5)]
counts = [runs_of(s) for s in arr]
obs = 2
pf = sum(1 for c_ in counts if c_ <= obs) / len(counts)
mean_runs = sum(counts) / len(counts)
p2 = sum(1 for c_ in counts if abs(c_ - mean_runs) >= abs(obs - mean_runs)) / len(counts)
put(O1, "runs", "runs", obs, "enumeration of all 252 arrangements")
put(O1, "runs", "expected", mean_runs, "enumeration of all 252 arrangements")
put(O1, "runs", "p_fewer_exact", pf, "enumeration of all 252 arrangements")
put(O1, "runs", "p_two_sided_exact", p2, "enumeration of all 252 arrangements")

# ---------------------------------------------------------------------------
# Multivariate
# ---------------------------------------------------------------------------
M = np.array([A["c_x"], A["c_y"], A["c_z"]])
R = np.corrcoef(M)
Pinv = np.linalg.inv(R)
put(O1, "multivariate", "r_xy", st.pearsonr(M[0], M[1]).statistic, SCI + " pearsonr")
put(O1, "multivariate", "r_xz", st.pearsonr(M[0], M[2]).statistic, SCI + " pearsonr")
put(O1, "multivariate", "r_yz", st.pearsonr(M[1], M[2]).statistic, SCI + " pearsonr")
put(O1, "multivariate", "partial_xy_given_z", -Pinv[0, 1] / math.sqrt(Pinv[0, 0] * Pinv[1, 1]),
    "NumPy: from the inverse correlation matrix")
for i, e in enumerate(sorted(np.linalg.eigvalsh(R), reverse=True)):
    put(O1, "multivariate", f"pca_cor_eig[{i}]", e, f"NumPy {np.__version__} eigvalsh (LAPACK)")
for i, e in enumerate(sorted(np.linalg.eigvalsh(np.cov(M)), reverse=True)):
    put(O1, "multivariate", f"pca_cov_eig[{i}]", e, f"NumPy {np.__version__} eigvalsh (LAPACK)")

items = np.array(A["items"]).T  # rows = respondents
S = np.cov(items, rowvar=False)
k = S.shape[0]
put(O1, "item_analysis", "cronbach_alpha", k / (k - 1) * (1 - np.trace(S) / S.sum()), "NumPy covariance-matrix form")

rows = [(gname, a, b) for gname, pts in A["manova_data"].items() for a, b in pts]
mdf = pd.DataFrame(rows, columns=["g", "y1", "y2"])
mv = sm.multivariate.MANOVA.from_formula("y1 + y2 ~ C(g)", mdf).mv_test().results["C(g)"]["stat"]
for k, name in {"pillai": "Pillai's trace", "wilks": "Wilks' lambda", "hotelling_lawley": "Hotelling-Lawley trace",
                "roy": "Roy's greatest root"}.items():
    put(O1, "manova", k, mv.loc[name, "Value"], SM + " MANOVA")

# ---------------------------------------------------------------------------
# Survival
# ---------------------------------------------------------------------------
import lifelines  # noqa: E402
from lifelines import CoxPHFitter, KaplanMeierFitter, WeibullFitter  # noqa: E402
from lifelines.statistics import logrank_test  # noqa: E402

LL = f"lifelines {lifelines.__version__}"
mp_t, mp_c, pl_t = A["mp_t"], A["mp_c"], A["pl_t"]
time = np.array(mp_t + pl_t, float)
event = np.array([1 - c_ for c_ in mp_c] + [1] * len(pl_t))
grp = np.array([1] * len(mp_t) + [0] * len(pl_t), float)
lr = logrank_test(mp_t, pl_t, [1 - c_ for c_ in mp_c], [1] * len(pl_t))
put(O1, "survival", "logrank_chi2", lr.test_statistic, LL + " logrank_test")
put(O1, "survival", "logrank_p", lr.p_value, LL + " logrank_test")
km = KaplanMeierFitter().fit(pl_t)
put(O1, "survival", "km_placebo_median", km.median_survival_time_, LL + " KaplanMeierFitter")
for ties in ("efron", "breslow"):
    ph = sm.PHReg(time, grp[:, None], status=event, ties=ties).fit(gtol=1e-12)
    put(O1, "survival", f"cox_{ties}_beta", ph.params[0], SM + f" PHReg ties={ties}")
    put(O1, "survival", f"cox_{ties}_hr", math.exp(ph.params[0]), SM + f" PHReg ties={ties}")
    put(O1, "survival", f"cox_{ties}_se", ph.bse[0], SM + f" PHReg ties={ties}")
cph = CoxPHFitter().fit(pd.DataFrame({"t": time, "e": event, "g": grp}), "t", "e")
put(O1, "survival", "cox_efron_beta@lifelines", cph.params_["g"], LL + " CoxPHFitter (Efron)")
put(O1, "survival", "cox_efron_se@lifelines", cph.standard_errors_["g"], LL + " CoxPHFitter (Efron)")
c_w, _, s_w = st.weibull_min.fit(pl_t, floc=0)
put(O1, "survival", "weibull_placebo_shape", c_w, SCI + " weibull_min.fit(floc=0) (optimizer stops near 1e-6)", needed=5)
put(O1, "survival", "weibull_placebo_scale", s_w, SCI + " weibull_min.fit(floc=0) (optimizer stops near 1e-6)", needed=5)
plm = [f(t_) for t_ in pl_t]
kmp = mp.findroot(lambda k_: 1 / k_ + mp.fsum(mp.log(t_) for t_ in plm) / len(plm)
                  - mp.fsum(t_ ** k_ * mp.log(t_) for t_ in plm) / mp.fsum(t_ ** k_ for t_ in plm), 1.4)
put(O1, "survival", "weibull_placebo_shape@mpmath", kmp, MPM + " root of the Weibull shape likelihood equation")
put(O1, "survival", "weibull_placebo_scale@mpmath", (mp.fsum(t_ ** kmp for t_ in plm) / len(plm)) ** (1 / kmp), MPM)
wf = WeibullFitter().fit(pl_t)
put(O1, "survival", "weibull_placebo_shape@lifelines", wf.rho_, LL + " WeibullFitter (optimizer stops near 1e-6)", needed=5)
put(O1, "survival", "weibull_placebo_scale@lifelines", wf.lambda_, LL + " WeibullFitter (optimizer stops near 1e-6)", needed=5)


# ---------------------------------------------------------------------------
# Quality and power
# ---------------------------------------------------------------------------
def d2_const(n):
    """Expected range of n standard normals, by quadrature."""
    return si.quad(lambda x: 1 - st.norm.cdf(x) ** n - st.norm.sf(x) ** n, -np.inf, np.inf, epsabs=1e-14, epsrel=1e-14)[0]


sg = np.array(A["spc_subgroups"])
xbb = sg.mean(axis=1).mean()
rbar = np.ptp(sg, axis=1).mean()
d2_5 = d2_const(5)
sd_all = sg.ravel().std(ddof=1)
put(O1, "quality", "xbar_center", xbb, "NumPy")
put(O1, "quality", "xbar_ucl", xbb + 3 * rbar / (d2_5 * math.sqrt(5)), "NumPy; d2 by SciPy quadrature")
put(O1, "quality", "pp", 0.2 / (6 * sd_all), "NumPy")
put(O1, "quality", "ppk", min(10.1 - xbb, xbb - 9.9) / (3 * sd_all), "NumPy")
put(O1, "quality", "cpk_rbar", min(10.1 - xbb, xbb - 9.9) / (3 * rbar / d2_5), "NumPy; d2 by SciPy quadrature")
pw = NormalIndPower()
put(O1, "power", "one_sample_z_power_n32", pw.power(0.5, 32, 0.05, ratio=0), SM + " NormalIndPower(ratio=0)")
put(O1, "power", "one_sample_z_n_for_80pct", math.ceil(pw.solve_power(0.5, None, 0.05, 0.8, ratio=0)), SM + " NormalIndPower.solve_power")

# ---------------------------------------------------------------------------
# Mixed models (REML)
# ---------------------------------------------------------------------------
mmg = A["mm_groups"]
mdf = pd.DataFrame([(gname, v) for gname, vs in mmg.items() for v in vs], columns=["g", "y"])
fit = smf.mixedlm("y ~ 1", mdf, groups=mdf["g"]).fit(reml=True, method="powell", maxiter=5000)
vu, ve = float(fit.cov_re.iloc[0, 0]), float(fit.scale)
for k, v in {"oneway_intercept": fit.fe_params.iloc[0], "oneway_se_intercept": fit.bse_fe.iloc[0], "oneway_var_group": vu,
             "oneway_sd_group": math.sqrt(vu), "oneway_var_resid": ve, "oneway_sd_resid": math.sqrt(ve),
             "oneway_icc": vu / (vu + ve)}.items():
    put(O1, "phase2_mixed", k, v, SM + " MixedLM REML")
pdf_ = pd.DataFrame([(f"s{i}", trt, v) for i, (a, b) in enumerate(zip(A["sub_t1"], A["sub_t2"])) for trt, v in (("T1", a), ("T2", b))],
                    columns=["s", "trt", "y"])
fit = smf.mixedlm("y ~ C(trt)", pdf_, groups=pdf_["s"]).fit(reml=True, method="powell", maxiter=5000)
b, se = fit.fe_params.iloc[1], fit.bse_fe.iloc[1]
for k, v in {"paired_beta_trt": b, "paired_se_trt": se, "paired_t_trt": b / se, "paired_F_trt": (b / se) ** 2,
             "paired_var_subj": float(fit.cov_re.iloc[0, 0]), "paired_var_resid": float(fit.scale)}.items():
    put(O1, "phase2_mixed", k, v, SM + " MixedLM REML")

# ---------------------------------------------------------------------------
# Nonlinear least squares
# ---------------------------------------------------------------------------
mmx, mmy = np.array(A["mm_x"]), np.array(A["mm_y"])
pm, cm = so.curve_fit(lambda x, v, k_: v * x / (k_ + x), mmx, mmy, p0=[120, 3], xtol=1e-15, ftol=1e-15, gtol=1e-15)
for k, v in {"mm_vmax": pm[0], "mm_km": pm[1], "mm_se_vmax": math.sqrt(cm[0, 0]), "mm_se_km": math.sqrt(cm[1, 1]),
             "mm_rss": np.sum((mmy - pm[0] * mmx / (pm[1] + mmx)) ** 2)}.items():
    put(O1, "phase2_nonlinear", k, v, SCI + " curve_fit (Levenberg-Marquardt)")
ex, ey = np.array(A["exp_x"]), np.array(A["exp_y"])
pe, _ = so.curve_fit(lambda x, a, b_: a * np.exp(b_ * x), ex, ey, p0=[2, 0.4], xtol=1e-15, ftol=1e-15, gtol=1e-15)
put(O1, "phase2_nonlinear", "exp_a", pe[0], SCI + " curve_fit (Levenberg-Marquardt)")
put(O1, "phase2_nonlinear", "exp_b", pe[1], SCI + " curve_fit (Levenberg-Marquardt)")
put(O1, "phase2_nonlinear", "exp_rss", np.sum((ey - pe[0] * np.exp(pe[1] * ex)) ** 2), SCI + " curve_fit (Levenberg-Marquardt)")

# ---------------------------------------------------------------------------
# Ordinal and nominal logistic
# ---------------------------------------------------------------------------
ox, oy = np.array(A["ord_x"]), np.array(A["ord_y"])
om = OrderedModel(pd.Series(pd.Categorical(oy, ordered=True)), ox[:, None], distr="logit")
of = om.fit(method="bfgs", disp=False, gtol=1e-12, maxiter=2000)
of = om.fit(start_params=of.params, method="newton", disp=False, tol=1e-14, maxiter=100)
th = of.params
a0 = th[1]
a1 = th[1] + math.exp(th[2])
for k, v in {"ord_alpha0": a0, "ord_alpha1": a1, "ord_beta": th[0], "ord_se_beta": of.bse[0], "ord_loglik": of.llf,
             "ord_aic": of.aic}.items():
    put(O1, "phase2_ordinal_nominal", k, v, SM + " OrderedModel (logit)")


def ord_nll_mp(a0_, a1_, be):
    tot = mp.mpf(0)
    for xv, yv in zip(ox, oy):
        c0 = 1 / (1 + mp.exp(-(a0_ - be * f(xv))))
        c1 = 1 / (1 + mp.exp(-(a1_ - be * f(xv))))
        tot -= mp.log(c0 if yv == 0 else (c1 - c0 if yv == 1 else 1 - c1))
    return tot


with mp.workdps(40):
    # polish the statsmodels optimum with Newton steps on the exact 40-digit likelihood
    th_mp = mp.matrix([f(a0), f(a1), f(th[0])])
    for _ in range(8):
        gvec = mp.matrix([mp.diff(lambda *z: ord_nll_mp(*z), list(th_mp), tuple(int(i == j) for j in range(3))) for i in range(3)])
        H = mp.matrix(3, 3)
        for i in range(3):
            for j in range(3):
                H[i, j] = mp.diff(lambda *z: ord_nll_mp(*z), list(th_mp), tuple(int(i == k_) + int(j == k_) for k_ in range(3)))
        th_mp = th_mp - mp.lu_solve(H, gvec)
    cov_mp = mp.inverse(H)
    put(O1, "phase2_ordinal_nominal", "ord_beta@mpmath", th_mp[2], "mpmath 40 digits: Newton on the exact likelihood, Hessian by mp.diff")
    put(O1, "phase2_ordinal_nominal", "ord_se_beta@mpmath", mp.sqrt(cov_mp[2, 2]), "mpmath 40 digits: Hessian by mp.diff")
    put(O1, "phase2_ordinal_nominal", "ord_loglik@mpmath", -ord_nll_mp(*th_mp), "mpmath 40 digits")
mn = sm.MNLogit(oy, sm.add_constant(ox)).fit(method="newton", disp=False, tol=1e-14, maxiter=100)
for k, v in {"nom_b0_B": mn.params[0, 0], "nom_b1_B": mn.params[1, 0], "nom_b0_C": mn.params[0, 1],
             "nom_b1_C": mn.params[1, 1], "nom_se_b1_B": mn.bse[1, 0], "nom_se_b1_C": mn.bse[1, 1],
             "nom_loglik": mn.llf, "nom_aic": mn.aic}.items():
    put(O1, "phase2_ordinal_nominal", k, v, SM + " MNLogit")

# ---------------------------------------------------------------------------
# Time series
# ---------------------------------------------------------------------------
from statsmodels.tsa.arima.model import ARIMA  # noqa: E402
from statsmodels.tsa.seasonal import seasonal_decompose  # noqa: E402
from statsmodels.tsa.stattools import acf  # noqa: E402
from statsmodels.stats.diagnostic import acorr_ljungbox  # noqa: E402

ts = np.array(A["ts_ar"])
ac = acf(ts, nlags=4, fft=False)
for i in (1, 2, 3):
    put(O1, "phase2_timeseries", f"acf{i}", ac[i], SM + " acf")
put(O1, "phase2_timeseries", "ljung_box_q4", acorr_ljungbox(ts, lags=[4])["lb_stat"].iloc[0], SM + " acorr_ljungbox")
ar = ARIMA(ts, order=(1, 0, 0), trend="c").fit(method="innovations_mle")
ar = ARIMA(ts, order=(1, 0, 0), trend="c").fit(start_params=ar.params, method="statespace",
                                                 method_kwargs={"gtol": 1e-12, "maxiter": 1000})
put(O1, "phase2_timeseries", "ar1_phi", ar.params[1], SM + " ARIMA(1,0,0) exact likelihood (Kalman)")
put(O1, "phase2_timeseries", "ar1_mu", ar.params[0], SM + " ARIMA(1,0,0) exact likelihood (Kalman)")
put(O1, "phase2_timeseries", "ar1_sigma2", ar.params[2], SM + " ARIMA(1,0,0) exact likelihood (Kalman)")
put(O1, "phase2_timeseries", "ar1_loglik", ar.llf, SM + " ARIMA(1,0,0) exact likelihood (Kalman)")
put(O1, "phase2_timeseries", "ar1_forecast_1", ar.forecast(1)[0], SM + " ARIMA(1,0,0) exact likelihood (Kalman)")
yd = np.array([10 + 0.5 * t + [-2.0, 1.0, 3.0, -2.0][t % 4] for t in range(16)])
put(O1, "phase2_timeseries", "decomp_seasonal", seasonal_decompose(yd, period=4, model="additive").seasonal[:4],
    SM + " seasonal_decompose (classical additive)")

# ---------------------------------------------------------------------------
# Bayesian
# ---------------------------------------------------------------------------
bpost = st.beta(15, 7)
put(O1, "phase2_bayesian", "prop_flat_mean", bpost.mean(), SCI + " beta")
put(O1, "phase2_bayesian", "prop_flat_sd", bpost.std(), SCI + " beta")
put(O1, "phase2_bayesian", "prop_flat_ci_lo", bpost.ppf(0.025), SCI + " beta.ppf")
put(O1, "phase2_bayesian", "prop_flat_ci_hi", bpost.ppf(0.975), SCI + " beta.ppf")
put(O1, "phase2_bayesian", "prop_jeffreys_mean", st.beta(14.5, 6.5).mean(), SCI + " beta")
# Jeffreys prior on (mu, sigma): posterior of mu is a scaled t with n-1 df
tpost = st.t(len(x1) - 1, loc=x1.mean(), scale=st.sem(x1))
put(O1, "phase2_bayesian", "mean_jeffreys_mean", tpost.mean(), SCI + " t posterior")
put(O1, "phase2_bayesian", "mean_jeffreys_ci_lo", tpost.ppf(0.025), SCI + " t posterior")
put(O1, "phase2_bayesian", "mean_jeffreys_ci_hi", tpost.ppf(0.975), SCI + " t posterior")
gpost = st.gamma(25.5, scale=1 / 10)
put(O1, "phase2_bayesian", "rate_jeffreys_mean", gpost.mean(), SCI + " gamma")
put(O1, "phase2_bayesian", "rate_jeffreys_sd", gpost.std(), SCI + " gamma")


def jzs_bf10(t, n, r):
    """JZS Bayes factor (Rouder et al. 2009, eq. 1) integrated over g with SciPy quad."""
    v = n - 1

    def integrand(g_):
        return ((1 + n * g_) ** -0.5 * (1 + t * t / ((1 + n * g_) * v)) ** (-(v + 1) / 2)
                * r / math.sqrt(2 * math.pi) * g_ ** -1.5 * math.exp(-r * r / (2 * g_)))

    num = si.quad(integrand, 0, 1, epsabs=0, epsrel=1e-13, limit=200)[0] + si.quad(integrand, 1, np.inf, epsabs=0, epsrel=1e-13, limit=200)[0]
    return num / (1 + t * t / v) ** (-(v + 1) / 2)


tval = st.ttest_1samp(x1, 10.0).statistic
bf = jzs_bf10(tval, len(x1), math.sqrt(0.5))
put(O1, "phase2_bayesian", "bf10_onesample", bf, SCI + " quad over g")
put(O1, "phase2_bayesian", "log_bf10_onesample", math.log(bf), SCI + " quad over g")
put(O1, "phase2_adversarial", "n2_t", st.ttest_1samp([10.0, 12.0], 10.0).statistic, SCI + " ttest_1samp")
put(O1, "phase2_adversarial", "n2_df", st.ttest_1samp([10.0, 12.0], 10.0).df, SCI + " ttest_1samp")
put(O1, "phase2_adversarial", "n2_p", st.ttest_1samp([10.0, 12.0], 10.0).pvalue, SCI + " ttest_1samp")
for scale, tag in ((1e100, "1e100"), (1e-100, "1e_100")):
    v = [mp.mpf(i) * f(scale) for i in range(1, 6)]
    mn_ = mp.fsum(v) / 5
    put(O1, "phase2_adversarial", f"scale_{tag}_mean", mn_, MPM)
    put(O1, "phase2_adversarial", f"scale_{tag}_sd", mp.sqrt(mp.fsum((e - mn_) ** 2 for e in v) / 4), MPM)

# ===========================================================================
# reference_oracle_complete.json
# ===========================================================================
tq = np.array(NC["tq_x"])
smr = np.abs(np.diff(tq)).mean() / d2_const(2)
put(OC, "ewma_cusum", "mean", tq.mean(), "NumPy")
put(OC, "ewma_cusum", "sigma_mr", smr, "NumPy; d2(2) by SciPy quadrature")
put(OC, "ewma_cusum", "cusum_K", 0.5 * smr, "NumPy; d2(2) by SciPy quadrature")
put(OC, "ewma_cusum", "cusum_H", 5 * smr, "NumPy; d2(2) by SciPy quadrature")
lo, hi = proportion_confint(40, 1000, alpha=0.05, method="beta")
put(OC, "attribute_capability", "pct_defective", 4.0, "count")
put(OC, "attribute_capability", "cp_lo_pct", 100 * lo, SM + " proportion_confint(beta)")
put(OC, "attribute_capability", "cp_hi_pct", 100 * hi, SM + " proportion_confint(beta)")
adf = pd.DataFrame([(i, v) for i, gvals in enumerate(NC["anom_g"]) for v in gvals], columns=["g", "y"])
af = smf.ols("y ~ C(g)", adf).fit()
put(OC, "anom", "overall_mean", adf["y"].mean(), "pandas")
put(OC, "anom", "rmse", math.sqrt(af.mse_resid), SM + " OLS")
put(OC, "anom", "df", af.df_resid, SM + " OLS")
pts = np.array(NC["c1_pts"])
from sklearn.cluster import KMeans  # noqa: E402
put(OC, "clustering", "cluster1_wss", KMeans(1, n_init=1, random_state=0).fit(pts).inertia_, f"scikit-learn {sklearn.__version__} KMeans(1)")
put(OC, "clustering", "cluster1_n", len(pts), "count")
tg = np.arange(33) / 32
put(OC, "curve_calculus", "max_central_slope", np.abs(np.gradient(np.cos(8 * np.pi * tg), tg)[1:-1]).max(), "NumPy gradient")
g = glm(NC["gam_y"], NC["gam_x"], sm.families.Gamma(sm.families.links.Log()))
put(OC, "glm_gamma_log", "beta0", g.params[0], SM + " GLM Gamma log")
put(OC, "glm_gamma_log", "beta1", g.params[1], SM + " GLM Gamma log")
g = glm(NC["log_y"], NC["log_x"], sm.families.Binomial(sm.families.links.Probit()))
put(OC, "glm_probit", "beta0", g.params[0], SM + " GLM Binomial probit")
put(OC, "glm_probit", "beta1", g.params[1], SM + " GLM Binomial probit")
from lifelines import ExponentialFitter, WeibullAFTFitter  # noqa: E402
srd = pd.DataFrame({"t": NC["sr_t"], "x": NC["sr_x"]})


def exp_nll(b):
    mu = np.exp(b[0] + b[1] * srd["x"].values)
    return np.sum(np.log(mu) + srd["t"].values / mu)


eb = so.minimize(exp_nll, [3, -0.5], method="BFGS", options={"gtol": 1e-12}).x
put(OC, "surv_reg_exp", "beta0", eb[0], SCI + " minimize exponential log-likelihood")
put(OC, "surv_reg_exp", "beta1", eb[1], SCI + " minimize exponential log-likelihood")
put(OC, "surv_reg_exp", "time_ratio", math.exp(eb[1]), SCI + " minimize exponential log-likelihood")
cc = np.array([3, 5, 2, 4, 6, 3, 4, 5, 2, 6])
put(OC, "attr_c_chart", "center", cc.mean(), "NumPy")
put(OC, "attr_c_chart", "ucl", cc.mean() + 3 * math.sqrt(cc.mean()), "NumPy")
put(OC, "attr_c_chart", "lcl", max(0.0, cc.mean() - 3 * math.sqrt(cc.mean())), "NumPy")
put(OC, "fieller", "ratio_a_over_b", ga.mean() / gb.mean(), "NumPy")
put(OC, "fieller", "ratio_b_over_a", gb.mean() / ga.mean(), "NumPy")
put(OC, "power_t1", "power_n20", TTestPower().power(0.5, 20, 0.05), SM + " TTestPower (noncentral t)")
put(OC, "bayes_two_prop", "diff_flat_mean", st.beta(9, 3).mean() - st.beta(5, 7).mean(), SCI + " beta")
put(OC, "suite27", "euclid_0_34", ssd.euclidean([0, 0], [3, 4]), SCI + " spatial.distance")
put(OC, "suite27", "manhattan_0_34", ssd.cityblock([0, 0], [3, 4]), SCI + " spatial.distance")

# ===========================================================================
# reference_oracle_p3.json
# ===========================================================================
bt = st.binomtest(14, 20, 0.5)
put(O3, "proportions", "p_hat", 14 / 20, "ratio")
put(O3, "proportions", "binom_p_2s", bt.pvalue, SCI + " binomtest")
for meth, k in (("beta", "cp"), ("wilson", "wilson")):
    lo, hi = proportion_confint(14, 20, alpha=0.05, method=meth)
    put(O3, "proportions", f"{k}_lo", lo, SM + f" proportion_confint({meth})")
    put(O3, "proportions", f"{k}_hi", hi, SM + f" proportion_confint({meth})")
put(O3, "rates", "rate_hat", 25 / 10, "ratio")
put(O3, "rates", "garwood_lo", st.gamma.ppf(0.025, 25) / 10, SCI + " gamma.ppf (exact Poisson limits)")
put(O3, "rates", "garwood_hi", st.gamma.ppf(0.975, 26) / 10, SCI + " gamma.ppf (exact Poisson limits)")

rows = []
for i, (rr, tt) in enumerate(P["seq_rt"]):
    rows += [(f"rt{i}", "RT", 1, "R", rr), (f"rt{i}", "RT", 2, "T", tt)]
for i, (tt, rr) in enumerate(P["seq_tr"]):
    rows += [(f"tr{i}", "TR", 1, "T", tt), (f"tr{i}", "TR", 2, "R", rr)]
cdf_ = pd.DataFrame(rows, columns=["subj", "seq", "per", "trt", "y"])
cdf_["ly"] = np.log(cdf_["y"])
cf = smf.ols("ly ~ C(subj) + C(per) + C(trt, Treatment('R'))", cdf_).fit()
name = [n for n in cf.params.index if n.startswith("C(trt")][0]
est, se_ = cf.params[name], cf.bse[name]
tq90 = st.t.ppf(0.95, cf.df_resid)
for k, v in {"gmr": math.exp(est), "diff_log": est, "se_diff": se_, "df": cf.df_resid,
             "ci90_lo": math.exp(est - tq90 * se_), "ci90_hi": math.exp(est + tq90 * se_)}.items():
    put(O3, "crossover", k, v, SM + " OLS log y ~ subject + period + treatment")

from statsmodels.stats.anova import AnovaRM  # noqa: E402
rm_ = np.array(P["rm_mat"])
rdf = pd.DataFrame([(i, j, rm_[i, j]) for i in range(8) for j in range(3)], columns=["s", "c", "y"])
arm = AnovaRM(rdf, "y", "s", within=["c"]).fit().anova_table
put(O3, "repeated_measures", "F", arm["F Value"].iloc[0], SM + " AnovaRM")
put(O3, "repeated_measures", "p", arm["Pr > F"].iloc[0], SM + " AnovaRM")
Cm = np.linalg.qr(np.vstack([np.ones(3), np.eye(3)[:2] - 1 / 3]).T)[0][:, 1:]  # orthonormal contrasts
Sc = Cm.T @ np.cov(rm_, rowvar=False) @ Cm
put(O3, "repeated_measures", "gg_eps", np.trace(Sc) ** 2 / (2 * np.trace(Sc @ Sc)), "NumPy orthonormal-contrast form")

ndf = pd.DataFrame([(g_, f"{g_}{i}", v) for g_, subs in P["nest"].items() for i, sub in enumerate(subs) for v in sub],
                   columns=["g", "s", "y"])
f0, fg, fs = (smf.ols(m_, ndf).fit() for m_ in ("y ~ 1", "y ~ C(g)", "y ~ C(s)"))
nt = sm.stats.anova_lm(f0, fg, fs)  # nested model comparison: group, subject within group, residual
msg = nt["ss_diff"].iloc[1] / nt["df_diff"].iloc[1]
mss = nt["ss_diff"].iloc[2] / nt["df_diff"].iloc[2]
mse = fs.mse_resid
put(O3, "nested", "F_group", msg / mss, SM + " anova_lm of nested models, subject within group as error")
put(O3, "nested", "p_group", st.f.sf(msg / mss, nt["df_diff"].iloc[1], nt["df_diff"].iloc[2]), SM + " anova_lm of nested models")
put(O3, "nested", "F_subj", mss / mse, SM + " anova_lm of nested models")

import scipy.odr as odr  # noqa: E402
mcx, mcy = np.array(P["mc_x"]), np.array(P["mc_y"])
o = odr.ODR(odr.RealData(mcx, mcy), odr.unilinear, beta0=[1.0, 0.0], sstol=1e-15, partol=1e-15, maxit=1000).run()
put(O3, "method_comparison", "deming_slope", o.beta[0], SCI + " odr (orthogonal regression = Deming, lambda 1)")
put(O3, "method_comparison", "deming_intercept", o.beta[1], SCI + " odr (orthogonal regression = Deming, lambda 1)")

dx = np.log10(P["dr_dose"])
endog = np.column_stack([P["dr_r"], np.array(P["dr_n"]) - np.array(P["dr_r"])])
g = sm.GLM(endog, sm.add_constant(dx), family=sm.families.Binomial(sm.families.links.Probit())).fit(tol=1e-14)
put(O3, "dose_response", "probit_intercept", g.params[0], SM + " GLM Binomial probit")
put(O3, "dose_response", "probit_slope", g.params[1], SM + " GLM Binomial probit")
put(O3, "dose_response", "ed50", 10 ** (-g.params[0] / g.params[1]), SM + " GLM Binomial probit")

pkt, pkc = np.array(P["pk_t"]), np.array(P["pk_c"])
auc_last = si.trapezoid(pkc, pkt)
lz = -np.polyfit(pkt[4:], np.log(pkc[4:]), 1)[0]
put(O3, "pk", "cmax", pkc.max(), "NumPy")
put(O3, "pk", "tmax", pkt[pkc.argmax()], "NumPy")
put(O3, "pk", "auc_last_lin", auc_last, SCI + " trapezoid")
put(O3, "pk", "lambda_z", lz, "NumPy polyfit of log concentration, last 4 points")
put(O3, "pk", "t_half", math.log(2) / lz, "NumPy polyfit")
put(O3, "pk", "auc_inf_lin", auc_last + pkc[-1] / lz, SCI + " trapezoid + NumPy polyfit")
put(O3, "pk", "cl_lin", 100 / (auc_last + pkc[-1] / lz), SCI + " trapezoid + NumPy polyfit")
put(O3, "auc", "net_area", si.trapezoid(np.mean(P["auc_reps"], axis=1), P["auc_ts"]), SCI + " trapezoid")

dp = np.array(P["d_p"])
pbar = dp.sum() / 1000
put(O3, "attribute_chart", "pbar", pbar, "NumPy")
put(O3, "attribute_chart", "p_ucl", pbar + 3 * math.sqrt(pbar * (1 - pbar) / 100), "NumPy")
put(O3, "acceptance_sampling", "pa_at_0.02", st.binom.cdf(2, 50, 0.02), SCI + " binom.cdf")

grr = P["grr_data"]
gdf = pd.DataFrame([(o_, p_, v) for o_ in range(2) for p_ in range(5) for v in grr[o_][p_]], columns=["op", "part", "y"])
gt = sm.stats.anova_lm(smf.ols("y ~ C(part) * C(op)", gdf).fit(), typ=2)
ms = gt["sum_sq"] / gt["df"]
msp, mso, msop, msr = ms["C(part)"], ms["C(op)"], ms["C(part):C(op)"], ms["Residual"]
put(O3, "gauge_rr", "var_repeat_unpooled", msr, SM + " anova_lm, expected mean squares")
put(O3, "gauge_rr", "var_op_unpooled", max(0, (mso - msop) / 10), SM + " anova_lm, expected mean squares")
put(O3, "gauge_rr", "var_part_unpooled", max(0, (msp - msop) / 4), SM + " anova_lm, expected mean squares")
gt2 = sm.stats.anova_lm(smf.ols("y ~ C(part) + C(op)", gdf).fit(), typ=2)
ms2 = gt2["sum_sq"] / gt2["df"]
put(O3, "gauge_rr", "var_repeat_pooled", ms2["Residual"], SM + " anova_lm, additive model")
put(O3, "gauge_rr", "var_op_pooled", max(0, (ms2["C(op)"] - ms2["Residual"]) / 10), SM + " anova_lm, additive model")
put(O3, "gauge_rr", "var_part_pooled", max(0, (ms2["C(part)"] - ms2["Residual"]) / 4), SM + " anova_lm, additive model")

grv = np.array(P["gr_vals"])
put(O3, "gauge_repeatability", "mean", grv.mean(), "NumPy")
put(O3, "gauge_repeatability", "sd", grv.std(ddof=1), "NumPy")
put(O3, "gauge_repeatability", "cg", 0.2 * 2.0 / (6 * grv.std(ddof=1)), "NumPy")
put(O3, "gauge_repeatability", "cgk", (0.1 * 2.0 - abs(grv.mean() - 10)) / (3 * grv.std(ddof=1)), "NumPy")
lfit = st.linregress(P["gl_ref"], P["gl_bias"])
put(O3, "gauge_linearity", "slope", lfit.slope, SCI + " linregress")
put(O3, "gauge_linearity", "intercept", lfit.intercept, SCI + " linregress")
put(O3, "gauge_linearity", "avg_bias", np.mean(P["gl_bias"]), "NumPy")
from sklearn.metrics import cohen_kappa_score  # noqa: E402
ra = [0] * 9 + [0] + [1] * 2 + [1] * 8
rb = [0] * 9 + [1] + [0] * 2 + [1] * 8
put(O3, "attribute_agreement", "po", np.mean(np.array(ra) == np.array(rb)), "NumPy")
put(O3, "attribute_agreement", "kappa", cohen_kappa_score(ra, rb), f"scikit-learn {sklearn.__version__} cohen_kappa_score")
im = np.array(P["icc_mat"])
idf = pd.DataFrame([(p_, o_, im[p_, o_]) for p_ in range(5) for o_ in range(3)], columns=["p", "r", "y"])
it = sm.stats.anova_lm(smf.ols("y ~ C(p) + C(r)", idf).fit(), typ=2)
msi = it["sum_sq"] / it["df"]
MSR, MSC, MSE = msi["C(p)"], msi["C(r)"], msi["Residual"]
put(O3, "icc", "icc_21", (MSR - MSE) / (MSR + 2 * MSE + 3 * (MSC - MSE) / 5), SM + " anova_lm; Shrout-Fleiss ICC(2,1)")
put(O3, "icc", "icc_31", (MSR - MSE) / (MSR + 2 * MSE), SM + " anova_lm; Shrout-Fleiss ICC(3,1)")

rgt = np.array(P["rg_t"])


def plp_nll(beta):
    # Power-law NHPP, failure truncated at T = last failure: lambda profiled out
    n_, T = len(rgt), rgt[-1]
    lam = n_ / T ** beta
    return -(n_ * math.log(lam) + n_ * math.log(beta) + (beta - 1) * np.sum(np.log(rgt)) - lam * T ** beta)


bm = so.minimize_scalar(plp_nll, bounds=(0.05, 5), method="bounded", options={"xatol": 1e-14}).x
# polish: root of the score of the profile likelihood at 50 digits
rgm = [f(v) for v in rgt]
plp_mp = lambda b_: -(8 * mp.log(8 / rgm[-1] ** b_) + 8 * mp.log(b_) + (b_ - 1) * mp.fsum(mp.log(v) for v in rgm) - 8)
bm = mp.findroot(lambda b_: mp.diff(plp_mp, b_), bm)
put(O3, "reliability_growth", "beta_mle", bm, MPM + " root of the power-law profile score (start from SciPy minimize_scalar)")
put(O3, "reliability_growth", "lambda_mle", 8 / rgm[-1] ** bm, MPM)
bu = mp.mpf(8 - 2) / 8 * bm
put(O3, "reliability_growth", "beta_unbiased", bu, "(n-2)/n times the mpmath MLE")
put(O3, "reliability_growth", "lambda_unbiased", 8 / rgm[-1] ** bu, "(n-2)/n times the mpmath MLE")
n_demo = next(n_ for n_ in range(1, 1000) if st.binom.cdf(0, n_, 0.10) <= 0.05)
put(O3, "reliability_test_plan", "demo_units_c0", n_demo, SCI + " binom.cdf search")

from lifelines import AalenJohansenFitter  # noqa: E402
crt = [2, 4, 5, 6, 8, 10, 12, 14, 16, 20]
cre = [1, 2, 1, 0, 1, 2, 0, 1, 2, 0]
aj = AalenJohansenFitter(calculate_variance=False).fit(crt, cre, event_of_interest=1)
put(O3, "competing_risks", "cif1_at_14", aj.cumulative_density_.loc[:14].iloc[-1, 0], LL + " AalenJohansenFitter")
fs, fn = np.log(P["fat_s"]), np.log(P["fat_n"])
fl = st.linregress(fs, fn)
put(O3, "fatigue", "basquin_intercept", fl.intercept, SCI + " linregress on logs")
put(O3, "fatigue", "basquin_slope", fl.slope, SCI + " linregress on logs")
waft = WeibullAFTFitter().fit(pd.DataFrame({"t": P["sr_t"], "x": P["sr_x"], "e": 1}), "t", "e")
b0 = waft.params_[("lambda_", "Intercept")]
b1 = waft.params_[("lambda_", "x")]
rho = math.exp(waft.params_[("rho_", "Intercept")])
put(O3, "survival_regression", "b0", b0, LL + " WeibullAFTFitter")
put(O3, "survival_regression", "b1", b1, LL + " WeibullAFTFitter")
put(O3, "survival_regression", "sigma", 1 / rho, LL + " WeibullAFTFitter")
put(O3, "survival_regression", "time_ratio", math.exp(b1), LL + " WeibullAFTFitter")
ca = st.chi2_contingency(np.array(P["ca_tab"]), correction=False)
put(O3, "correspondence", "chi2", ca.statistic, SCI + " chi2_contingency")
ctab = np.array(P["ca_tab"], float) / np.sum(P["ca_tab"])
sv = np.linalg.svd((ctab - np.outer(ctab.sum(1), ctab.sum(0))) / np.sqrt(np.outer(ctab.sum(1), ctab.sum(0))), compute_uv=False)
put(O3, "correspondence", "total_inertia", np.sum(sv ** 2), "NumPy SVD of standardized residuals")
odm = np.column_stack([P["od_x"], P["od_y"]])
put(O3, "outlier_distances", "mahal_row10", ssd.mahalanobis(odm[-1], odm.mean(0), np.linalg.inv(np.cov(odm, rowvar=False))),
    SCI + " spatial.distance.mahalanobis")

# DOE: fits with statsmodels on the designs in anovacraft_validate_all.rhai
rx1 = np.array([-1, 1, -1, 1, -1.5, 1.5, 0, 0, 0, 0, 0.0])
rx2 = np.array([-1, -1, 1, 1, 0, 0, -1.5, 1.5, 0, 0, 0.0])
ry = 10 - (rx1 - 1) ** 2 - 2 * (rx2 + 0.5) ** 2
rf = smf.ols("y ~ x1 + x2 + I(x1**2) + I(x2**2) + x1:x2", pd.DataFrame({"x1": rx1, "x2": rx2, "y": ry})).fit()
bq = rf.params
Bm = np.array([[bq["I(x1 ** 2)"], bq["x1:x2"] / 2], [bq["x1:x2"] / 2, bq["I(x2 ** 2)"]]])
xs = np.linalg.solve(-2 * Bm, [bq["x1"], bq["x2"]])
put(O3, "doe", "rsm_opt_x1", xs[0], SM + " OLS quadratic, stationary point")
put(O3, "doe", "rsm_opt_x2", xs[1], SM + " OLS quadratic, stationary point")
put(O3, "doe", "rsm_opt_y", rf.predict(pd.DataFrame({"x1": [xs[0]], "x2": [xs[1]]}))[0], SM + " OLS quadratic")
m1 = np.array([1, 0, 0, 0.5, 0.5, 0, 1 / 3, 0.6, 0.2, 0.2])
m2 = np.array([0, 1, 0, 0.5, 0, 0.5, 1 / 3, 0.2, 0.6, 0.2])
m3 = np.array([0, 0, 1, 0, 0.5, 0.5, 1 / 3, 0.2, 0.2, 0.6])
myv = 10 * m1 + 20 * m2 + 30 * m3 + 12 * m1 * m2
mf = sm.OLS(myv, np.column_stack([m1, m2, m3, m1 * m2, m1 * m3, m2 * m3])).fit()
for k, i in (("mix_b1", 0), ("mix_b2", 1), ("mix_b3", 2), ("mix_b12", 3)):
    put(O3, "doe", k, mf.params[i], SM + " OLS Scheffe quadratic (no intercept)")
fa = np.array([-1, 1, -1, 1, -1, 1, -1, 1.0])
fb = np.array([-1, -1, 1, 1, -1, -1, 1, 1.0])
fc = np.array([-1, -1, -1, -1, 1, 1, 1, 1.0])
fy = 20 + 2 * fa - 3 * fb + fc + 1.5 * fa * fb
ff = sm.OLS(fy, np.column_stack([np.ones(8), fa, fb, fc, fa * fb, fa * fc, fb * fc])).fit()
for k, i in (("fact_eff_A", 1), ("fact_eff_B", 2), ("fact_eff_C", 3), ("fact_eff_AB", 4)):
    put(O3, "doe", k, 2 * ff.params[i], SM + " OLS, effect = 2 x coefficient")
put(O3, "doe", "taguchi_sn_larger", -10 * np.log10(np.mean(1 / np.array([10.0, 12.0, 11.0]) ** 2)), "NumPy")

ppv = np.array([0.001, 0.01, 0.04, 0.20, 0.60, 0.80, 0.90, 0.95])
pi0 = np.mean(ppv > 0.5) / (1 - 0.5)
put(O3, "direct_p3", "q_pi0", pi0, "NumPy (Storey lambda = 0.5)")
put(O3, "direct_p3", "q_val_0", pi0 * multipletests(ppv, method="fdr_bh")[1][0], SM + " multipletests(fdr_bh) times pi0")
nl = np.diff([0.0, 1, 0, 2, 0, 3, 0, 4, 0, 5])
put(O3, "direct_p3", "noise_level_mad3", st.median_abs_deviation(nl, scale="normal") / math.sqrt(2),
    SCI + " median_abs_deviation(scale=normal)")
pt = st.permutation_test(([1.0, 2, 3], [10.0, 11, 12]), lambda a, b_: np.mean(a) - np.mean(b_), permutation_type="independent",
                         alternative="two-sided", n_resamples=np.inf)
put(O3, "direct_p3", "perm_p_exact", pt.pvalue, SCI + " permutation_test (exact)")
ud = np.sign(np.diff([1.0, 3, 5, 2, 1, 4, 6, 3]))
put(O3, "direct_p3", "up_down_runs", 1 + np.sum(ud[1:] != ud[:-1]), "NumPy sign changes")

# ===========================================================================
# Expected values typed into anovacraft_validate_all.rhai (DIRECT checks)
# ===========================================================================
D = "direct"
pv = np.array([0.001, 0.01, 0.04, 0.05, 0.20, 0.80])
mt = lambda m: multipletests(pv, method=m)[1]
put(D, "07", "padj_bonf_0", mt("bonferroni")[0], SM + " multipletests")
put(D, "07", "padj_bonf_4", mt("bonferroni")[4], SM + " multipletests")
put(D, "07", "padj_sidak_0", mt("sidak")[0], SM + " multipletests")
put(D, "07", "padj_holm_1", mt("holm")[1], SM + " multipletests")
put(D, "07", "padj_hoch_2", mt("simes-hochberg")[2], SM + " multipletests")
put(D, "07", "padj_bh_2", mt("fdr_bh")[2], SM + " multipletests")
put(D, "07", "padj_by_0", mt("fdr_by")[0], SM + " multipletests")
cf_ = st.combine_pvalues(pv, method="fisher")
put(D, "07", "combine_fisher_stat", cf_.statistic, SCI + " combine_pvalues(fisher)")
put(D, "07", "combine_fisher_p", cf_.pvalue, SCI + " combine_pvalues(fisher)")
cs_ = st.combine_pvalues(pv, method="stouffer", weights=[1.0, 2, 1, 1, 2, 1])
put(D, "07", "combine_stouffer_z", cs_.statistic, SCI + " combine_pvalues(stouffer, weighted)")
put(D, "07", "combine_stouffer_p", cs_.pvalue, SCI + " combine_pvalues(stouffer, weighted)")
xo = np.array([10.1, 10.3, 10.2, 10.4, 10.0, 10.2, 10.3, 10.1, 10.2, 14.5])
G = np.max(np.abs(xo - xo.mean())) / xo.std(ddof=1)
n_ = len(xo)
tg_ = math.sqrt(n_ * (n_ - 2) * G**2 / ((n_ - 1) ** 2 - n_ * G**2))
put(D, "07", "grubbs_G", G, "NumPy")
put(D, "07", "grubbs_p", min(1.0, 2 * n_ * st.t.sf(tg_, n_ - 2)), SCI + " t.sf (Bonferroni form of the Grubbs p-value)")
with mp.workdps(50):
    put(D, "07", "grubbs_p@mpmath", min(1, 2 * n_ * (1 - mp_t_cdf(tg_, n_ - 2))), MPM + " Bonferroni form 2n P(T > t)")
put(D, "07", "grubbs_idx", np.argmax(np.abs(xo - xo.mean())), "NumPy")
xs_ = np.sort(xo)
put(D, "07", "dixon_r10", (xs_[-1] - xs_[-2]) / (xs_[-1] - xs_[0]), "NumPy")
put(D, "07", "runs_count", 2, "enumeration")
put(D, "07", "runs_expected", mean_runs, "enumeration")
put(D, "07", "runs_p_fewer", pf, "enumeration")
put(D, "07", "runs_p_exact", p2, "enumeration")
# distribution-free tolerance interval from (min, max) of n = 30 covering 0.90
put(D, "07", "tol_df_conf", 1 - st.beta.cdf(0.90, 30 - 1, 2), SCI + " beta.cdf (Wilks)")
# two-sided normal tolerance factor, exact (Odeh/Owen) by quadrature


def k_exact(n, P_, conf):
    nu = n - 1

    def coverage(k_):
        def integrand(z):
            # find r with Phi(z/sqrt(n)+r)-Phi(z/sqrt(n)-r) = P_
            zz = z / math.sqrt(n)
            r_ = so.brentq(lambda r: st.norm.cdf(zz + r) - st.norm.cdf(zz - r) - P_, 0, 20, xtol=1e-15)
            return st.chi2.sf(nu * r_**2 / k_**2, nu) * st.norm.pdf(z)
        return si.quad(integrand, -12, 12, epsabs=1e-14, epsrel=1e-13, limit=200)[0]

    return so.brentq(lambda k_: coverage(k_) - conf, 1, 5, xtol=1e-14)


put(D, "07", "tol_norm_k", k_exact(30, 0.90, 0.95), SCI + " quadrature of the exact coverage (Odeh-Owen)")
ctrl, g1, g2 = [12.0, 14, 13, 15], [18.0, 20, 19, 21, 17], [14.0, 16, 15, 17, 15, 13]
dn = st.dunnett(g1, g2, control=ctrl)
put(D, "07", "dunnett_t0", dn.statistic[0], SCI + " dunnett")
mse_ = sm.stats.anova_lm(smf.ols("y ~ C(g)", df_a).fit())["mean_sq"].iloc[1]
put(D, "07", "dunnett_mse", mse_, SM + " anova_lm")
put(D, "07", "dunnett_df", 12, "N - k")
mt_ = st.median_test(ctrl, g1, g2, ties="below", correction=False)
put(D, "07", "median_test_med", mt_.median, SCI + " median_test")
put(D, "07", "median_test_chi2", mt_.statistic, SCI + " median_test")
put(D, "07", "best_test_mse", mse_, SM + " anova_lm")
put(D, "07", "best_test_df", 12, "N - k")
put(D, "25", "fn_noise_level", st.median_abs_deviation(nl, scale="normal") / math.sqrt(2), SCI + " median_abs_deviation(scale=normal)")
put(D, "25", "fn_q_values_0", pi0 * multipletests(ppv, method="fdr_bh")[1][0], SM + " multipletests(fdr_bh)")
put(D, "25", "fn_up_down_runs", 1 + np.sum(ud[1:] != ud[:-1]), "NumPy sign changes")
sig8 = np.cos(2 * np.pi * 2 * np.arange(8) / 8)
put(D, "11", "fft_cos_k2_re", np.fft.fft(sig8)[2].real, "NumPy fft")
put(D, "11", "fft_cos_k2_im", np.fft.fft(sig8)[2].imag, "NumPy fft")
for key, (sv, mv) in DIST.items():
    short = {"t_10_cdf_2.228138851986274": "t_10_cdf_2.228", "f_4_12_cdf_3.2591667269012454": "f_4_12_cdf_3.259"}.get(key, key)
    put(D, "01", short, sv, f"SciPy {scipy.__version__} scipy.stats")
    put(D, "01", short + "@mpmath", MPV[key], MPM)
for key, (sv, mv) in PH2.items():
    short = key.replace("triangular", "tri")
    put(D, "12", short, sv, f"SciPy {scipy.__version__} scipy.stats")
    put(D, "12", short + "@mpmath", MPV[key], MPM)

tools = {"python": sys.version.split()[0], "numpy": np.__version__, "scipy": scipy.__version__,
         "statsmodels": statsmodels.__version__, "scikit-learn": sklearn.__version__, "mpmath": mp.__version__,
         "lifelines": lifelines.__version__, "pandas": pd.__version__}
(HERE / "blackbox_python.json").write_text(json.dumps({"tools": tools, "values": OUT}, indent=1, sort_keys=True) + "\n")
n = sum(len(v) for fsec in OUT.values() for v in fsec.values())
print(f"Wrote {HERE / 'blackbox_python.json'}: {n} values")

# The oracle inputs, for blackbox_r.R (R cannot run the oracle scripts).
INPUT_NAMES = {
    "build_oracle.py": ["x_q", "x_one", "g_a", "g_b", "anova_g", "norris_x", "norris_y", "longley_X", "longley_y",
                        "hald_y", "hald_x1", "hald_x2", "hald_x3", "hald_x4", "log_x", "log_y", "pois_x", "pois_y",
                        "mendel_obs", "mendel_p", "strata", "c_x", "c_y", "c_z", "items", "manova_data", "mp_t", "mp_c",
                        "pl_t", "spc_subgroups", "mm_groups", "sub_t1", "sub_t2", "mm_x", "mm_y", "exp_x", "exp_y",
                        "ord_x", "ord_y", "ts_ar"],
    "build_oracle_complete.py": ["tq_x", "anom_g", "c1_pts", "gam_x", "gam_y", "sr_x", "sr_t"],
    "build_oracle_p3.py": ["seq_rt", "seq_tr", "rm_mat", "nest", "mc_x", "mc_y", "dr_dose", "dr_r", "dr_n", "pk_t", "pk_c",
                           "auc_ts", "auc_reps", "d_p", "grr_data", "gr_vals", "gl_ref", "gl_bias", "icc_mat", "rg_t",
                           "fat_s", "fat_n", "ca_tab", "od_x", "od_y"],
}
inputs = {}
for script, names in INPUT_NAMES.items():
    ns = {"build_oracle.py": A, "build_oracle_complete.py": NC, "build_oracle_p3.py": P}[script]
    for name in names:
        inputs[f"{script.removesuffix('.py').removeprefix('build_')}.{name}"] = first_assignment(script, name) if name in ("d1", "d2") else ns[name]
inputs["oracle.d1"] = first_assignment("build_oracle.py", "d1")
inputs["oracle.d2"] = first_assignment("build_oracle.py", "d2")
(HERE / "blackbox_inputs.json").write_text(json.dumps(inputs, indent=1) + "\n")
