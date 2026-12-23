#!/usr/bin/env python3
"""Reference values for k-means from given starting centres: scikit-learn
KMeans (Lloyd's algorithm, n_init=1, tol=0) and R's kmeans(algorithm = "Lloyd")
(run by kmeans_reference.R, whose results this script merges when present).

Cases: Fisher's iris measurements (iris.csv) with k = 3 and k = 4 from given
rows, a poor start that needs many iterations, and a synthetic two-dimensional
set. Writes kmeans_reference.json for tests/kmeans_reference.rs.
"""
import json
import subprocess
from pathlib import Path

import numpy as np
import sklearn
from sklearn.cluster import KMeans

HERE = Path(__file__).resolve().parent
iris = np.loadtxt(HERE / "iris.csv", delimiter=",", skiprows=1)[:, :4]
rng = np.random.default_rng(20261218)
blobs = np.vstack([rng.normal(c, s, size=(n, 2)) for c, s, n in (((0, 0), 1.0, 40), ((4, 1), 1.2, 35), ((1, 5), 0.8, 30))])
blobs = np.round(blobs, 3)
cases = [
    ("iris_k3", iris, [0, 50, 100]),
    ("iris_k4", iris, [0, 25, 75, 125]),
    ("iris_poor_start", iris, [0, 1, 2]),
    ("blobs_k3", blobs, [0, 1, 2]),
]
out = {"tools": {"scikit-learn": sklearn.__version__, "numpy": np.__version__}, "cases": []}
for name, x, rows in cases:
    init = x[rows]
    km = KMeans(n_clusters=len(rows), init=init, n_init=1, algorithm="lloyd", tol=0.0, max_iter=1000).fit(x)
    out["cases"].append({
        "name": name, "points": x.tolist(), "start_rows": rows,
        "sklearn": {"centers": km.cluster_centers_.tolist(), "labels": km.labels_.tolist(),
                    "within_ss_total": float(km.inertia_), "iterations": int(km.n_iter_)},
    })
(HERE / "kmeans_reference.json").write_text(json.dumps(out, indent=1) + "\n")
# R's kmeans on the same cases (needs R), merged in
subprocess.run(["Rscript", str(HERE / "kmeans_reference.R")], check=True)
r = json.loads((HERE / "kmeans_reference_r.json").read_text())
(HERE / "kmeans_reference_r.json").unlink()
out["tools"]["R"] = r["R"]
for case, rc in zip(out["cases"], r["cases"]):
    case["r"] = rc
(HERE / "kmeans_reference.json").write_text(json.dumps(out, indent=1) + "\n")
