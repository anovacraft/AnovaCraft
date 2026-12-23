#!/usr/bin/env python3
"""Reference values for the graph builder's smoothers and fits, from
statsmodels, SciPy and R (smoother_reference.R, merged in; needs R):

- LOESS (stat_viz::loess): R loess(surface = "direct", statistics = "exact")
  and statsmodels lowess (degree 1, no robustness iterations, delta 0);
- kernel density (stat_viz::density::kde_1d, kde_2d, silverman_bandwidth):
  SciPy gaussian_kde, statsmodels KDEMultivariate (product Gaussian kernel)
  and R bw.nrd0;
- polynomial fits with confidence and prediction bands
  (stat_viz::stats::poly_fit_weighted): R lm + predict(interval = ...) and
  statsmodels WLS get_prediction.

Writes smoother_reference.json for tests/smoother_reference.rs.
"""
import json
import subprocess
from pathlib import Path

import numpy as np
import scipy
import scipy.stats as st
import statsmodels
import statsmodels.api as sm
from statsmodels.nonparametric.kernel_density import KDEMultivariate
from statsmodels.nonparametric.smoothers_lowess import lowess

HERE = Path(__file__).resolve().parent
rng = np.random.default_rng(1979)
n = 60
x = np.round(np.sort(rng.uniform(0, 10, n)), 3)
y = np.round(np.sin(x) + 0.3 * x + rng.normal(0, 0.35, n), 3)
LOESS_POINTS = 25
grid = x[0] + (x[-1] - x[0]) * np.arange(LOESS_POINTS) / (LOESS_POINTS - 1)
out = {"tools": {"scipy": scipy.__version__, "statsmodels": statsmodels.__version__}, "x": x.tolist(), "y": y.tolist(),
       "loess": [], "kde": {}, "poly": []}
for span, degree in ((0.5, 1), (0.5, 2), (0.75, 1)):
    case = {"span": span, "degree": degree, "grid": grid.tolist()}
    if degree == 1:
        # statsmodels' k = floor(frac * n) nearest points, the same as span * n here (an integer)
        case["statsmodels_fit"] = lowess(y, x, frac=span, it=0, delta=0.0, xvals=grid).tolist()
    out["loess"].append(case)

v = np.round(rng.gamma(3.0, 1.5, 50), 3)
out["kde"]["values"] = v.tolist()
q25, q75 = np.quantile(v, [0.25, 0.75])  # type 7, as R's bw.nrd0
h = 0.9 * min(v.std(ddof=1), (q75 - q25) / 1.34) * len(v) ** -0.2
kgrid = np.linspace(v.min() - 3 * h, v.max() + 3 * h, 41)
kde = st.gaussian_kde(v, bw_method=h / v.std(ddof=1))
out["kde"]["grid_1d"] = kgrid.tolist()
out["kde"]["scipy_density"] = kde(kgrid).tolist()
x2 = np.round(rng.normal(0, 1, 40), 3)
y2 = np.round(0.6 * x2 + rng.normal(0, 0.8, 40), 3)
out["kde"]["x2"], out["kde"]["y2"] = x2.tolist(), y2.tolist()

poly_x = np.round(rng.uniform(-2, 3, 30), 3)
poly_y = np.round(1 + 0.5 * poly_x - 0.8 * poly_x**2 + 0.2 * poly_x**3 + rng.normal(0, 0.5, 30), 3)
poly_f = rng.integers(1, 4, 30).astype(float)
poly_w = np.round(rng.uniform(0.5, 2.0, 30), 3)
out["poly_data"] = {"x": poly_x.tolist(), "y": poly_y.tolist(), "freq": poly_f.tolist(), "weight": poly_w.tolist()}
lo, hi = poly_x.min(), poly_x.max()
pgrid = lo + (hi - lo) * np.arange(64) / 63
for degree, weighted, level in ((1, False, 0.95), (3, False, 0.95), (2, True, 0.90)):
    xe = np.repeat(poly_x, poly_f.astype(int)) if weighted else poly_x
    ye = np.repeat(poly_y, poly_f.astype(int)) if weighted else poly_y
    we = np.repeat(poly_w, poly_f.astype(int)) if weighted else np.ones_like(poly_x)
    X = np.vander(xe, degree + 1, increasing=True)
    fit = sm.WLS(ye, X, weights=we).fit()
    pr = fit.get_prediction(np.vander(pgrid, degree + 1, increasing=True), weights=np.ones_like(pgrid))
    sf = pr.summary_frame(alpha=1 - level)
    out["poly"].append({"degree": degree, "weighted": weighted, "level": level, "grid": pgrid.tolist(),
                        "statsmodels": {"fit": sf["mean"].tolist(), "mean_lo": sf["mean_ci_lower"].tolist(),
                                        "mean_hi": sf["mean_ci_upper"].tolist(), "obs_lo": sf["obs_ci_lower"].tolist(),
                                        "obs_hi": sf["obs_ci_upper"].tolist(), "r2": fit.rsquared,
                                        "rmse": float(np.sqrt(fit.mse_resid)), "p": fit.f_pvalue}})

# two-dimensional product kernel with the graph builder's bandwidths:
# Silverman per axis times n^(1/5 - 1/6)
def silverman(a):
    q1, q3 = np.quantile(a, [0.25, 0.75])
    return 0.9 * min(a.std(ddof=1), (q3 - q1) / 1.34) * len(a) ** -0.2
rate = len(x2) ** (0.2 - 1 / 6)
hx, hy = silverman(x2) * rate, silverman(y2) * rate
gx = np.linspace(x2.min() - 3 * hx, x2.max() + 3 * hx, 12)
gy = np.linspace(y2.min() - 3 * hy, y2.max() + 3 * hy, 10)
kd = KDEMultivariate([x2, y2], var_type="cc", bw=[hx, hy])
pts = np.array([[a, b] for b in gy for a in gx])
out["kde"]["grid_2d"] = {"nx": 12, "ny": 10, "statsmodels_density": kd.pdf(pts).tolist()}

(HERE / "smoother_reference.json").write_text(json.dumps(out, indent=1) + "\n")
subprocess.run(["Rscript", str(HERE / "smoother_reference.R")], check=True)
r = json.loads((HERE / "smoother_reference_r.json").read_text())
(HERE / "smoother_reference_r.json").unlink()
out["tools"]["R"] = r["R"]
for case, rc in zip(out["loess"], r["loess"]):
    case["r"] = rc
for case, rc in zip(out["poly"], r["poly"]):
    case["r"] = rc
out["kde"]["r_bw_nrd0"] = r["bw_nrd0"]
out["kde"]["r_bw_nrd0_2d"] = r["bw_nrd0_2d"]
(HERE / "smoother_reference.json").write_text(json.dumps(out, indent=1) + "\n")
