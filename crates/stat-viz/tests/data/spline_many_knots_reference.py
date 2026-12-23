"""Reference values for `spline_many_knots.rs`: the cubic smoothing spline of
5,000 points with normally distributed x, solved exactly.

The spline minimizes sum (y_i - g(x_i))^2 + lambda * int g''^2 on x scaled to
[0, 1] (the graph builder's relative lambda). It is computed here from the
Reinsch form (Green & Silverman 1994, section 2.3.3) on every distinct x, in
50-digit arithmetic with mpmath, so it carries none of the round-off that the
ill-conditioned double-precision system suffers with thousands of x.

The data come from the SplitMix64 generator (Steele, Lea & Flood 2014) with
seed 2026, turned into normal draws by the Box-Muller transform; the test
rebuilds them the same way. Run: python3 spline_many_knots_reference.py
"""
import math
import mpmath as mp

mp.mp.dps = 50
MASK = (1 << 64) - 1


def splitmix(seed):
    state = seed
    while True:
        state = (state + 0x9E3779B97F4A7C15) & MASK
        z = state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        yield (z ^ (z >> 31)) >> 11


def data(n):
    g = splitmix(2026)
    unit = lambda: (next(g) + 0.5) / 2.0**53
    xs, ys = [], []
    for _ in range(n):
        u1, u2, u3, u4 = unit(), unit(), unit(), unit()
        x = math.sqrt(-2.0 * math.log(u1)) * math.cos(2.0 * math.pi * u2)
        e = math.sqrt(-2.0 * math.log(u3)) * math.cos(2.0 * math.pi * u4)
        xs.append(x)
        ys.append(math.sin(2.0 * x) + 0.3 * e)
    return xs, ys


def spline(xs, ys, lam, at):
    pairs = sorted(zip(xs, ys))
    t = [mp.mpf(p[0]) for p in pairs]
    v = [mp.mpf(p[1]) for p in pairs]
    n = len(t)
    rng = t[-1] - t[0]
    u = [(k - t[0]) / rng for k in t]
    h = [u[i + 1] - u[i] for i in range(n - 1)]
    m = n - 2
    q = lambda j: (1 / h[j], -1 / h[j] - 1 / h[j + 1], 1 / h[j + 1])
    # Symmetric pentadiagonal A = R + lam Q'Q, rows j with columns j-2..j+2.
    A = [[mp.mpf(0)] * 5 for _ in range(m)]
    for j in range(m):
        a = q(j)
        A[j][2] = (h[j] + h[j + 1]) / 3 + lam * (a[0] ** 2 + a[1] ** 2 + a[2] ** 2)
        if j + 1 < m:
            b = q(j + 1)
            off = h[j + 1] / 6 + lam * (a[1] * b[0] + a[2] * b[1])
            A[j][3] = off
            A[j + 1][1] = off
        if j + 2 < m:
            off = lam * a[2] * q(j + 2)[0]
            A[j][4] = off
            A[j + 2][0] = off
    rhs = [q(j)[0] * v[j] + q(j)[1] * v[j + 1] + q(j)[2] * v[j + 2] for j in range(m)]
    # Banded Gaussian elimination (A is positive definite: no pivoting).
    for j in range(m):
        for r in (1, 2):
            if j + r < m:
                f = A[j + r][2 - r] / A[j][2]
                for c in range(2 - r, 5 - r):
                    A[j + r][c] -= f * A[j][c + r]
                rhs[j + r] -= f * rhs[j]
    gam = [mp.mpf(0)] * m
    for j in reversed(range(m)):
        s = rhs[j]
        for c in (3, 4):
            k = j + c - 2
            if k < m:
                s -= A[j][c] * gam[k]
        gam[j] = s / A[j][2]
    g = v[:]
    for j in range(m):
        for k, coef in enumerate(q(j)):
            g[j + k] -= lam * coef * gam[j]
    gamma = [mp.mpf(0)] + gam + [mp.mpf(0)]
    out = []
    for x in at:
        uu = (mp.mpf(x) - t[0]) / rng
        i = max(i for i in range(n - 1) if u[i] <= uu)
        a, b, hh = uu - u[i], u[i + 1] - uu, h[i]
        val = (a * g[i + 1] + b * g[i]) / hh - a * b / 6 * ((1 + a / hh) * gamma[i + 1] + (1 + b / hh) * gamma[i])
        out.append(float(val))
    return out


if __name__ == "__main__":
    xs, ys = data(5000)
    at = [-2.0, -1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0]
    print("x range", min(xs), max(xs))
    for lam in (1e-3, 0.1):
        print(lam, [float(f"{v:.12g}") for v in spline(xs, ys, mp.mpf(lam), at)])
