#!/usr/bin/env python3
"""
Independent high-precision statistical reference oracle (Phase 1 + Phase 2)
for strictly black-box validation of AnovaCraft.app.
Uses only Python standard library (math, decimal, json) + exact mathematical
identities & independent numerical solvers (Newton-Raphson, Gauss-Newton,
Gauss-Legendre quadrature, 60-digit Decimal).
"""
import json
import math
from decimal import Decimal, getcontext
from pathlib import Path

getcontext().prec = 60

PI_DEC = Decimal("3.141592653589793238462643383279502884197169399375105820974944")


# ---------------------------------------------------------------------------
# High-precision / independent special functions & linear algebra
# ---------------------------------------------------------------------------

def norm_pdf(x):
    return math.exp(-0.5 * x * x) / math.sqrt(2.0 * math.pi)


def norm_cdf(x):
    return 0.5 * math.erfc(-x / math.sqrt(2.0))


def norm_sf(x):
    return 0.5 * math.erfc(x / math.sqrt(2.0))


def erfc_dec_large(x_dec):
    """Continued fraction for erfc(x) in 60-digit Decimal (accurate for x >= 3)."""
    val = Decimal(0)
    for k in range(140, 0, -1):
        val = (Decimal(k) / Decimal(2)) / (x_dec + val)
    return (-x_dec * x_dec).exp() / (PI_DEC.sqrt() * (x_dec + val))


def norm_ppf(p):
    """Full float64 precision normal quantile, including extreme tails like 1e-12."""
    assert 0.0 < p < 1.0
    if p == 0.5:
        return 0.0
    if p < 1e-4:
        # Solve 0.5 * erfc(z / sqrt(2)) = p directly in 60-digit Decimal (no 1-p cancellation!)
        p_dec = Decimal(str(p))
        sqrt2 = Decimal(2).sqrt()
        # Initial guess from asymptotic expansion
        t = (-Decimal(2) * p_dec.ln()).sqrt()
        z = t - (t.ln() + (Decimal(2) * PI_DEC).ln() / Decimal(2)) / t
        for _ in range(12):
            f = Decimal("0.5") * erfc_dec_large(z / sqrt2) - p_dec
            fp = -((-z * z / Decimal(2)).exp() / (Decimal(2) * PI_DEC).sqrt())
            z -= f / fp
        return float(-z)
    if p > 1.0 - 1e-4:
        return -norm_ppf(1.0 - p)
    if p < 0.5:
        return -norm_ppf(1.0 - p)
    q = 1.0 - p
    lo, hi = 0.0, 10.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        if norm_sf(mid) > q:
            lo = mid
        else:
            hi = mid
    x = 0.5 * (lo + hi)
    for _ in range(6):
        f = norm_sf(x) - q
        fp = -norm_pdf(x)
        if fp == 0.0:
            break
        x -= f / fp
    return x


def betacf(a, b, x):
    MAXIT = 500
    EPS = 1e-15
    FPMIN = 1e-300
    qab = a + b
    qap = a + 1.0
    qam = a - 1.0
    c = 1.0
    d = 1.0 - qab * x / qap
    if abs(d) < FPMIN:
        d = FPMIN
    d = 1.0 / d
    h = d
    for m in range(1, MAXIT + 1):
        m2 = 2 * m
        aa = m * (b - m) * x / ((qam + m2) * (a + m2))
        d = 1.0 + aa * d
        if abs(d) < FPMIN:
            d = FPMIN
        c = 1.0 + aa / c
        if abs(c) < FPMIN:
            c = FPMIN
        d = 1.0 / d
        h *= d * c
        aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2))
        d = 1.0 + aa * d
        if abs(d) < FPMIN:
            d = FPMIN
        c = 1.0 + aa / c
        if abs(c) < FPMIN:
            c = FPMIN
        d = 1.0 / d
        delta = d * c
        h *= delta
        if abs(delta - 1.0) < EPS:
            break
    return h


def betainc(a, b, x):
    if x <= 0.0:
        return 0.0
    if x >= 1.0:
        return 1.0
    bt = math.exp(
        math.lgamma(a + b) - math.lgamma(a) - math.lgamma(b)
        + a * math.log(x) + b * math.log(1.0 - x)
    )
    if x < (a + 1.0) / (a + b + 2.0):
        return bt * betacf(a, b, x) / a
    return 1.0 - bt * betacf(b, a, 1.0 - x) / b


def beta_ppf(p, a, b):
    lo, hi = 0.0, 1.0
    for _ in range(120):
        mid = 0.5 * (lo + hi)
        if betainc(a, b, mid) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def gammainc_p(a, x):
    if x <= 0.0:
        return 0.0
    if x < a + 1.0:
        ap = a
        term = 1.0 / a
        total = term
        for _ in range(500):
            ap += 1.0
            term *= x / ap
            total += term
            if abs(term) < abs(total) * 1e-15:
                break
        return total * math.exp(-x + a * math.log(x) - math.lgamma(a))
    else:
        FPMIN = 1e-300
        b = x + 1.0 - a
        c = 1.0 / FPMIN
        d = 1.0 / b
        h = d
        for i in range(1, 500):
            an = -i * (i - a)
            b += 2.0
            d = an * d + b
            if abs(d) < FPMIN:
                d = FPMIN
            c = b + an / c
            if abs(c) < FPMIN:
                c = FPMIN
            d = 1.0 / d
            delta = d * c
            h *= delta
            if abs(delta - 1.0) < 1e-15:
                break
        q = math.exp(-x + a * math.log(x) - math.lgamma(a)) * h
        return 1.0 - q


def t_pdf(x, df):
    c = math.exp(math.lgamma(0.5 * (df + 1.0)) - math.lgamma(0.5 * df)) / math.sqrt(df * math.pi)
    return c * (1.0 + x * x / df) ** (-0.5 * (df + 1.0))


def t_cdf(x, df):
    if x == 0.0:
        return 0.5
    u = df / (df + x * x)
    ib = betainc(0.5 * df, 0.5, u)
    return 1.0 - 0.5 * ib if x > 0.0 else 0.5 * ib


def t_ppf(p, df):
    if p == 0.5:
        return 0.0
    if p < 0.5:
        return -t_ppf(1.0 - p, df)
    lo, hi = 0.0, 1.0
    while t_cdf(hi, df) < p:
        hi *= 2.0
    for _ in range(120):
        mid = 0.5 * (lo + hi)
        if t_cdf(mid, df) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def chi2_cdf(x, df):
    return gammainc_p(0.5 * df, 0.5 * x)


def chi2_sf(x, df):
    return 1.0 - chi2_cdf(x, df)


def chi2_ppf(p, df):
    lo, hi = 0.0, max(1.0, df)
    while chi2_cdf(hi, df) < p:
        hi *= 2.0
    for _ in range(120):
        mid = 0.5 * (lo + hi)
        if chi2_cdf(mid, df) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def f_cdf(x, df1, df2):
    if x <= 0.0:
        return 0.0
    u = (df1 * x) / (df1 * x + df2)
    return betainc(0.5 * df1, 0.5 * df2, u)


def f_sf(x, df1, df2):
    if x <= 0.0:
        return 1.0
    u = df2 / (df1 * x + df2)
    return betainc(0.5 * df2, 0.5 * df1, u)


def f_ppf(p, df1, df2):
    lo, hi = 0.0, 1.0
    while f_cdf(hi, df1, df2) < p:
        hi *= 2.0
    for _ in range(120):
        mid = 0.5 * (lo + hi)
        if f_cdf(mid, df1, df2) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def nct_cdf(t, df, ncp):
    """Exact noncentral t CDF by high-resolution Simpson integration over chi-square."""
    # P(T <= t) = E_V[ Phi(t * sqrt(V/df) - ncp) ], V ~ chi2(df)
    # Substitute u = sqrt(V) -> V = u^2, dV = 2u du, density of u = 2u * chi2_pdf(u^2, df)
    if t == 0.0:
        return norm_cdf(-ncp)
    half_df = 0.5 * df
    log_c = math.log(2.0) - half_df * math.log(2.0) - math.lgamma(half_df)
    def integrand(u):
        if u <= 0.0:
            return 0.0
        log_f = log_c + (df - 1.0) * math.log(u) - 0.5 * u * u
        if log_f < -700:
            return 0.0
        return math.exp(log_f) * norm_cdf(t * u / math.sqrt(df) - ncp)
    # Peak of u is near sqrt(df - 1); integrate on [0, sqrt(df) + 12]
    b = math.sqrt(df) + 12.0
    N = 1200
    h = b / N
    total = integrand(0.0) + integrand(b)
    for i in range(1, N):
        total += (4 if i % 2 == 1 else 2) * integrand(i * h)
    return total * h / 3.0


def ncchi2_cdf(x, df, ncp):
    """Exact Poisson-weighted central chi-square series."""
    if x <= 0.0:
        return 0.0
    lam = 0.5 * ncp
    total = 0.0
    w = math.exp(-lam)
    for k in range(200):
        term = w * chi2_cdf(x, df + 2 * k)
        total += term
        if k > lam + 10 and term < 1e-16:
            break
        w *= lam / (k + 1)
    return total


def ncf_cdf(x, df1, df2, ncp):
    """Exact Poisson-weighted central F series."""
    if x <= 0.0:
        return 0.0
    lam = 0.5 * ncp
    total = 0.0
    w = math.exp(-lam)
    for k in range(200):
        # F_{df1+2k, df2}((df1/(df1+2k)) * x) = betainc((df1+2k)/2, df2/2, df1*x/(df1*x+df2))
        u = (df1 * x) / (df1 * x + df2)
        term = w * betainc(0.5 * (df1 + 2 * k), 0.5 * df2, u)
        total += term
        if k > lam + 10 and term < 1e-16:
            break
        w *= lam / (k + 1)
    return total


def studentized_range_cdf(q, k, df):
    """Exact studentized range CDF P(Q_{k,df} <= q) via 2D Simpson quadrature."""
    if q <= 0.0:
        return 0.0
    # P(Range of k N(0,1) <= w) = k * integral_{-inf}^{inf} phi(z) * (Phi(z+w) - Phi(z))^{k-1} dz
    def range_cdf(w):
        N_z = 240
        a_z, b_z = -8.0, 8.0
        hz = (b_z - a_z) / N_z
        s = 0.0
        for i in range(N_z + 1):
            z = a_z + i * hz
            wt = 1 if (i == 0 or i == N_z) else (4 if i % 2 == 1 else 2)
            diff = max(0.0, norm_cdf(z + w) - norm_cdf(z))
            s += wt * norm_pdf(z) * (diff ** (k - 1))
        return k * s * hz / 3.0

    # Integrate over s = sqrt(chi2_df / df): u = sqrt(chi2_df), w = q * u / sqrt(df)
    half_df = 0.5 * df
    log_c = math.log(2.0) - half_df * math.log(2.0) - math.lgamma(half_df)
    b = math.sqrt(df) + 10.0
    N_u = 200
    hu = b / N_u
    total = 0.0
    for i in range(1, N_u + 1):
        u = i * hu
        log_f = log_c + (df - 1.0) * math.log(u) - 0.5 * u * u
        if log_f < -700:
            continue
        wt = 1 if i == N_u else (4 if i % 2 == 1 else 2)
        total += wt * math.exp(log_f) * range_cdf(q * u / math.sqrt(df))
    return total * hu / 3.0


def solve_linear(A, b):
    n = len(b)
    M = [row[:] + [b[i]] for i, row in enumerate(A)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(M[r][col]))
        M[col], M[piv] = M[piv], M[col]
        diag = M[col][col]
        for j in range(col, n + 1):
            M[col][j] /= diag
        for r in range(n):
            if r != col:
                f = M[r][col]
                for j in range(col, n + 1):
                    M[r][j] -= f * M[col][j]
    return [M[i][n] for i in range(n)]


def mat_inv(A):
    n = len(A)
    cols = []
    for i in range(n):
        e = [1.0 if j == i else 0.0 for j in range(n)]
        cols.append(solve_linear(A, e))
    return [[cols[j][i] for j in range(n)] for i in range(n)]


def mat_mul(A, B):
    m, k, n = len(A), len(B), len(B[0])
    return [[sum(A[i][t] * B[t][j] for t in range(k)) for j in range(n)] for i in range(m)]


def ols_fit(X, y):
    n = len(y)
    p = len(X[0])
    Xd = [[Decimal(str(v)) for v in row] for row in X]
    yd = [Decimal(str(v)) for v in y]
    XtX = [[sum(Xd[k][i] * Xd[k][j] for k in range(n)) for j in range(p)] for i in range(p)]
    Xty = [sum(Xd[k][i] * yd[k] for k in range(n)) for i in range(p)]
    M = [XtX[i][:] + [Xty[i]] for i in range(p)]
    for col in range(p):
        piv = max(range(col, p), key=lambda r: abs(M[r][col]))
        M[col], M[piv] = M[piv], M[col]
        diag = M[col][col]
        for j in range(col, p + 1):
            M[col][j] /= diag
        for r in range(p):
            if r != col:
                f = M[r][col]
                for j in range(col, p + 1):
                    M[r][j] -= f * M[col][j]
    beta = [M[i][p] for i in range(p)]
    inv_cols = []
    for i in range(p):
        M2 = [XtX[r][:] + [Decimal(1 if r == i else 0)] for r in range(p)]
        for col in range(p):
            piv = max(range(col, p), key=lambda r: abs(M2[r][col]))
            M2[col], M2[piv] = M2[piv], M2[col]
            diag = M2[col][col]
            for j in range(col, p + 1):
                M2[col][j] /= diag
            for r in range(p):
                if r != col:
                    f = M2[r][col]
                    for j in range(col, p + 1):
                        M2[r][j] -= f * M2[col][j]
        inv_cols.append([M2[r][p] for r in range(p)])
    XtX_inv = [[inv_cols[j][i] for j in range(p)] for i in range(p)]
    yhat = [sum(Xd[i][j] * beta[j] for j in range(p)) for i in range(n)]
    rss = sum((yd[i] - yhat[i]) ** 2 for i in range(n))
    ybar = sum(yd) / Decimal(n)
    tss = sum((yd[i] - ybar) ** 2 for i in range(n))
    df_res = n - p
    mse = rss / Decimal(df_res)
    rmse = mse.sqrt()
    se = [(mse * XtX_inv[j][j]).sqrt() for j in range(p)]
    r2 = Decimal(1) - rss / tss
    adj_r2 = Decimal(1) - (rss / Decimal(df_res)) / (tss / Decimal(n - 1))
    return {
        "beta": [float(v) for v in beta],
        "se": [float(v) for v in se],
        "rss": float(rss),
        "tss": float(tss),
        "rmse": float(rmse),
        "r2": float(r2),
        "adj_r2": float(adj_r2),
        "df_res": df_res,
    }


def jacobi_eigen_sym(A):
    n = len(A)
    M = [row[:] for row in A]
    for _ in range(200):
        p, q, max_val = 0, 1, 0.0
        for i in range(n):
            for j in range(i + 1, n):
                if abs(M[i][j]) > max_val:
                    max_val = abs(M[i][j])
                    p, q = i, j
        if max_val < 1e-15:
            break
        diff = M[q][q] - M[p][p]
        if abs(diff) < 1e-30:
            t = 1.0
        else:
            phi = diff / (2.0 * M[p][q])
            t = 1.0 / (abs(phi) + math.sqrt(phi * phi + 1.0))
            if phi < 0:
                t = -t
        c = 1.0 / math.sqrt(1.0 + t * t)
        s = t * c
        tau = s / (1.0 + c)
        a_pq = M[p][q]
        M[p][p] -= t * a_pq
        M[q][q] += t * a_pq
        M[p][q] = M[q][p] = 0.0
        for r in range(n):
            if r != p and r != q:
                arp, arq = M[r][p], M[r][q]
                M[r][p] = M[p][r] = arp - s * (arq + tau * arp)
                M[r][q] = M[q][r] = arq + s * (arp - tau * arq)
    return sorted([M[i][i] for i in range(n)], reverse=True)


# ---------------------------------------------------------------------------
# Build complete Phase 1 + Phase 2 oracle
# ---------------------------------------------------------------------------
oracle = {}

# === PHASE 1 (with 2 oracle fixes: 60-digit norm_ppf(1e-12) and two-sided runs_test) ===
oracle["distributions"] = {
    "normal_0_1_pdf_0": norm_pdf(0.0),
    "normal_0_1_pdf_1.96": norm_pdf(1.96),
    "normal_0_1_cdf_1.96": norm_cdf(1.96),
    "normal_0_1_cdf_-6": norm_cdf(-6.0),
    "normal_0_1_q_0.975": norm_ppf(0.975),
    "normal_0_1_q_1e-12": norm_ppf(1e-12),
    "normal_100_15_cdf_130": norm_cdf(2.0),
    "normal_100_15_q_0.975": 100.0 + 15.0 * norm_ppf(0.975),
    "t_1_pdf_2": 1.0 / (math.pi * (1.0 + 4.0)),
    "t_1_cdf_1": 0.75,
    "t_1_q_1e-12": -1.0 / math.tan(math.pi * 1e-12),
    "t_2_cdf_2": 0.5 * (1.0 + 2.0 / math.sqrt(6.0)),
    "t_2_q_0.975": (2 * 0.975 - 1.0) / math.sqrt(2 * 0.975 * 0.025),
    "t_10_pdf_1.5": t_pdf(1.5, 10.0),
    "t_10_cdf_2.228138851986274": t_cdf(2.228138851986274, 10.0),
    "t_10_q_0.975": t_ppf(0.975, 10.0),
    "chi2_1_q_0.95": norm_ppf(0.975) ** 2,
    "chi2_2_cdf_4": 1.0 - math.exp(-2.0),
    "chi2_2_q_0.95": -2.0 * math.log(0.05),
    "chi2_10_q_0.95": chi2_ppf(0.95, 10.0),
    "f_2_2_cdf_3": 3.0 / 4.0,
    "f_2_2_q_0.95": 0.95 / 0.05,
    "f_4_12_cdf_3.2591667269012454": f_cdf(3.2591667269012454, 4.0, 12.0),
    "f_4_12_q_0.95": f_ppf(0.95, 4.0, 12.0),
    "weibull_2_10_cdf_5": 1.0 - math.exp(-(5.0 / 10.0) ** 2),
    "weibull_2_10_q_0.5": 10.0 * (math.log(2.0) ** 0.5),
    "beta_2_3_pdf_0.4": 12.0 * 0.4 * (0.6 ** 2),
    "beta_2_3_cdf_0.4": 6 * 0.4**2 - 8 * 0.4**3 + 3 * 0.4**4,
    "lognormal_1_0.5_cdf_3": norm_cdf((math.log(3.0) - 1.0) / 0.5),
    "lognormal_1_0.5_q_0.5": math.exp(1.0),
    "logistic_2_3_cdf_5": 1.0 / (1.0 + math.exp(-1.0)),
    "binom_10_0.3_pmf_3": math.comb(10, 3) * (0.3**3) * (0.7**7),
    "binom_10_0.3_cdf_3": sum(math.comb(10, k) * (0.3**k) * (0.7**(10 - k)) for k in range(4)),
    "pois_4.5_pmf_4": math.exp(-4.5) * (4.5**4) / math.factorial(4),
    "pois_4.5_cdf_4": sum(math.exp(-4.5) * (4.5**k) / math.factorial(k) for k in range(5)),
    "hyper_20_7_5_pmf_2": math.comb(7, 2) * math.comb(13, 3) / math.comb(20, 5),
    "hyper_20_7_5_cdf_2": sum(math.comb(7, k) * math.comb(13, 5 - k) / math.comb(20, 5) for k in range(3)),
}

# Quantiles 1..9
x_q = [1.0, 2.0, 4.0, 7.0, 11.0, 16.0, 22.0, 29.0]
def hf_quantile(xs, p, qtype):
    xs = sorted(xs)
    n = len(xs)
    if qtype == 1:
        return xs[max(0, min(n - 1, math.ceil(n * p) - 1))]
    elif qtype == 2:
        h = n * p + 0.5
        return 0.5 * (xs[max(0, min(n - 1, math.ceil(h - 0.5) - 1))] + xs[max(0, min(n - 1, math.floor(h + 0.5) - 1))])
    elif qtype == 3:
        h = n * p
        j = (int(math.floor(h)) if int(math.floor(h)) % 2 == 0 else int(math.ceil(h))) if abs(h - round(h)) == 0.5 else int(round(h))
        return xs[max(0, min(n - 1, j - 1))]
    h_map = {4: n * p, 5: n * p + 0.5, 6: (n + 1) * p, 7: (n - 1) * p + 1.0, 8: (n + 1.0 / 3.0) * p + 1.0 / 3.0, 9: (n + 0.25) * p + 0.375}
    h = h_map[qtype]
    if h <= 1.0:
        return xs[0]
    if h >= n:
        return xs[-1]
    j = int(math.floor(h))
    g = h - j
    return (1.0 - g) * xs[j - 1] + g * xs[j]

oracle["quantiles"] = {f"type_{t}": {"q25": hf_quantile(x_q, 0.25, t), "q50": hf_quantile(x_q, 0.50, t), "q75": hf_quantile(x_q, 0.75, t)} for t in range(1, 10)}
oracle["numacc"] = {"mean": 10000000.2, "sd": 0.1, "n": 101}

x_one = [10.2, 9.8, 10.5, 11.1, 9.9, 10.7, 10.3, 10.0, 10.8, 10.7]
m_one = sum(x_one) / len(x_one)
s_one = math.sqrt(sum((v - m_one) ** 2 for v in x_one) / (len(x_one) - 1))
se_one = s_one / math.sqrt(len(x_one))
t_one = (m_one - 10.0) / se_one
p_one = 2.0 * (1.0 - t_cdf(abs(t_one), len(x_one) - 1))
tcrit_one = t_ppf(0.975, len(x_one) - 1)
oracle["one_sample"] = {"n": 10, "mean": m_one, "sd": s_one, "se": se_one, "t": t_one, "df": 9, "p_two_sided": p_one, "ci_low": m_one - tcrit_one * se_one, "ci_high": m_one + tcrit_one * se_one}

g_a = [10.0, 10.5, 10.5, 11.0, 11.2, 10.8, 10.4, 10.6]
g_b = [12.0, 15.5, 11.0, 18.0, 14.0, 16.5, 10.5, 19.0, 13.5, 17.0, 12.5, 14.5]
n1, n2 = len(g_a), len(g_b)
m1, m2 = sum(g_a) / n1, sum(g_b) / n2
v1 = sum((v - m1) ** 2 for v in g_a) / (n1 - 1)
v2 = sum((v - m2) ** 2 for v in g_b) / (n2 - 1)
sp2 = ((n1 - 1) * v1 + (n2 - 1) * v2) / (n1 + n2 - 2)
t_pool = (m1 - m2) / math.sqrt(sp2 * (1.0 / n1 + 1.0 / n2))
t_welch = (m1 - m2) / math.sqrt(v1 / n1 + v2 / n2)
df_welch = (v1 / n1 + v2 / n2) ** 2 / ((v1 / n1) ** 2 / (n1 - 1) + (v2 / n2) ** 2 / (n2 - 1))
oracle["two_sample"] = {
    "mean_a": m1, "mean_b": m2, "diff_a_minus_b": m1 - m2, "sd_a": math.sqrt(v1), "sd_b": math.sqrt(v2),
    "student_t": t_pool, "student_df": 18, "student_p": 2.0 * (1.0 - t_cdf(abs(t_pool), 18)),
    "welch_t": t_welch, "welch_df": df_welch, "welch_p": 2.0 * (1.0 - t_cdf(abs(t_welch), df_welch)),
}

d1 = [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0]
d2 = [1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4]
diffs = [b - a for a, b in zip(d1, d2)]
md = sum(diffs) / len(diffs)
sd_d = math.sqrt(sum((v - md) ** 2 for v in diffs) / (len(diffs) - 1))
se_d = sd_d / math.sqrt(len(diffs))
t_pair = md / se_d
p_pair = 2.0 * (1.0 - t_cdf(abs(t_pair), 9))
tc_pair = t_ppf(0.975, 9)
oracle["paired"] = {"n": 10, "mean_diff": md, "sd_diff": sd_d, "se_diff": se_d, "t": t_pair, "df": 9, "p_two_sided": p_pair, "ci_low": md - tc_pair * se_d, "ci_high": md + tc_pair * se_d}

anova_g = {"A": [12.0, 14.0, 13.0, 15.0], "B": [18.0, 20.0, 19.0, 21.0, 17.0], "C": [14.0, 16.0, 15.0, 17.0, 15.0, 13.0]}
all_y = [v for grp in anova_g.values() for v in grp]
N_tot = len(all_y)
grand_m = sum(all_y) / N_tot
ss_b = sum(len(vs) * (sum(vs) / len(vs) - grand_m) ** 2 for vs in anova_g.values())
ss_w = sum(sum((v - sum(vs) / len(vs)) ** 2 for v in vs) for vs in anova_g.values())
ms_b, ms_w = ss_b / 2, ss_w / 12
F_val = ms_b / ms_w
paired_vals = sorted((v, k) for k, vs in anova_g.items() for v in vs)
ranks_kw, i, tie_sum = [], 0, 0
while i < N_tot:
    j = i
    while j + 1 < N_tot and paired_vals[j + 1][0] == paired_vals[i][0]:
        j += 1
    t_cnt = j - i + 1
    if t_cnt > 1:
        tie_sum += t_cnt ** 3 - t_cnt
    avg_r = 0.5 * (i + 1 + j + 1)
    for k_idx in range(i, j + 1):
        ranks_kw.append((avg_r, paired_vals[k_idx][1]))
    i = j + 1
r_sums = {k: sum(r for r, g in ranks_kw if g == k) for k in anova_g}
H_raw = (12.0 / (N_tot * (N_tot + 1))) * sum(r_sums[k] ** 2 / len(anova_g[k]) for k in anova_g) - 3.0 * (N_tot + 1)
H_adj = H_raw / (1.0 - tie_sum / (N_tot ** 3 - N_tot))
oracle["oneway_anova"] = {
    "ss_between": ss_b, "ss_within": ss_w, "df_between": 2, "df_within": 12,
    "ms_between": ms_b, "ms_within": ms_w, "F": F_val, "p": f_sf(F_val, 2, 12),
    "eta_sq": ss_b / (ss_b + ss_w), "omega_sq": (ss_b - 2 * ms_w) / (ss_b + ss_w + ms_w),
    "kw_H": H_adj, "kw_p": chi2_sf(H_adj, 2),
}

norris_x = [0.2,337.4,118.2,884.6,10.1,226.5,666.3,996.3,448.6,777.0,558.2,0.4,0.6,775.5,666.9,338.0,447.5,11.6,556.0,228.1,995.8,887.6,120.2,0.3,0.3,556.8,339.1,887.2,999.0,779.0,11.1,118.3,229.2,669.1,448.9,0.5]
norris_y = [0.1,338.8,118.1,888.0,9.2,228.1,668.5,998.5,449.1,778.9,559.2,0.3,0.1,778.1,668.8,339.3,448.9,10.8,557.7,228.3,998.0,888.8,119.6,0.3,0.6,557.6,339.3,888.0,998.5,778.9,10.2,117.6,228.9,668.4,449.2,0.2]
oracle["nist_norris"] = ols_fit([[1.0, x] for x in norris_x], norris_y)

longley_y = [60323,61122,60171,61187,63221,63639,64989,63761,66019,67857,68169,66513,68655,69564,69331,70551]
longley_X = [
    [1,83.0,234289,2356,1590,107608,1947],[1,88.5,259426,2325,1456,108632,1948],[1,88.2,258054,3682,1616,109773,1949],
    [1,89.5,284599,3351,1650,110929,1950],[1,96.2,328975,2099,3099,112075,1951],[1,98.1,346999,1932,3594,113270,1952],
    [1,99.0,365385,1870,3547,115094,1953],[1,100.0,363112,3578,3350,116219,1954],[1,101.2,397469,2904,3048,117388,1955],
    [1,104.6,419180,2822,2857,118734,1956],[1,108.4,442769,2936,2798,120445,1957],[1,110.8,444546,4681,2637,121950,1958],
    [1,112.6,482704,3813,2552,123366,1959],[1,114.2,502601,3931,2514,125368,1960],[1,115.7,518173,4806,2572,127852,1961],
    [1,116.9,554894,4007,2827,130081,1962],
]
oracle["nist_longley"] = ols_fit(longley_X, longley_y)
oracle["nist_wampler1"] = {"beta": [1.0] * 6, "rss": 0.0, "r2": 1.0}

hald_y = [78.5,74.3,104.3,87.6,95.9,109.2,102.7,72.5,93.1,115.9,83.8,113.3,109.4]
hald_x1 = [7,1,11,11,7,11,3,1,2,21,1,11,10]
hald_x2 = [26,29,56,31,52,55,71,31,54,47,40,66,68]
hald_x3 = [6,15,8,8,6,9,17,22,18,4,23,9,8]
hald_x4 = [60,52,20,47,33,22,6,44,22,26,34,12,12]
full_hald = ols_fit([[1, hald_x1[i], hald_x2[i], hald_x3[i], hald_x4[i]] for i in range(13)], hald_y)
best_sub_1_2 = ols_fit([[1, hald_x1[i], hald_x2[i]] for i in range(13)], hald_y)
oracle["hald_best_subsets"] = {
    "full_rss": full_hald["rss"], "full_r2": full_hald["r2"],
    "x1_x2_rss": best_sub_1_2["rss"], "x1_x2_r2": best_sub_1_2["r2"],
    "x1_x2_adj_r2": best_sub_1_2["adj_r2"],
    "x1_x2_cp": best_sub_1_2["rss"] / (full_hald["rss"] / full_hald["df_res"]) - (13 - 6),
}

# GLMs (Logistic & Poisson)
log_x = [-2.5,-2.1,-1.8,-1.5,-1.2,-0.9,-0.6,-0.3,-0.1,0.1,0.3,0.6,0.9,1.2,1.5,1.8,2.1,2.5,0.0,0.5]
log_y = [0,0,0,0,0,1,0,0,1,0,1,1,0,1,1,1,1,1,1,1]
b0, b1 = 0.0, 0.0
for _ in range(50):
    g0 = g1 = h00 = h01 = h11 = 0.0
    for x, y in zip(log_x, log_y):
        p = 1.0 / (1.0 + math.exp(-(b0 + b1 * x)))
        w = p * (1.0 - p)
        g0 += y - p; g1 += (y - p) * x; h00 += w; h01 += w * x; h11 += w * x * x
    det = h00 * h11 - h01 * h01
    b0 += (h11 * g0 - h01 * g1) / det
    b1 += (-h01 * g0 + h00 * g1) / det
ll_log = sum(y * math.log(1.0 / (1.0 + math.exp(-(b0 + b1 * x)))) + (1 - y) * math.log(1.0 - 1.0 / (1.0 + math.exp(-(b0 + b1 * x)))) for x, y in zip(log_x, log_y))
oracle["glm_logistic"] = {"beta0": b0, "beta1": b1, "se0": math.sqrt(h11 / det), "se1": math.sqrt(h00 / det), "loglik": ll_log, "deviance": -2.0 * ll_log, "aic": -2.0 * ll_log + 4.0}

pois_x = [0.0,0.5,1.0,1.5,2.0,2.5,3.0,3.5,4.0,4.5,5.0,5.5,6.0,6.5,7.0]
pois_y = [1,2,1,3,4,3,6,8,7,11,13,18,22,27,35]
b0, b1 = 0.0, 0.0
for _ in range(50):
    g0 = g1 = h00 = h01 = h11 = 0.0
    for x, y in zip(pois_x, pois_y):
        mu = math.exp(b0 + b1 * x)
        g0 += y - mu; g1 += (y - mu) * x; h00 += mu; h01 += mu * x; h11 += mu * x * x
    det = h00 * h11 - h01 * h01
    b0 += (h11 * g0 - h01 * g1) / det
    b1 += (-h01 * g0 + h00 * g1) / det
ll_pois = sum(y * (b0 + b1 * x) - math.exp(b0 + b1 * x) - math.lgamma(y + 1) for x, y in zip(pois_x, pois_y))
dev_pois = 2.0 * sum((y * math.log(y / math.exp(b0 + b1 * x)) if y > 0 else 0.0) - (y - math.exp(b0 + b1 * x)) for x, y in zip(pois_x, pois_y))
oracle["glm_poisson"] = {"beta0": b0, "beta1": b1, "se0": math.sqrt(h11 / det), "se1": math.sqrt(h00 / det), "loglik": ll_pois, "deviance": dev_pois, "aic": -2.0 * ll_pois + 4.0}

a, b, c, d = 12, 5, 4, 14
N_22, r1, r2, c1, c2 = 35, 17, 18, 16, 19
chi2_22 = N_22 * (a * d - b * c) ** 2 / (r1 * r2 * c1 * c2)
e_22 = [[r1 * c1 / N_22, r1 * c2 / N_22], [r2 * c1 / N_22, r2 * c2 / N_22]]
obs_22 = [[a, b], [c, d]]
g2_22 = 2.0 * sum(obs_22[i][j] * math.log(obs_22[i][j] / e_22[i][j]) for i in range(2) for j in range(2))
def hyper_p(x): return math.comb(r1, x) * math.comb(r2, c1 - x) / math.comb(N_22, c1)
p_obs = hyper_p(a)
p_fisher = sum(hyper_p(x) for x in range(max(0, c1 - r2), min(r1, c1) + 1) if hyper_p(x) <= p_obs * (1.0 + 1e-12))
oracle["contingency_2x2"] = {"pearson_chi2": chi2_22, "pearson_p": chi2_sf(chi2_22, 1), "lr_g2": g2_22, "lr_p": chi2_sf(g2_22, 1), "fisher_p": p_fisher, "odds_ratio": 8.4}

mendel_obs, mendel_p = [315, 108, 101, 32], [9/16, 3/16, 3/16, 1/16]
chi2_m = sum((o - 556 * p) ** 2 / (556 * p) for o, p in zip(mendel_obs, mendel_p))
oracle["goodness_of_fit"] = {"chi2": chi2_m, "df": 3, "p": chi2_sf(chi2_m, 3)}

strata = [(10, 5, 4, 11), (14, 6, 7, 13)]
mh_or = sum(a * d / (a + b + c + d) for a, b, c, d in strata) / sum(b * c / (a + b + c + d) for a, b, c, d in strata)
cmh_num = sum(a - (a + b) * (a + c) / (a + b + c + d) for a, b, c, d in strata)
cmh_var = sum((a + b) * (c + d) * (a + c) * (b + d) / (((a + b + c + d) ** 2) * (a + b + c + d - 1)) for a, b, c, d in strata)
oracle["stratified_cmh"] = {"mh_odds_ratio": mh_or, "cmh_chi2_nocorr": cmh_num**2 / cmh_var, "cmh_chi2_corr": (abs(cmh_num) - 0.5)**2 / cmh_var}

oracle["runs"] = {"runs": 2, "expected": 6.0, "p_fewer_exact": 2.0 / 252.0, "p_two_sided_exact": 4.0 / 252.0}

c_x = [1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0,11.0,12.0]
c_y = [2.1,3.9,6.2,7.8,10.5,11.4,14.2,15.8,18.1,19.5,22.4,23.9]
c_z = [5.0,4.2,6.1,5.5,8.0,7.2,9.5,8.8,11.2,10.4,13.0,12.1]
def cov_mat(cols):
    k, n = len(cols), len(cols[0])
    ms = [sum(c) / n for c in cols]
    return [[sum((cols[i][t] - ms[i]) * (cols[j][t] - ms[j]) for t in range(n)) / (n - 1) for j in range(k)] for i in range(k)]
S_xyz = cov_mat([c_x, c_y, c_z])
R_xyz = [[S_xyz[i][j] / math.sqrt(S_xyz[i][i] * S_xyz[j][j]) for j in range(3)] for i in range(3)]
r_xy, r_xz, r_yz = R_xyz[0][1], R_xyz[0][2], R_xyz[1][2]
oracle["multivariate"] = {
    "r_xy": r_xy, "r_xz": r_xz, "r_yz": r_yz,
    "partial_xy_given_z": (r_xy - r_xz * r_yz) / math.sqrt((1.0 - r_xz**2) * (1.0 - r_yz**2)),
    "pca_cor_eig": jacobi_eigen_sym(R_xyz), "pca_cov_eig": jacobi_eigen_sym(S_xyz),
}

items = [[4,5,3,2,5,4,3,1,5,4],[4,5,4,2,4,4,3,2,5,3],[3,4,3,1,5,3,2,1,4,4],[5,5,3,2,5,4,4,2,5,4]]
item_vars = [sum((v - sum(col)/10)**2 for v in col)/9 for col in items]
totals = [sum(items[j][i] for j in range(4)) for i in range(10)]
tot_var = sum((v - sum(totals)/10)**2 for v in totals)/9
oracle["item_analysis"] = {"cronbach_alpha": (4/3)*(1.0 - sum(item_vars)/tot_var)}

manova_data = {"G1": [(10,20),(11,22),(9,19),(10.5,21),(9.5,20.5)], "G2": [(15,25),(16,24),(14,26),(15.5,25.5),(14.5,24.5)], "G3": [(12,30),(13,32),(11,29),(12.5,31),(11.5,30.5)]}
all_m = [pt for pts in manova_data.values() for pt in pts]
gm1, gm2 = sum(p[0] for p in all_m)/15, sum(p[1] for p in all_m)/15
H_m, E_m = [[0.0,0.0],[0.0,0.0]], [[0.0,0.0],[0.0,0.0]]
for pts in manova_data.values():
    m_1, m_2 = sum(p[0] for p in pts)/5, sum(p[1] for p in pts)/5
    dm = [m_1 - gm1, m_2 - gm2]
    for i in range(2):
        for j in range(2): H_m[i][j] += 5 * dm[i] * dm[j]
    for p in pts:
        dp = [p[0] - m_1, p[1] - m_2]
        for i in range(2):
            for j in range(2): E_m[i][j] += dp[i] * dp[j]
EinvH = mat_mul(mat_inv(E_m), H_m)
tr_m, det_m = EinvH[0][0]+EinvH[1][1], EinvH[0][0]*EinvH[1][1]-EinvH[0][1]*EinvH[1][0]
disc = math.sqrt(max(0.0, tr_m*tr_m - 4*det_m))
lam1, lam2 = 0.5*(tr_m+disc), 0.5*(tr_m-disc)
oracle["manova"] = {"pillai": lam1/(1+lam1)+lam2/(1+lam2), "wilks": 1/((1+lam1)*(1+lam2)), "hotelling_lawley": lam1+lam2, "roy": lam1}

mp_t = [6,6,6,6,7,9,10,10,11,13,16,17,19,20,22,23,25,32,32,34,35]
mp_c = [0,0,0,1,0,1,0,1,1,0,0,1,1,1,0,0,1,1,1,1,1]
pl_t = [1,1,2,2,3,4,4,5,5,8,8,8,8,11,11,12,12,15,17,22,23]
all_surv = [(t, 1 - c, 1) for t, c in zip(mp_t, mp_c)] + [(t, 1, 0) for t in pl_t]
ev_times = sorted(set(t for t, e, _ in all_surv if e == 1))
O1 = E1 = V1 = 0.0
for t in ev_times:
    n1_at = sum(1 for tt, _, g in all_surv if g == 1 and tt >= t)
    n0_at = sum(1 for tt, _, g in all_surv if g == 0 and tt >= t)
    n_at = n1_at + n0_at
    d1_at = sum(1 for tt, e, g in all_surv if g == 1 and tt == t and e == 1)
    d_at = d1_at + sum(1 for tt, e, g in all_surv if g == 0 and tt == t and e == 1)
    O1 += d1_at; E1 += d_at * n1_at / n_at
    if n_at > 1: V1 += (n1_at * n0_at * d_at * (n_at - d_at)) / (n_at * n_at * (n_at - 1))
def cox_fit_1d(data, ties="efron"):
    beta = 0.0
    for _ in range(50):
        grad = hess = 0.0
        for t in ev_times:
            risk = [x for tt, _, x in data if tt >= t]
            died = [x for tt, e, x in data if tt == t and e == 1]
            d = len(died)
            S0 = sum(math.exp(beta*x) for x in risk); S1 = sum(x*math.exp(beta*x) for x in risk); S2 = sum(x*x*math.exp(beta*x) for x in risk)
            D0 = sum(math.exp(beta*x) for x in died); D1 = sum(x*math.exp(beta*x) for x in died); D2 = sum(x*x*math.exp(beta*x) for x in died)
            if ties == "breslow" or d == 1:
                grad += sum(died) - d*(S1/S0); hess += d*(S2/S0 - (S1/S0)**2)
            else:
                grad += sum(died)
                for j in range(d):
                    f = j/d; a0, a1, a2 = S0-f*D0, S1-f*D1, S2-f*D2
                    grad -= a1/a0; hess += a2/a0 - (a1/a0)**2
        beta += grad / hess
    return {"beta": beta, "hr": math.exp(beta), "se": 1.0/math.sqrt(hess)}
cox_e, cox_b = cox_fit_1d(all_surv, "efron"), cox_fit_1d(all_surv, "breslow")
mean_lnt = sum(math.log(t) for t in pl_t) / 21
lo, hi = 0.2, 5.0
for _ in range(120):
    mid = 0.5*(lo+hi)
    s0 = sum(t**mid for t in pl_t); s1 = sum((t**mid)*math.log(t) for t in pl_t)
    if 1.0/mid + mean_lnt - s1/s0 > 0: lo = mid
    else: hi = mid
wk = 0.5*(lo+hi)
oracle["survival"] = {
    "logrank_chi2": (O1-E1)**2/V1, "logrank_p": chi2_sf((O1-E1)**2/V1, 1),
    "km_placebo_median": 8.0,
    "cox_efron_beta": cox_e["beta"], "cox_efron_hr": cox_e["hr"], "cox_efron_se": cox_e["se"],
    "cox_breslow_beta": cox_b["beta"], "cox_breslow_hr": cox_b["hr"], "cox_breslow_se": cox_b["se"],
    "weibull_placebo_shape": wk, "weibull_placebo_scale": (sum(t**wk for t in pl_t)/21)**(1.0/wk),
}

spc_subgroups = [[10.02,9.98,10.05,10.01,9.99],[10.04,10.00,9.96,10.02,10.03],[9.95,10.01,10.03,9.98,9.98],[10.06,10.02,10.01,9.99,10.02],[9.97,9.99,10.00,10.04,10.00],[10.01,10.05,9.98,10.02,9.99],[9.96,9.97,10.02,10.01,9.99],[10.03,10.01,10.04,9.97,10.00],[9.98,10.00,10.02,10.03,9.97],[10.02,9.99,10.01,10.00,9.98]]
xbarbar = sum(sum(g)/5 for g in spc_subgroups)/10
rbar = sum(max(g)-min(g) for g in spc_subgroups)/10
d2_5, d3_5 = 2.325928947271078, 0.864081941092483
A2_5 = 3.0/(d2_5*math.sqrt(5))
all_spc = [v for g in spc_subgroups for v in g]
sd_spc = math.sqrt(sum((v-xbarbar)**2 for v in all_spc)/49)
oracle["quality"] = {
    "xbar_center": xbarbar, "xbar_ucl": xbarbar + A2_5*rbar,
    "pp": 0.2/(6*sd_spc), "ppk": min(10.1-xbarbar, xbarbar-9.9)/(3*sd_spc),
    "cpk_rbar": min(10.1-xbarbar, xbarbar-9.9)/(3*(rbar/d2_5)),
}
z_crit = norm_ppf(0.975)
ncp_z = 0.5*math.sqrt(32.0)
oracle["power"] = {"one_sample_z_power_n32": norm_cdf(ncp_z-z_crit)+norm_cdf(-ncp_z-z_crit), "one_sample_z_n_for_80pct": 32}

# ===========================================================================
# PHASE 2 ORACLE COMPUTATIONS
# ===========================================================================

# SUITE 12: Noncentral & Studentized-Range distributions
oracle["phase2_distributions"] = {
    # Noncentral t: at t=0, P(T <= 0) == Phi(-ncp) EXACTLY!
    "nct_10_1.5_cdf_0": norm_cdf(-1.5),
    "nct_10_1.5_cdf_2": nct_cdf(2.0, 10.0, 1.5),
    "nct_10_0_cdf_2": t_cdf(2.0, 10.0),
    # Noncentral chi-square: df=4, ncp=5.0 at x=10.0
    "ncchi2_4_5_cdf_10": ncchi2_cdf(10.0, 4.0, 5.0),
    # Noncentral F: df1=3, df2=12, ncp=6.0 at x=3.0
    "ncf_3_12_6_cdf_3": ncf_cdf(3.0, 3.0, 12.0, 6.0),
    # Studentized range: k=2 exact identity Q_{2,df} = sqrt(2)*|t_df|
    "q_2_10_cdf_3": 2.0 * t_cdf(3.0 / math.sqrt(2.0), 10.0) - 1.0,
    "q_2_10_q_0.95": math.sqrt(2.0) * t_ppf(0.975, 10.0),
    # Studentized range: k=4, df=12 at q=4.19866 (classic Tukey 95% critical value!)
    "q_4_12_cdf_4.19866": studentized_range_cdf(4.19866, 4, 12.0),
    # Exponential (mean=5 -> rate=0.2), Gamma(shape=2, scale=3), Log-logistic, Uniform, Triangular
    "gamma_2_3_cdf_6": 1.0 - (1.0 + 6.0 / 3.0) * math.exp(-6.0 / 3.0),
    "uniform_2_10_cdf_5": (5.0 - 2.0) / (10.0 - 2.0),
    "triangular_0_10_4_cdf_4": (4.0 - 0.0) / (10.0 - 0.0),  # (c-a)/(b-a) at mode c=4!
}

# SUITE 13: Mixed Models (REML exact closed forms!)
# 13a. Balanced Random-Intercept One-Way Model: 6 groups x 4 obs = 24
mm_groups = {
    "B1": [10.0, 11.0, 9.0, 10.0],   # mean 10.0
    "B2": [14.0, 15.0, 13.0, 14.0],  # mean 14.0
    "B3": [12.0, 13.0, 11.0, 12.0],  # mean 12.0
    "B4": [16.0, 17.0, 15.0, 16.0],  # mean 16.0
    "B5": [11.0, 12.0, 10.0, 11.0],  # mean 11.0
    "B6": [15.0, 16.0, 14.0, 15.0],  # mean 15.0
}
mm_all = [v for vs in mm_groups.values() for v in vs]
mm_mu = sum(mm_all) / len(mm_all)  # 13.0 exact!
mm_ssb = sum(4 * (sum(vs)/4 - mm_mu)**2 for vs in mm_groups.values())
mm_ssw = sum(sum((v - sum(vs)/4)**2 for v in vs) for vs in mm_groups.values())
mm_msb = mm_ssb / 5.0
mm_msw = mm_ssw / 18.0
mm_var_u = (mm_msb - mm_msw) / 4.0
mm_var_e = mm_msw
mm_icc = mm_var_u / (mm_var_u + mm_var_e)
mm_se_mu = math.sqrt(mm_msb / 24.0)

# 13b. Balanced Paired Mixed Model (8 subjects x 2 treatments = 16 obs)
# Y_{ij} = mu + beta*I(T2) + u_i + e_{ij}; exact REML for balanced crossover/paired!
sub_t1 = [10.0, 12.0, 14.0, 16.0, 11.0, 13.0, 15.0, 17.0]
sub_t2 = [13.2, 14.8, 17.4, 18.6, 14.1, 16.3, 17.7, 20.3]
diffs_mm = [b - a for a, b in zip(sub_t1, sub_t2)]
sums_mm = [a + b for a, b in zip(sub_t1, sub_t2)]
beta_t2 = sum(diffs_mm) / 8.0
var_diff = sum((d - beta_t2)**2 for d in diffs_mm) / 7.0
var_sum = sum((s - sum(sums_mm)/8.0)**2 for s in sums_mm) / 7.0
# In balanced 2-obs/subject: Var(y2-y1) = 2*sigma_e^2, Var(y1+y2) = 4*sigma_u^2 + 2*sigma_e^2
reml_var_e = 0.5 * var_diff
reml_var_u = 0.25 * (var_sum - var_diff)
reml_se_beta = math.sqrt(var_diff / 8.0)
reml_t_beta = beta_t2 / reml_se_beta
oracle["phase2_mixed"] = {
    "oneway_intercept": mm_mu,
    "oneway_se_intercept": mm_se_mu,
    "oneway_var_group": mm_var_u,
    "oneway_sd_group": math.sqrt(mm_var_u),
    "oneway_var_resid": mm_var_e,
    "oneway_sd_resid": math.sqrt(mm_var_e),
    "oneway_icc": mm_icc,
    "paired_beta_trt": beta_t2,
    "paired_se_trt": reml_se_beta,
    "paired_t_trt": reml_t_beta,
    "paired_F_trt": reml_t_beta ** 2,
    "paired_df_trt": 7.0,
    "paired_var_subj": reml_var_u,
    "paired_var_resid": reml_var_e,
}

# SUITE 14: Nonlinear Regression (Michaelis-Menten & Exponential) via Gauss-Newton
mm_x = [0.5, 1.0, 2.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0]
mm_y = [18.5, 31.2, 50.8, 72.1, 84.5, 92.0, 101.8, 108.5, 114.2, 117.6]
vmax, km = 120.0, 3.0
for _ in range(100):
    j00 = j01 = j11 = g0 = g1 = 0.0
    for x, y in zip(mm_x, mm_y):
        den = km + x
        f = vmax * x / den
        r = y - f
        d0 = x / den
        d1 = -vmax * x / (den * den)
        j00 += d0 * d0; j01 += d0 * d1; j11 += d1 * d1
        g0 += d0 * r; g1 += d1 * r
    det = j00 * j11 - j01 * j01
    dv = (j11 * g0 - j01 * g1) / det
    dk = (-j01 * g0 + j00 * g1) / det
    vmax += dv; km += dk
    if abs(dv) + abs(dk) < 1e-14:
        break
mm_rss = sum((y - vmax * x / (km + x)) ** 2 for x, y in zip(mm_x, mm_y))
mm_mse = mm_rss / (len(mm_x) - 2)
mm_se_v = math.sqrt(mm_mse * j11 / det)
mm_se_k = math.sqrt(mm_mse * j00 / det)

# Exponential: y = a * exp(b * x)
exp_x = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
exp_y = [2.05, 2.95, 4.48, 6.72, 10.15, 15.10, 22.85, 34.10, 51.40]
ea, eb = 2.0, 0.4
for _ in range(100):
    j00 = j01 = j11 = g0 = g1 = 0.0
    for x, y in zip(exp_x, exp_y):
        e = math.exp(eb * x)
        f = ea * e
        r = y - f
        d0 = e
        d1 = ea * x * e
        j00 += d0 * d0; j01 += d0 * d1; j11 += d1 * d1
        g0 += d0 * r; g1 += d1 * r
    det = j00 * j11 - j01 * j01
    da = (j11 * g0 - j01 * g1) / det
    db = (-j01 * g0 + j00 * g1) / det
    ea += da; eb += db
    if abs(da) + abs(db) < 1e-14:
        break
exp_rss = sum((y - ea * math.exp(eb * x)) ** 2 for x, y in zip(exp_x, exp_y))
oracle["phase2_nonlinear"] = {
    "mm_vmax": vmax, "mm_km": km, "mm_se_vmax": mm_se_v, "mm_se_km": mm_se_k, "mm_rss": mm_rss,
    "exp_a": ea, "exp_b": eb, "exp_rss": exp_rss,
}

# SUITE 15: Ordinal & Nominal Logistic Regression via exact Newton-Raphson
# 15a. Ordinal (3 ordered classes: 0="Low", 1="Mid", 2="High", N=24)
# Cumulative logit model: logit P(Y <= k | x) = alpha_k - beta * x  (or + beta*x; |beta| identical!)
ord_x = [-3.0,-2.5,-2.2,-1.8,-1.5,-1.2,-0.8,-0.5,-0.3,0.0,0.2,0.4,0.6,0.8,1.0,1.2,1.5,1.8,2.0,2.3,2.6,3.0,-0.1,0.9]
ord_y = [0,0,0,0,0,1,0,1,0,1,1,1,0,1,2,1,2,1,2,2,2,2,1,2]
# Parameters theta = [alpha0, alpha1, beta] where logit P(Y <= k) = alpha_k - beta * x
th = [-1.0, 1.0, 1.0]
def sig(z): return 1.0 / (1.0 + math.exp(-z))
def ord_ll(p):
    a0, a1, be = p
    ll = 0.0
    for x, y in zip(ord_x, ord_y):
        p0 = sig(a0 - be * x)
        p1 = sig(a1 - be * x)
        pr = p0 if y == 0 else (p1 - p0 if y == 1 else 1.0 - p1)
        ll += math.log(max(pr, 1e-300))
    return ll
# Numerical Hessian + Gradient Newton-Raphson to machine precision
for _ in range(40):
    eps = 1e-6
    f0 = ord_ll(th)
    g = [0.0]*3
    H = [[0.0]*3 for _ in range(3)]
    for i in range(3):
        tp = th[:]; tp[i] += eps
        tm = th[:]; tm[i] -= eps
        g[i] = (ord_ll(tp) - ord_ll(tm)) / (2*eps)
        H[i][i] = (ord_ll(tp) - 2*f0 + ord_ll(tm)) / (eps*eps)
        for j in range(i+1, 3):
            tpp = th[:]; tpp[i] += eps; tpp[j] += eps
            tpm = th[:]; tpm[i] += eps; tpm[j] -= eps
            tmp = th[:]; tmp[i] -= eps; tmp[j] += eps
            tmm = th[:]; tmm[i] -= eps; tmm[j] -= eps
            H[i][j] = H[j][i] = (ord_ll(tpp) - ord_ll(tpm) - ord_ll(tmp) + ord_ll(tmm)) / (4*eps*eps)
    # Maximize: step = -H^{-1} g
    negH = [[-H[i][j] for j in range(3)] for i in range(3)]
    step = solve_linear(negH, g)
    for i in range(3): th[i] += step[i]
    if sum(abs(s) for s in step) < 1e-12:
        break
cov_ord = mat_inv(negH)
ll_ord = ord_ll(th)

# 15b. Nominal (Multinomial) Logistic Regression (reference = class 0 "A", classes "B"=1, "C"=2)
nom_x = ord_x[:]
nom_y = ord_y[:]
# Params: [b0_1, b1_1, b0_2, b1_2]
pn = [0.0, 0.0, 0.0, 0.0]
for _ in range(40):
    g = [0.0]*4
    H = [[0.0]*4 for _ in range(4)]
    for x, y in zip(nom_x, nom_y):
        e1 = math.exp(pn[0] + pn[1]*x)
        e2 = math.exp(pn[2] + pn[3]*x)
        den = 1.0 + e1 + e2
        p1, p2 = e1/den, e2/den
        y1, y2 = (1.0 if y == 1 else 0.0), (1.0 if y == 2 else 0.0)
        g[0] += y1 - p1; g[1] += (y1 - p1)*x
        g[2] += y2 - p2; g[3] += (y2 - p2)*x
        w11, w22, w12 = p1*(1-p1), p2*(1-p2), -p1*p2
        xs = [1.0, x]
        for a_i in range(2):
            for b_i in range(2):
                H[a_i][b_i] += w11 * xs[a_i] * xs[b_i]
                H[2+a_i][2+b_i] += w22 * xs[a_i] * xs[b_i]
                H[a_i][2+b_i] += w12 * xs[a_i] * xs[b_i]
                H[2+a_i][b_i] += w12 * xs[a_i] * xs[b_i]
    step = solve_linear(H, g)
    for i in range(4): pn[i] += step[i]
    if sum(abs(s) for s in step) < 1e-12:
        break
ll_nom = 0.0
for x, y in zip(nom_x, nom_y):
    e1, e2 = math.exp(pn[0]+pn[1]*x), math.exp(pn[2]+pn[3]*x)
    den = 1.0 + e1 + e2
    pr = (1.0 if y==0 else (e1 if y==1 else e2)) / den
    ll_nom += math.log(pr)
cov_nom = mat_inv(H)
oracle["phase2_ordinal_nominal"] = {
    "ord_alpha0": th[0], "ord_alpha1": th[1], "ord_beta": th[2],
    "ord_se_beta": math.sqrt(cov_ord[2][2]), "ord_loglik": ll_ord, "ord_aic": -2*ll_ord + 6.0,
    "nom_b0_B": pn[0], "nom_b1_B": pn[1], "nom_b0_C": pn[2], "nom_b1_C": pn[3],
    "nom_se_b1_B": math.sqrt(cov_nom[1][1]), "nom_se_b1_C": math.sqrt(cov_nom[3][3]),
    "nom_loglik": ll_nom, "nom_aic": -2*ll_nom + 8.0,
}

# SUITE 16: Time Series (ACF, Ljung-Box, Classical Additive Decomposition, AR(1) exact MLE)
ts_ar = [
    10.2, 10.9, 11.4, 11.0, 10.5, 9.8, 9.5, 9.9, 10.6, 11.2,
    11.8, 11.5, 10.9, 10.1, 9.6, 9.3, 9.7, 10.4, 11.1, 11.6,
    11.2, 10.7, 10.0, 9.4, 9.8, 10.3, 10.8, 11.3, 11.0, 10.4
]
n_ts = len(ts_ar)
m_ts = sum(ts_ar) / n_ts
c0 = sum((v - m_ts)**2 for v in ts_ar)
acf = [sum((ts_ar[t]-m_ts)*(ts_ar[t-k]-m_ts) for t in range(k, n_ts)) / c0 for k in range(1, 5)]
lb_q4 = n_ts * (n_ts + 2) * sum(acf[k-1]**2 / (n_ts - k) for k in range(1, 5))

# Exact Gaussian AR(1) MLE with mean mu:
# log L(mu, phi, sigma2) = -n/2 log(2pi) - n/2 log(sigma2) + 0.5 log(1-phi^2) - 1/(2 sigma2) * S(mu, phi)
# where S(mu, phi) = (1-phi^2)(y_0-mu)^2 + sum_{t=1}^{n-1} ((y_t-mu) - phi*(y_{t-1}-mu))^2
def ar1_neg_profile_ll(phi):
    # Given phi, exact optimal mu minimizes S(mu, phi)
    w0 = 1.0 - phi*phi
    num = w0 * ts_ar[0] + (1.0 - phi) * sum(ts_ar[t] - phi*ts_ar[t-1] for t in range(1, n_ts))
    den = w0 + (n_ts - 1) * (1.0 - phi)**2
    mu = num / den
    S = w0 * (ts_ar[0] - mu)**2 + sum(((ts_ar[t] - mu) - phi*(ts_ar[t-1] - mu))**2 for t in range(1, n_ts))
    sig2 = S / n_ts
    ll = -0.5 * n_ts * (math.log(2*math.pi) + math.log(sig2) + 1.0) + 0.5 * math.log(1.0 - phi*phi)
    return -ll, mu, sig2

# Golden-section search for exact AR(1) phi in (-0.99, 0.99)
lo, hi = -0.99, 0.99
gr = (math.sqrt(5) - 1) / 2
for _ in range(120):
    c1 = hi - gr*(hi - lo); c2 = lo + gr*(hi - lo)
    if ar1_neg_profile_ll(c1)[0] < ar1_neg_profile_ll(c2)[0]: hi = c2
    else: lo = c1
phi_hat = 0.5*(lo + hi)
nll_ar1, mu_hat, sig2_hat = ar1_neg_profile_ll(phi_hat)
f1_ar1 = mu_hat + phi_hat * (ts_ar[-1] - mu_hat)
oracle["phase2_timeseries"] = {
    "acf1": acf[0], "acf2": acf[1], "acf3": acf[2],
    "ljung_box_q4": lb_q4,
    "ar1_phi": phi_hat, "ar1_mu": mu_hat, "ar1_sigma2": sig2_hat,
    "ar1_loglik": -nll_ar1, "ar1_forecast_1": f1_ar1,
    "decomp_seasonal": [-2.0, 1.0, 3.0, -2.0],
}

# SUITE 17: Bayesian Estimation & Bayes Factors
# 17a. Proportion: k=14, n=20
# Flat Beta(1,1) -> Beta(15,7); Jeffreys Beta(0.5,0.5) -> Beta(14.5, 6.5)
# 17b. Rate: total events = 25, total exposure = 10 -> Jeffreys Gamma(25.5, 10)
# 17c. One-sample JZS Bayes Factor (Rouder et al. 2009) on x_one (n=10, t=2.945284, df=9, r=sqrt(2)/2)
# Exact formula:
# BF10 = integral_0^inf (1 + n*g)^(-1/2) * (1 + t^2 / (df*(1 + n*g)))^(-(df+1)/2) * pi_g(g) dg
#        / (1 + t^2/df)^(-(df+1)/2)
# where g ~ Inverse-Gamma(1/2, r^2/2): pi(g) = (r / sqrt(2*pi)) * g^(-3/2) * exp(-r^2 / (2*g))
# Substitute u = 1/sqrt(g) -> g = 1/u^2, dg = -2 du / u^3 -> pi(g)|dg| = sqrt(2/pi)*r * exp(-0.5 * r^2 * u^2) du on u in (0, inf)!
r_jzs = math.sqrt(0.5)
df_jzs = 9.0
n_jzs = 10.0
t2_jzs = t_one * t_one
def jzs_bf10(t2, n, df, r):
    null_term = (1.0 + t2 / df) ** (-0.5 * (df + 1.0))
    def integ(u):
        if u <= 0.0:
            return 0.0
        g = 1.0 / (u * u)
        ng = n * g
        return math.sqrt(2.0 / math.pi) * r * math.exp(-0.5 * r * r * u * u) * ((1.0 + ng) ** (-0.5)) * ((1.0 + t2 / (df * (1.0 + ng))) ** (-0.5 * (df + 1.0)))
    # Integrate u from 1e-6 to 15/r (tail beyond 15/r is < 1e-48!)
    a_u, b_u = 1e-7, 15.0 / r
    N_u = 4000
    h = (b_u - a_u) / N_u
    s = integ(a_u) + integ(b_u)
    for i in range(1, N_u):
        s += (4 if i % 2 == 1 else 2) * integ(a_u + i * h)
    return (s * h / 3.0) / null_term

bf10_onesample = jzs_bf10(t2_jzs, n_jzs, df_jzs, r_jzs)
oracle["phase2_bayesian"] = {
    "prop_flat_mean": 15.0 / 22.0,
    "prop_flat_sd": math.sqrt(15.0 * 7.0 / (22.0 * 22.0 * 23.0)),
    "prop_flat_ci_lo": beta_ppf(0.025, 15.0, 7.0),
    "prop_flat_ci_hi": beta_ppf(0.975, 15.0, 7.0),
    "prop_jeffreys_mean": 14.5 / 21.0,
    "mean_jeffreys_mean": m_one,
    "mean_jeffreys_ci_lo": m_one - tcrit_one * se_one,
    "mean_jeffreys_ci_hi": m_one + tcrit_one * se_one,
    "rate_jeffreys_mean": 25.5 / 10.0,
    "rate_jeffreys_sd": math.sqrt(25.5) / 10.0,
    "bf10_onesample": bf10_onesample,
    "log_bf10_onesample": math.log(bf10_onesample),
}

# SUITE 18: Adversarial Edge Cases
# 18a. n=2 one-sample t-test: [10.0, 12.0] vs 10.0 -> mean=11, sd=sqrt(2), se=1, t=1, df=1, p=0.5 EXACT!
# 18b. Extreme scale 1e100 & 1e-100: [1, 2, 3, 4, 5] * scale -> mean = 3*scale, sd = sqrt(2.5)*scale
oracle["phase2_adversarial"] = {
    "n2_t": 1.0,
    "n2_df": 1.0,
    "n2_p": 0.5,
    "scale_1e100_mean": 3.0e100,
    "scale_1e100_sd": math.sqrt(2.5) * 1e100,
    "scale_1e_100_mean": 3.0e-100,
    "scale_1e_100_sd": math.sqrt(2.5) * 1e-100,
}

# Written only when run as a script: build_oracle_p3.py and
# build_oracle_complete.py import the helper functions above, and importing
# must not rewrite the committed reference file.
if __name__ == "__main__":
    out_dir = Path(__file__).resolve().parent
    (out_dir / "reference_oracle.json").write_text(json.dumps(oracle, indent=2))
    print("Wrote Phase 1 + Phase 2 reference_oracle.json!")
    print("Phase 2 spot checks:")
    print("  normal_0_1_q_1e-12 :", oracle["distributions"]["normal_0_1_q_1e-12"])
    print("  nct(10,1.5) cdf(2) :", oracle["phase2_distributions"]["nct_10_1.5_cdf_2"])
    print("  ncchi2(4,5) cdf(10):", oracle["phase2_distributions"]["ncchi2_4_5_cdf_10"])
    print("  ncf(3,12,6) cdf(3) :", oracle["phase2_distributions"]["ncf_3_12_6_cdf_3"])
    print("  Q(4,12) cdf(4.1987):", oracle["phase2_distributions"]["q_4_12_cdf_4.19866"])
    print("  Mixed 1-way var_u, var_e, ICC:", oracle["phase2_mixed"]["oneway_var_group"], oracle["phase2_mixed"]["oneway_var_resid"], oracle["phase2_mixed"]["oneway_icc"])
    print("  MM Vmax, Km        :", oracle["phase2_nonlinear"]["mm_vmax"], oracle["phase2_nonlinear"]["mm_km"])
    print("  Ord beta, ll       :", oracle["phase2_ordinal_nominal"]["ord_beta"], oracle["phase2_ordinal_nominal"]["ord_loglik"])
    print("  Nom b1_B, b1_C, ll :", oracle["phase2_ordinal_nominal"]["nom_b1_B"], oracle["phase2_ordinal_nominal"]["nom_b1_C"], oracle["phase2_ordinal_nominal"]["nom_loglik"])
    print("  AR(1) phi, mu, ll  :", oracle["phase2_timeseries"]["ar1_phi"], oracle["phase2_timeseries"]["ar1_mu"], oracle["phase2_timeseries"]["ar1_loglik"])
    print("  JZS BF10 (1-sample):", oracle["phase2_bayesian"]["bf10_onesample"])
