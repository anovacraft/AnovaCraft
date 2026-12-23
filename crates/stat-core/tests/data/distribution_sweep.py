"""Reference values for crates/stat-core/tests/distribution_sweep.rs.

A sweep of the distribution catalog (stat_core::catalog::Distribution) over
ordinary and extreme parameters and probabilities from 1e-300 to 1 - 1e-12,
computed with mpmath at 50 significant digits from the defining closed forms
and regularized incomplete gamma and beta functions. Every input is the exact
binary64 value the test passes, so the reference is the correctly rounded
answer for that input.

Each line: family | parameters (comma-separated) | kind | argument | reference
kind is cdf, sf (at x) or quantile (at p); numbers are written with 17
significant digits (shortest round trip is not needed: the test parses them).

    python3 distribution_sweep.py > distribution_sweep.txt   (needs mpmath, scipy)
"""
import os
import sys

import mpmath as mp
from scipy import stats

mp.mp.dps = 50
P = [1e-300, 1e-100, 1e-30, 1e-10, 1e-5, 0.01, 0.3, 0.5, 0.9, 0.999, 1 - 1e-6, 1 - 1e-12]
TINY = 2.2250738585072014e-308


def m(v):
    return mp.mpf(float(v))


def cont(name, params, cdf, sf, scipy_dist):
    positive = scipy_dist.support()[0] >= 0
    unit = positive and scipy_dist.support()[1] == 1
    out = []
    for p in P:
        pm = m(p)
        guess = scipy_dist.ppf(p) if p <= 0.5 else scipy_dist.isf(1 - p)
        print("  ", name, params, p, guess, file=sys.stderr, flush=True)
        if not (guess == guess) or abs(guess) == float("inf") or abs(guess) < 1e-290:
            continue
        try:
            if p <= 0.5:
                f = lambda x: mp.log(cdf(x)) - mp.log(pm)
            else:
                q = 1 - pm
                f = lambda x: mp.log(sf(x)) - mp.log(q)
            if unit:
                # Solve on the logit scale so a step never leaves (0, 1).
                lg = mp.log(mp.mpf(guess)) - mp.log1p(-mp.mpf(guess))
                x = 1 / (1 + mp.exp(-mp.findroot(lambda u: f(1 / (1 + mp.exp(-u))), lg, tol=mp.mpf(10) ** -45,
                                                 maxsteps=200)))
            elif guess > 0 and positive:
                # Solve in ln x so a secant step never leaves the support.
                x = mp.exp(mp.findroot(lambda u: f(mp.exp(u)), mp.log(guess), tol=mp.mpf(10) ** -45, maxsteps=200))
            else:
                x = mp.findroot(f, mp.mpf(guess), tol=mp.mpf(10) ** -45, maxsteps=200)
        except Exception:
            continue
        if isinstance(x, mp.mpc):
            if abs(x.imag) > abs(x.real) * mp.mpf(10) ** -40:
                continue
            x = x.real
        xf = float(x)
        if not (TINY < abs(xf) < 1e300):
            continue
        out.append((name, params, "quantile", p, x))
        xm = m(xf)
        c, s = cdf(xm), sf(xm)
        if c > mp.mpf(TINY):
            out.append((name, params, "cdf", xf, c))
        if s > mp.mpf(TINY):
            out.append((name, params, "sf", xf, s))
    return out


def lower_gamma(k, x):
    return mp.gammainc(k, 0, x, regularized=True)


def upper_gamma(k, x):
    return mp.gammainc(k, x, mp.inf, regularized=True)


def t_lower(nu):
    def cdf(x):
        tail = mp.betainc(nu / 2, mp.mpf(1) / 2, 0, nu / (nu + x * x), regularized=True) / 2
        return tail if x < 0 else 1 - tail
    return cdf


def t_upper(nu):
    return lambda x: t_lower(nu)(-x)


import sys


class Rows(list):
    def __iadd__(self, more):
        for fam, params, kind, arg, ref in more:
            print(f"{fam}|{','.join(repr(float(v)) for v in params)}|{kind}|{float(arg)!r}|{mp.nstr(ref, 20, strip_zeros=False)}", flush=True)
        if more:
            print(more[0][0], more[0][1], len(more), file=sys.stderr, flush=True)
        return self


rows = Rows()
CONTINUOUS = os.environ.get("SWEEP_ONLY") != "discrete"
if CONTINUOUS:
    for mu, sd in [(0, 1), (1e6, 1e-3)]:
        mu_, sd_ = m(mu), m(sd)
        rows += cont("normal", [mu, sd], lambda x: mp.ncdf((x - mu_) / sd_), lambda x: mp.ncdf((mu_ - x) / sd_),
                     stats.norm(mu, sd))
    for mu, s in [(0, 1), (2, 0.25)]:
        mu_, s_ = m(mu), m(s)
        rows += cont("lognormal", [mu, s, 0], lambda x: mp.ncdf((mp.log(x) - mu_) / s_),
                     lambda x: mp.ncdf((mu_ - mp.log(x)) / s_), stats.lognorm(s, scale=float(mp.exp(mu_))))
    for mean in [1, 1e-5, 1e5]:
        th = m(mean)
        rows += cont("exponential", [mean, 0], lambda x: -mp.expm1(-x / th), lambda x: mp.exp(-x / th),
                     stats.expon(scale=mean))
    for k in [0.01, 0.5, 1.3, 3, 50, 1e4]:
        k_ = m(k)
        rows += cont("gamma", [k, 1, 0], lambda x: lower_gamma(k_, x), lambda x: upper_gamma(k_, x), stats.gamma(k))
    for b, a in [(0.5, 1), (2, 10), (20, 1)]:
        b_, a_ = m(b), m(a)
        rows += cont("weibull", [b, a, 0], lambda x: -mp.expm1(-((x / a_) ** b_)), lambda x: mp.exp(-((x / a_) ** b_)),
                     stats.weibull_min(b, scale=a))
    rows += cont("logistic", [0, 1], lambda x: 1 / (1 + mp.exp(-x)), lambda x: 1 / (1 + mp.exp(x)), stats.logistic())
    rows += cont("smallest-extreme-value", [0, 1], lambda x: -mp.expm1(-mp.exp(x)), lambda x: mp.exp(-mp.exp(x)),
                 stats.gumbel_l())
    rows += cont("largest-extreme-value", [0, 1], lambda x: mp.exp(-mp.exp(-x)), lambda x: -mp.expm1(-mp.exp(-x)),
                 stats.gumbel_r())
    rows += cont("log-logistic", [0, 0.5, 0], lambda x: 1 / (1 + mp.exp(-mp.log(x) / mp.mpf(0.5))),
                 lambda x: 1 / (1 + mp.exp(mp.log(x) / mp.mpf(0.5))), stats.fisk(2))
    for a, b in [(0.5, 0.5), (2, 3), (0.01, 5), (50, 200), (1000, 1000)]:
        a_, b_ = m(a), m(b)
        rows += cont("beta", [a, b], lambda x: mp.betainc(a_, b_, 0, x, regularized=True),
                     lambda x: mp.betainc(a_, b_, x, 1, regularized=True), stats.beta(a, b))
    for nu in [0.5, 1, 2.5, 10, 1000, 1e8]:
        nu_ = m(nu)
        rows += cont("t", [nu], t_lower(nu_), t_upper(nu_), stats.t(nu))
    for k in [0.1, 1, 5, 100, 1e5]:
        h = m(k) / 2
        rows += cont("chi-square", [k], lambda x: lower_gamma(h, x / 2), lambda x: upper_gamma(h, x / 2), stats.chi2(k))
    for d1, d2 in [(1, 1), (3, 20), (0.5, 100), (100, 0.5), (1e4, 1e4)]:
        a_, b_ = m(d1), m(d2)
        rows += cont("f", [d1, d2], lambda x: mp.betainc(a_ / 2, b_ / 2, 0, a_ * x / (a_ * x + b_), regularized=True),
                     lambda x: mp.betainc(b_ / 2, a_ / 2, 0, b_ / (b_ + a_ * x), regularized=True), stats.f(d1, d2))

# Discrete families: P(X <= k), P(X > k) at whole numbers, and the smallest k
# with P(X <= k) >= p.
def discrete(name, params, cdf, sf, ks):
    out = []
    for k in ks:
        c, s = cdf(k), sf(k)
        if c > mp.mpf(TINY):
            out.append((name, params, "cdf", k, c))
        if s > mp.mpf(TINY):
            out.append((name, params, "sf", k, s))
    lo_k, hi_k = 0, int(10 * max(ks) + 100)
    for p in P:
        pm = m(p)
        if cdf(hi_k) < pm:
            continue
        a, b = lo_k, hi_k
        if cdf(a) >= pm:
            b = a
        while b - a > 1:
            mid = (a + b) // 2
            if cdf(mid) >= pm:
                b = mid
            else:
                a = mid
        out.append((name, params, "quantile", p, mp.mpf(b)))
    return out


def binom_cdf(n, q):
    return lambda k: mp.mpf(1) if k >= n else mp.betainc(n - k, k + 1, 0, 1 - q, regularized=True)


def binom_sf(n, q):
    return lambda k: mp.mpf(0) if k >= n else mp.betainc(k + 1, n - k, 0, q, regularized=True)


for n, q in [(10, 0.5), (1000, 0.001), (5000, 0.3)]:
    q_ = m(q)
    mean = n * q
    sd = (n * q * (1 - q)) ** 0.5
    ks = sorted({max(0, min(n, int(round(mean + z * sd)))) for z in [-8, -5, -2, -1, 0, 1, 2, 5, 8]} | {0, n})
    if n > 1000:  # keep k within ten standard deviations of the mean
        ks = [k for k in ks if abs(k - mean) < 10 * sd]
        rows += discrete("binomial", [n, q], binom_cdf(n, q_), binom_sf(n, q_), ks)
    else:
        rows += [r for r in discrete("binomial", [n, q], binom_cdf(n, q_), binom_sf(n, q_), ks)]
for mean in [0.001, 3, 1e5]:
    m_ = m(mean)
    sd = mean ** 0.5
    ks = sorted({max(0, int(round(mean + z * sd))) for z in [-8, -5, -2, -1, 0, 1, 2, 5, 8, 20]})
    rows += discrete("poisson", [mean], lambda k: upper_gamma(k + 1, m_), lambda k: lower_gamma(k + 1, m_), ks)


def hyper(N, K, n):
    def pmf(k):
        return mp.binomial(K, k) * mp.binomial(N - K, n - k) / mp.binomial(N, n)
    lo, hi = max(0, n - (N - K)), min(n, K)
    def cdf(k):
        return mp.fsum(pmf(j) for j in range(lo, min(k, hi) + 1))
    def sf(k):
        return mp.fsum(pmf(j) for j in range(k + 1, hi + 1))
    return cdf, sf, list(range(lo, hi + 1))


for N, K, n in [(50, 10, 8), (1000, 300, 200)]:
    cdf, sf, ks = hyper(N, K, n)
    if len(ks) > 40:
        ks = ks[::5] + [ks[-1]]
    rows += discrete("hypergeometric", [N, K, n], cdf, sf, ks)

