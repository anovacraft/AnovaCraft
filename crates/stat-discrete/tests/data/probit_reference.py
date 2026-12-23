"""Dose-response references: maximum likelihood at 50 digits (mpmath Newton
on the binomial log-likelihood, Fisher information from the exact Hessian of
the expected information), Fieller limits by mpmath root finding, and
statsmodels 0.15 GLM as a second library fit. Runs probit_reference.R (R glm
+ MASS::dose.p + uniroot) and merges its results when R is installed.

    python3 crates/stat-discrete/tests/data/probit_reference.py
"""
import json
import pathlib
import shutil
import subprocess

import mpmath as mp
import numpy as np
import scipy
import statsmodels
import statsmodels.api as sm

mp.mp.dps = 50
HERE = pathlib.Path(__file__).resolve().parent
DOSE = [10.2, 7.7, 5.1, 3.8, 2.6]
N = [50, 49, 46, 48, 50]
CASES = [
    ("rotenone_probit", "probit", [44, 42, 24, 16, 6]),
    ("rotenone_logit", "logit", [44, 42, 24, 16, 6]),
    ("rotenone_cloglog", "cloglog", [44, 42, 24, 16, 6]),
    ("heterogeneous_probit", "probit", [44, 30, 34, 10, 8]),
]


def cdf(link, e):
    if link == "probit":
        return mp.ncdf(e)
    if link == "logit":
        return 1 / (1 + mp.exp(-e))
    return 1 - mp.exp(-mp.exp(e))


def quantile(link, p):
    p = mp.mpf(p)
    if link == "probit":
        return mp.sqrt(2) * mp.erfinv(2 * p - 1)
    if link == "logit":
        return mp.log(p / (1 - p))
    return mp.log(-mp.log(1 - p))


def fit(link, r):
    # Doses as the binary64 values the engine sees, then log10 at 50 digits.
    x = [mp.log10(mp.mpf(d)) for d in DOSE]

    def loglik(a, b):
        s = mp.mpf(0)
        for xi, ri, ni in zip(x, r, N):
            p = cdf(link, a + b * xi)
            s += ri * mp.log(p) + (ni - ri) * mp.log(1 - p)
        return s

    # Start from statsmodels, then Newton on the score with an exact Hessian.
    a, b = mp.mpf(-3), mp.mpf(4)
    grad = lambda a, b: [mp.diff(lambda t: loglik(t, b), a), mp.diff(lambda t: loglik(a, t), b)]
    for _ in range(60):
        g = grad(a, b)
        h = mp.matrix([[mp.diff(loglik, (a, b), (2, 0)), mp.diff(loglik, (a, b), (1, 1))],
                       [mp.diff(loglik, (a, b), (1, 1)), mp.diff(loglik, (a, b), (0, 2))]])
        step = mp.lu_solve(h, mp.matrix(g))
        a, b = a - step[0], b - step[1]
        if max(abs(step[0]), abs(step[1])) < mp.mpf(10) ** -40:
            break
    # Covariance from the expected (Fisher) information, as IRLS reports it.
    info = mp.zeros(2, 2)
    for xi, ni in zip(x, N):
        e = a + b * xi
        p = cdf(link, e)
        dp = mp.diff(lambda t: cdf(link, t), e)
        w = ni * dp ** 2 / (p * (1 - p))
        info += w * mp.matrix([[1, xi], [xi, xi * xi]])
    cov = info ** -1
    fitted = [cdf(link, a + b * xi) for xi in x]
    chi2 = sum((ri - ni * p) ** 2 / (ni * p * (1 - p)) for ri, ni, p in zip(r, N, fitted))
    dev = 2 * sum(
        (ri * mp.log(ri / (ni * p)) if ri else 0) + ((ni - ri) * mp.log((ni - ri) / (ni * (1 - p))) if ni - ri else 0)
        for ri, ni, p in zip(r, N, fitted))
    df = len(DOSE) - 2
    het = float(mp.gammainc(mp.mpf(df) / 2, chi2 / 2, mp.inf, regularized=True)) < 0.05
    h = chi2 / df if het else mp.mpf(1)
    if het:
        crit = mp.findroot(lambda t: mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t),
                                                regularized=True) / 2 - mp.mpf("0.025"), mp.mpf(3))
    else:
        crit = mp.sqrt(2) * mp.erfinv(mp.mpf("0.95"))
    v11, v12, v22 = h * cov[0, 0], h * cov[0, 1], h * cov[1, 1]
    eds = []
    for p in (0.1, 0.5, 0.9):
        xi = quantile(link, p)
        m = (xi - a) / b
        se = mp.sqrt(v11 + 2 * m * v12 + m * m * v22) / abs(b)
        f = lambda z: (a + b * z - xi) ** 2 - crit ** 2 * (v11 + 2 * z * v12 + z * z * v22)
        # Bracket each root between m and a point where f is positive.
        roots = []
        for direction in (-1, 1):
            far = m + direction * mp.mpf("0.01")
            while f(far) < 0:
                far = m + 2 * (far - m)
            roots.append(mp.findroot(f, (m, far), solver="anderson", tol=mp.mpf(10) ** -45))
        eds.append({"p": p, "x": float(m), "dose": float(mp.power(10, m)), "se": float(se),
                    "fiducial": [float(mp.power(10, roots[0])), float(mp.power(10, roots[1]))],
                    "delta": [float(mp.power(10, m - crit * se)), float(mp.power(10, m + crit * se))]})
    return {"alpha": float(a), "beta": float(b), "se_alpha": float(mp.sqrt(cov[0, 0])),
            "se_beta": float(mp.sqrt(cov[1, 1])), "deviance": float(dev), "chi_square": float(chi2),
            "heterogeneity_applied": het, "critical": float(crit), "g": float(crit ** 2 * v22 / b ** 2),
            "effective_doses": eds}


def statsmodels_fit(link, r):
    links = {"probit": sm.families.links.Probit(), "logit": sm.families.links.Logit(),
             "cloglog": sm.families.links.CLogLog()}
    y = np.column_stack([r, np.array(N) - np.array(r)])
    x = sm.add_constant(np.log10(DOSE))
    res = sm.GLM(y, x, family=sm.families.Binomial(link=links[link])).fit(tol=1e-14, maxiter=200)
    return {"alpha": float(res.params[0]), "beta": float(res.params[1]), "se_alpha": float(res.bse[0]),
            "se_beta": float(res.bse[1]), "deviance": float(res.deviance), "chi_square": float(res.pearson_chi2)}


out = {"generated_by": "probit_reference.py", "mpmath": mp.__version__, "scipy": scipy.__version__,
       "statsmodels": statsmodels.__version__, "dose": DOSE, "trials": N, "cases": {}}
for name, link, r in CASES:
    out["cases"][name] = {"link": link, "responded": r, "mpmath": fit(link, r), "statsmodels": statsmodels_fit(link, r)}
if shutil.which("Rscript"):
    subprocess.run(["Rscript", str(HERE / "probit_reference.R")], check=True)
rpath = HERE / "probit_reference_r.json"
if rpath.exists():
    rr = json.loads(rpath.read_text())
    out["R"] = rr["R"]
    out["MASS"] = rr["MASS"]
    for name in out["cases"]:
        out["cases"][name]["R"] = rr["cases"][name]
    rpath.unlink()
(HERE / "probit_reference.json").write_text(json.dumps(out, indent=1) + "\n")
