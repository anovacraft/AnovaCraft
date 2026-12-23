"""Reference values for model explanation (stat_predictive::explain).

Run from this folder with scikit-learn 1.10.0, shap 0.54.1 and NumPy:

    python3 explain_reference.py

Writes `explain_*.txt`, read by `tests/explain_reference.rs`:

* `explain_pdp.txt`: partial dependence and ICE curves of a fixed function
  of four predictors from `sklearn.inspection.partial_dependence`
  (method "brute", kind "both", grids given as `custom_values`);
* `explain_exact.txt`: exact interventional Shapley values of the same
  function from `shap.explainers.Exact` with an `Independent` masker over
  ten background rows;
* `explain_tree_*.txt`: path-dependent TreeSHAP values
  (`shap.TreeExplainer`, feature_perturbation "tree_path_dependent") of a
  scikit-learn regression tree, a classification tree (probability of
  class 1) and a five-tree random forest, with each tree's structure
  (children, split feature, threshold, cover = weighted rows, leaf value),
  so the Rust test rebuilds the same trees.
"""

import numpy as np
import shap
from sklearn.base import BaseEstimator, RegressorMixin
from sklearn.ensemble import RandomForestRegressor
from sklearn.inspection import partial_dependence
from sklearn.tree import DecisionTreeClassifier, DecisionTreeRegressor


def f(x):
    return 2 * x[:, 0] + x[:, 1] * x[:, 2] + np.sin(0.5 * x[:, 3]) - x[:, 0] * x[:, 3]


class Fixed(RegressorMixin, BaseEstimator):
    """An 'estimator' whose predictions are the fixed function f."""

    def fit(self, x, y=None):
        self.n_features_in_ = x.shape[1]
        self.fitted_ = True
        return self

    def predict(self, x):
        return f(np.asarray(x, dtype=float))


rng = np.random.default_rng(20261218)
n, p = 40, 4
X = rng.normal(size=(n, p)).round(4)
X[:, 2] = rng.integers(0, 3, size=n)  # a predictor with three values

fmt = lambda v: " ".join(repr(float(x)) for x in v)

with open("explain_pdp.txt", "w") as out:
    out.write("# rows x0 x1 x2 x3; grid j g...; average j a...; ice j i v...\n")
    for row in X:
        out.write(f"x {fmt(row)}\n")
    est = Fixed().fit(X)
    for j in range(p):
        grid = np.linspace(X[:, j].min(), X[:, j].max(), 7) if j != 2 else np.array([0.0, 1.0, 2.0])
        r = partial_dependence(est, X, [j], custom_values={j: grid}, method="brute", kind="both")
        out.write(f"grid {j} {fmt(r['grid_values'][0])}\n")
        out.write(f"average {j} {fmt(r['average'][0])}\n")
        for i, curve in enumerate(r["individual"][0]):
            out.write(f"ice {j} {i} {fmt(curve)}\n")

with open("explain_exact.txt", "w") as out:
    out.write("# background rows are x[0..10]; explained rows x[10..20]: base phi...\n")
    background = X[:10]
    explainer = shap.explainers.Exact(f, shap.maskers.Independent(background, max_samples=len(background)))
    e = explainer(X[10:20])
    for i in range(10):
        out.write(f"shap {10 + i} {float(e.base_values[i])!r} {fmt(e.values[i])}\n")

y = f(X) + rng.normal(scale=0.3, size=n)
cls = (y > np.median(y)).astype(int)


def write_tree(out, k, tree, scale=1.0, column=0):
    t = tree.tree_
    for node in range(t.node_count):
        value = t.value[node][0]
        if value.ndim == 0 or len(value) == 1:
            v = float(np.ravel(value)[0])
        else:
            v = float(value[column] / value.sum())
        out.write(
            f"node {k} {node} {t.children_left[node]} {t.children_right[node]} {t.feature[node]} "
            f"{float(t.threshold[node])!r} {float(t.weighted_n_node_samples[node])!r} {v * scale!r}\n"
        )


def tree_case(name, model, trees, column):
    explainer = shap.TreeExplainer(model, feature_perturbation="tree_path_dependent")
    values = explainer.shap_values(X[:12])
    expected = np.ravel(explainer.expected_value)
    if isinstance(values, list):
        values = values[column]
    elif values.ndim == 3:
        values = values[:, :, column]
    exp = expected[column] if len(expected) > 1 else expected[0]
    with open(f"explain_tree_{name}.txt", "w") as out:
        out.write("# node tree id left right feature threshold cover value; shap row expected phi...\n")
        for k, t in enumerate(trees):
            write_tree(out, k, t, column=column)
        for i in range(12):
            out.write(f"shap {i} {float(exp)!r} {fmt(values[i])}\n")


reg = DecisionTreeRegressor(max_depth=5, min_samples_leaf=2, random_state=0).fit(X, y)
tree_case("regression", reg, [reg], 0)
clf = DecisionTreeClassifier(max_depth=4, min_samples_leaf=2, random_state=0).fit(X, cls)
tree_case("classification", clf, [clf], 1)
forest = RandomForestRegressor(n_estimators=5, max_depth=4, random_state=0).fit(X, y)
tree_case("forest", forest, forest.estimators_, 0)
