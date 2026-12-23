"""Reference fits for `tests/sklearn_reference.rs`.

Deterministic fits in scikit-learn 1.10.0 (NumPy 2) of the same model, with
the same fixed settings, as AnovaCraft's routines:

* decision trees: `DecisionTreeRegressor` (squared error) and
  `DecisionTreeClassifier` (Gini), grown fully under the same
  `min_samples_split`, `min_samples_leaf` and `max_depth`, every predictor
  tried at every node (`max_features=None`); continuous predictors with no
  ties, so the best split is unique;
* support vector machines with fixed C, kernel and ε: `SVC` and `SVR`
  (LIBSVM, `shrinking=False`, `tol=1e-12`), so both solvers reach the
  unique dual optimum;
* Gaussian processes with fixed hyperparameters: `GaussianProcessRegressor`
  (`optimizer=None`, `normalize_y=True`);
* partial least squares: `PLSRegression` (NIPALS, `tol=1e-15`), one and
  three responses, scaled and unscaled;
* elastic net at fixed (α, λ): `ElasticNet` (`tol=1e-14`) on predictors
  standardized with divisor n, AnovaCraft's objective
  (1/2n)‖y − b₀ − Zb‖² + λ(α‖b‖₁ + (1 − α)/2‖b‖²).

Each case is written to `sk_<name>.txt` as lines `key v1 v2 ...`, numbers
printed with `repr` (shortest round-trip form). Run from this directory:

    python3 sklearn_reference.py
"""

import numpy as np
import sklearn
from sklearn.cross_decomposition import PLSRegression
from sklearn.gaussian_process import GaussianProcessRegressor
from sklearn.gaussian_process.kernels import RBF, ConstantKernel, Matern, WhiteKernel
from sklearn.linear_model import ElasticNet
from sklearn.metrics.pairwise import linear_kernel, polynomial_kernel, rbf_kernel
from sklearn.svm import SVC, SVR
from sklearn.tree import DecisionTreeClassifier, DecisionTreeRegressor

rng = np.random.default_rng(20261218)


def fmt(values):
    return " ".join(repr(float(v)) for v in np.ravel(values))


class Out:
    def __init__(self, name):
        self.name = name
        self.lines = [f"# scikit-learn {sklearn.__version__}, numpy {np.__version__}"]

    def put(self, key, *values):
        parts = [key]
        for v in values:
            parts.append(fmt(v) if not isinstance(v, str) else v)
        self.lines.append(" ".join(parts))

    def save(self):
        with open(f"sk_{self.name}.txt", "w") as f:
            f.write("\n".join(self.lines) + "\n")


# ---------------------------------------------------------------- trees
def assert_no_tied_splits(model, x, y, classify, min_leaf):
    """The best split of every node is unique (by brute force over every
    predictor and midpoint), so the tree does not depend on tie-breaking."""
    path = model.decision_path(x).toarray().astype(bool)
    t = model.tree_

    def loss(v):
        if len(v) == 0:
            return 0.0
        if classify:
            c = np.bincount(v, minlength=3) / len(v)
            return len(v) * (1 - (c**2).sum())
        return ((v - v.mean()) ** 2).sum()

    for node in range(t.node_count):
        if t.feature[node] < 0:
            continue
        xs, ys = x[path[:, node]], y[path[:, node]]
        gains = []
        for f in range(x.shape[1]):
            v = np.sort(np.unique(xs[:, f]))
            for a, b in zip(v[:-1], v[1:]):
                left = xs[:, f] < (a + b) / 2
                if left.sum() >= min_leaf and (~left).sum() >= min_leaf:
                    gains.append(loss(ys) - loss(ys[left]) - loss(ys[~left]))
        gains = np.sort(gains)[::-1]
        assert gains[0] - gains[1] > 1e-9 * abs(gains[0]), f"tied best split at node {node}"


def tree_case(name, classify, n, min_split, min_leaf, max_depth):
    # Multiples of 2⁻¹⁶ below 10: exact in single precision, which
    # scikit-learn's trees use for predictors, so both split at the same
    # midpoints.
    x = np.floor(rng.uniform(0, 10, size=(n, 3)) * 65536) / 65536
    if classify:
        score = np.sin(x[:, 0]) + 0.3 * x[:, 1] - 0.2 * x[:, 2] + rng.normal(0, 0.4, n)
        y = np.digitize(score, np.quantile(score, [1 / 3, 2 / 3]))
        model = DecisionTreeClassifier(
            criterion="gini", min_samples_split=min_split, min_samples_leaf=min_leaf, max_depth=max_depth,
            random_state=0,
        )
    else:
        y = (np.where(x[:, 0] > 4, 3.0, 0.0) + 0.5 * x[:, 1] + np.where(x[:, 2] < 2.5, -2.0, 0.0)
             + rng.normal(0, 0.5, n)).round(6)
        model = DecisionTreeRegressor(
            min_samples_split=min_split, min_samples_leaf=min_leaf, max_depth=max_depth, random_state=0,
        )
    model.fit(x, y)
    assert_no_tied_splits(model, x, y, classify, min_leaf)
    out = Out(name)
    out.put("settings", [min_split, min_leaf, max_depth])
    for row, target in zip(x, y):
        out.put("x", row, [target])
    t = model.tree_
    out.put("leaves", [model.get_n_leaves()])
    out.put("depth", [model.get_depth()])
    splits = [(t.feature[i], t.threshold[i], t.n_node_samples[i]) for i in range(t.node_count) if t.feature[i] >= 0]
    for f, thr, m in sorted(splits, key=lambda s: (s[0], s[1])):
        out.put("split", [f, thr, m])
    out.put("importance", model.feature_importances_)
    test = np.floor(rng.uniform(0, 10, size=(40, 3)) * 65536) / 65536
    pred = model.predict_proba(test) if classify else model.predict(test)
    for row, p in zip(test, pred):
        out.put("predict", row, np.atleast_1d(p))
    out.save()


tree_case("tree_regression", False, 300, 20, 7, 6)
tree_case("tree_classification", True, 300, 30, 12, 4)


# ---------------------------------------------------------------- SVM
def svm_case(name, kind, x, y, cost, kernel, gamma=None, degree=3, coef0=0.0, epsilon=0.1):
    common = dict(C=cost, kernel=kernel, degree=degree, coef0=coef0, tol=1e-12, shrinking=False, cache_size=200)
    if gamma is not None:
        common["gamma"] = gamma
    if kind == "svc":
        model = SVC(**common)
    else:
        model = SVR(epsilon=epsilon, **common)
    model.fit(x, y)
    if kernel == "rbf":
        gram = lambda a, b: rbf_kernel(a, b, gamma=gamma)
    elif kernel == "linear":
        gram = linear_kernel
    else:
        gram = lambda a, b: polynomial_kernel(a, b, degree=degree, gamma=gamma, coef0=coef0)
    # Dual coefficient per training row (zero for non-support rows), signed
    # so that a positive decision value means the class labelled 1.
    coef = np.zeros(len(y))
    coef[model.support_] = model.dual_coef_[0]
    raw_intercept = model.intercept_[0]
    raw_decision = lambda t: gram(t, x) @ coef + raw_intercept
    # LIBSVM stops at a violation of the optimality conditions of about
    # 3e-7 even with tol=1e-12, so its coefficients carry about six digits.
    # Polish them: keep its partition of the rows into free support vectors
    # (0 < |c| < C), bounded ones (|c| = C) and the rest, and solve the
    # optimality conditions exactly, f(xᵢ) = tᵢ on the free rows and Σ c = 0,
    # where tᵢ = yᵢ = ±1 (classification) or yᵢ ∓ ε by the sign of cᵢ
    # (regression). The polished solution satisfies them to rounding error.
    raw = coef.copy()
    k = gram(x, x)
    free = (np.abs(coef) > 1e-9 * cost) & (np.abs(coef) < cost * (1 - 1e-9))
    bound = np.abs(coef) >= cost * (1 - 1e-9)
    coef[bound] = np.sign(coef[bound]) * cost
    if kind == "svc":
        target = np.where(y == 1, 1.0, -1.0)
    else:
        target = y - epsilon * np.sign(coef)
    f_idx = np.flatnonzero(free)
    m = len(f_idx)
    a = np.zeros((m + 1, m + 1))
    a[:m, :m] = k[np.ix_(f_idx, f_idx)]
    a[:m, m] = 1.0
    a[m, :m] = 1.0
    rhs = np.zeros(m + 1)
    rhs[:m] = target[f_idx] - k[np.ix_(f_idx, np.flatnonzero(bound))] @ coef[bound]
    rhs[m] = -coef[bound].sum()
    solution = np.linalg.solve(a, rhs)
    coef[f_idx] = solution[:m]
    intercept = solution[m]
    # The polished free coefficients stay inside the box with their signs.
    assert np.all(np.abs(coef[f_idx]) < cost) and np.all(np.sign(coef[f_idx]) == np.sign(raw[f_idx]))
    out = Out(name)
    out.put("kind", kind)
    out.put("kernel", kernel)
    out.put("params", [cost, gamma if gamma is not None else 0.0, degree, coef0, epsilon])
    for row, t in zip(x, y):
        out.put("x", row, [t])
    out.put("intercept", [intercept])
    out.put("n_support", [len(model.support_)])
    out.put("dual", coef)
    test = rng.normal(0, 1.2, size=(30, x.shape[1]))
    exact = gram(test, x) @ coef + intercept
    for row, v, r in zip(test, exact, raw_decision(test)):
        out.put("decision", row, [v, r])
    out.save()


xs = rng.normal(0, 1, size=(60, 2))
ys = ((xs[:, 0] ** 2 + 0.6 * xs[:, 1] + rng.normal(0, 0.5, 60)) > 0.8).astype(int)
svm_case("svc_rbf", "svc", xs, ys, 2.0, "rbf", gamma=0.7)
svm_case("svc_linear", "svc", xs, ys, 0.5, "linear")
svm_case("svc_poly", "svc", xs, ys, 1.0, "poly", gamma=0.5, degree=3, coef0=1.0)
xr = rng.uniform(-2, 2, size=(50, 2))
yr = np.sin(xr[:, 0]) * 2 + 0.5 * xr[:, 1] + rng.normal(0, 0.2, 50)
svm_case("svr_rbf", "svr", xr, yr, 5.0, "rbf", gamma=0.4, epsilon=0.15)


# ---------------------------------------------------------------- GP, fixed hyperparameters
def gp_case(name, kernel_name, x, y, signal, scales, noise):
    base = RBF(scales, "fixed") if kernel_name == "se" else Matern(scales, "fixed", nu=2.5)
    kernel = ConstantKernel(signal, "fixed") * base + WhiteKernel(noise, "fixed")
    gp = GaussianProcessRegressor(kernel, alpha=1e-10, normalize_y=True, optimizer=None).fit(x, y)
    out = Out(name)
    out.put("kernel", kernel_name)
    out.put("theta", np.log([signal, *scales, noise]))
    for row, target in zip(x, y):
        out.put("x", row, [target])
    out.put("lml", [gp.log_marginal_likelihood_value_])
    test = rng.uniform(0, 1, size=(25, x.shape[1]))
    mean, sd = gp.predict(test, return_std=True)
    for row, m, s in zip(test, mean, sd):
        out.put("predict", row, [m, s])
    out.save()


xg = rng.uniform(0, 1, size=(35, 3))
yg = np.sin(5 * xg[:, 0]) + xg[:, 1] ** 2 - 0.5 * xg[:, 2] + rng.normal(0, 0.05, 35)
gp_case("gp_se_fixed", "se", xg, yg, 1.7, [0.3, 0.6, 1.4], 0.02)
gp_case("gp_matern_fixed", "matern", xg, yg, 0.8, [0.25, 0.9, 2.0], 0.005)


# ---------------------------------------------------------------- PLS
def pls_case(name, x, y, factors, scale):
    out = Out(name)
    out.put("settings", [factors, int(scale)])
    for row, target in zip(x, y):
        out.put("x", row, target)
    test = rng.normal(0, 1, size=(10, x.shape[1])) * x.std(axis=0) + x.mean(axis=0)
    for a in range(1, factors + 1):
        # scikit-learn stops NIPALS when the squared change of the weights is
        # below tol, so tol = 1e-30 runs it to machine precision.
        pls = PLSRegression(n_components=a, scale=scale, max_iter=5000, tol=1e-30).fit(x, y)
        # coef_: (responses, predictors) in original units; intercept_ is the
        # response mean (predictions centre X), so the intercept of the
        # equation in original units is intercept_ − coef_ · x̄.
        out.put(f"coef{a}", pls.coef_)
        out.put(f"intercept{a}", pls.intercept_ - pls.coef_ @ x.mean(axis=0))
        for row, p in zip(test, pls.predict(test)):
            out.put(f"predict{a}", row, np.atleast_1d(p))
        if a == factors:
            for k in range(a):
                out.put("scores", pls.x_scores_[:, k])
    out.save()


latent = rng.normal(0, 1, size=(30, 2))
xp = latent @ rng.normal(0, 1, size=(2, 8)) + rng.normal(0, 0.3, size=(30, 8)) + rng.uniform(-5, 5, 8)
xp[:, 3] *= 20.0
y1 = (latent @ np.array([1.5, -0.7]) + rng.normal(0, 0.2, 30))[:, None]
y3 = latent @ rng.normal(0, 1, size=(2, 3)) + rng.normal(0, 0.3, size=(30, 3)) + np.array([10.0, -2.0, 0.5])
pls_case("pls1_scaled", xp, y1, 4, True)
pls_case("pls2_scaled", xp, y3, 4, True)
pls_case("pls2_unscaled", xp, y3, 3, False)


# ---------------------------------------------------------------- elastic net
def enet_case(name, x, y, settings):
    n = len(y)
    mean = x.mean(axis=0)
    sd = x.std(axis=0)  # divisor n
    z = (x - mean) / sd
    out = Out(name)
    for row, target in zip(x, y):
        out.put("x", row, [target])
    for alpha, lam in settings:
        if alpha == 0:
            # ElasticNet does not accept l1_ratio = 0 reliably; ridge closed form.
            zc = z - z.mean(axis=0)
            b = np.linalg.solve(zc.T @ zc / n + lam * np.eye(z.shape[1]), zc.T @ (y - y.mean()) / n)
        else:
            m = ElasticNet(alpha=lam, l1_ratio=alpha, tol=1e-14, max_iter=10**7, fit_intercept=True)
            b = m.fit(z, y).coef_
        orig = b / sd
        intercept = y.mean() - orig @ mean
        out.put("fit", [alpha, lam, intercept], orig)
    out.save()


xe = rng.normal(0, 1, size=(40, 6)) @ np.triu(np.ones((6, 6))) * 0.5 + rng.uniform(-3, 3, 6)
ye = xe @ np.array([2.0, 0.0, -1.5, 0.0, 0.0, 0.7]) + rng.normal(0, 1.0, 40) + 4.0
enet_case("enet_n40", xe, ye, [(1.0, 0.05), (1.0, 0.4), (0.5, 0.2), (0.1, 1.0), (0.0, 0.3)])
xw = rng.normal(0, 1, size=(15, 25))
yw = xw[:, 0] * 3 - 2 * xw[:, 1] + rng.normal(0, 0.5, 15)
enet_case("enet_wide", xw, yw, [(1.0, 0.1), (0.5, 0.3), (0.9, 0.02)])

print("written")
