"""Second references for method comparison and shelf life (closing the
"Deming, Passing-Bablok and shelf life" known gap of docs/validation.md):

* Deming regression by orthogonal distance regression (scipy.odr, with the
  y errors weighted sqrt(lambda) times the x errors): an iterative fit of the
  same maximum-likelihood line, not the closed form the engine uses, and its
  jackknife (refit without each pair) standard errors and t limits.
* ICH Q1E shelf life by statsmodels OLS: extra-sum-of-squares F tests of
  equal slopes and equal intercepts (anova_lm of nested models), the chosen
  model's lines and RMSE, and each batch's shelf life where the one-sided
  95% confidence bound for the mean (two-sided 90% interval from
  get_prediction) crosses the limit, found by brentq.

Writes method_stability_reference.json. method_stability_reference.R
computes the same values in R (lm, anova, predict, uniroot; Deming and
Passing-Bablok with the mcr package when installed) and checks them against
this file:

    python3 crates/stat-linear/tests/data/method_stability_reference.py
    Rscript crates/stat-linear/tests/data/method_stability_reference.R
"""
import json
import pathlib

import numpy as np
import pandas as pd
import scipy
import statsmodels
import statsmodels.formula.api as smf
from scipy import odr, optimize, stats
from statsmodels.stats.anova import anova_lm

HERE = pathlib.Path(__file__).resolve().parent

# Forty paired measurements (the Method Comparison sample).
X = [73.4, 76.0, 71.3, 85.0, 97.2, 118.7, 128.8, 133.3, 140.5, 143.9, 184.7, 183.2, 180.3, 201.3, 195.5, 211.9,
     218.6, 220.0, 224.3, 231.7, 255.4, 267.5, 260.8, 270.8, 268.7, 272.1, 312.4, 312.7, 321.2, 327.6, 318.8, 333.7,
     332.3, 350.7, 352.9, 347.9, 350.4, 370.1, 386.7, 372.2]
Y = [87.5, 81.7, 83.1, 86.7, 99.4, 129.2, 134.5, 145.5, 151.0, 158.6, 181.0, 196.7, 199.5, 205.0, 209.0, 225.3,
     234.8, 264.9, 242.6, 249.6, 266.9, 279.7, 282.7, 280.8, 289.3, 281.2, 323.1, 328.2, 336.7, 342.2, 334.8, 353.0,
     340.7, 356.9, 376.8, 375.4, 379.9, 390.6, 398.7, 387.4]

# Three batches at 0-24 months (the Stability sample) and a variant whose
# batch C degrades 0.10 per month faster.
TIME = [0, 3, 6, 9, 12, 18, 24] * 3
ASSAY = [100.7, 100.6, 100.0, 99.7, 99.1, 98.7, 98.4, 101.7, 101.6, 101.0, 100.7, 100.2, 98.9, 99.0, 100.4, 100.0,
         98.9, 98.6, 98.5, 98.0, 97.6]
BATCH = [b for b in "ABC" for _ in range(7)]
FASTER = [round((v - 0.10 * t) * 100) / 100 if b == "C" else v for v, t, b in zip(ASSAY, TIME, BATCH)]


def deming_odr(x, y, lam):
    x, y = np.asarray(x), np.asarray(y)
    start = np.polyfit(x, y, 1)[::-1]
    data = odr.RealData(x, y, sx=1.0, sy=np.sqrt(lam))
    fit = odr.ODR(data, odr.unilinear, beta0=start, sstol=1e-15, partol=1e-15, maxit=1000).run()
    return float(fit.beta[1]), float(fit.beta[0])


def deming(lam, level=0.95):
    n = len(X)
    a, b = deming_odr(X, Y, lam)
    jack = [deming_odr(X[:i] + X[i + 1:], Y[:i] + Y[i + 1:], lam) for i in range(n)]
    out = {"lambda": lam, "intercept": a, "slope": b}
    t = stats.t.ppf(1 - (1 - level) / 2, n - 2)
    for name, k, est in (("intercept", 0, a), ("slope", 1, b)):
        vals = np.array([j[k] for j in jack])
        se = float(np.sqrt((n - 1) / n * np.sum((vals - vals.mean()) ** 2)))
        out[f"{name}_se"] = se
        out[f"{name}_limits"] = [est - t * se, est + t * se]
    return out


def shelf_life(y, limit=95.0, level=0.95, horizon=48.0):
    df = pd.DataFrame({"y": y, "time": TIME, "batch": BATCH})
    separate = smf.ols("y ~ C(batch) * time", df).fit()
    common = smf.ols("y ~ C(batch) + time", df).fit()
    pooled = smf.ols("y ~ time", df).fit()
    slopes = anova_lm(common, separate)
    f_slopes, p_slopes = float(slopes["F"][1]), float(slopes["Pr(>F)"][1])
    out = {"slope_test": {"f": f_slopes, "p": p_slopes, "df": [int(slopes["df_diff"][1]), int(separate.df_resid)]}}
    if p_slopes < 0.25:
        model, name = separate, "separate"
    else:
        intercepts = anova_lm(pooled, common)
        f_int, p_int = float(intercepts["F"][1]), float(intercepts["Pr(>F)"][1])
        out["intercept_test"] = {"f": f_int, "p": p_int, "df": [int(intercepts["df_diff"][1]), int(common.df_resid)]}
        model, name = (common, "common_slope") if p_int < 0.25 else (pooled, "pooled")
    out["model"] = name
    out["df_error"] = int(model.df_resid)
    out["rmse"] = float(np.sqrt(model.mse_resid))
    lines = []
    for b in "ABC":
        def bound(t, b=b):
            frame = model.get_prediction(pd.DataFrame({"time": [t], "batch": [b]})).summary_frame(alpha=2 * (1 - level))
            return float(frame["mean_ci_lower"].iloc[0]) - limit
        at = lambda t, b=b: float(model.predict(pd.DataFrame({"time": [t], "batch": [b]})).iloc[0])
        intercept = at(0.0)
        slope = at(1.0) - intercept
        life = float(optimize.brentq(bound, 0.0, 400.0, xtol=1e-14, rtol=1e-15)) if bound(400.0) < 0 else None
        lines.append({"batch": b, "intercept": intercept, "slope": slope, "shelf_life": life,
                      "within_horizon": life is not None and life <= horizon})
    out["lines"] = lines
    return out


out = {
    "generated_by": "method_stability_reference.py",
    "scipy": scipy.__version__, "statsmodels": statsmodels.__version__,
    "method_comparison": {"x": X, "y": Y, "deming": [deming(1.0), deming(1.5625)]},
    "stability": {"time": TIME, "batch": BATCH, "cases": [
        {"name": "common_slope", "assay": ASSAY, "python": shelf_life(ASSAY)},
        {"name": "faster_batch", "assay": FASTER, "python": shelf_life(FASTER)},
    ]},
}
(HERE / "method_stability_reference.json").write_text(json.dumps(out, indent=1) + "\n")
