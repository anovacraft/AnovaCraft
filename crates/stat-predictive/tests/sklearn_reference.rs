//! Deterministic machine-learning fits against scikit-learn 1.10.0 (see
//! `tests/data/sklearn_reference.py`): decision trees grown to the same
//! limits, support vector machines with fixed C and kernel, Gaussian
//! processes with fixed hyperparameters, partial least squares and the
//! elastic net at fixed (α, λ). Each comparison is recorded in the
//! validation record (`stat_core::accuracy`).

use stat_core::Matrix;
use stat_core::accuracy::record_value;
use stat_predictive::{
    CovarianceKernel, Feature, GaussianProcess, GpHyperparameters, Kernel, PlsAlgorithm, SvmOptions, Target,
    TreeOptions, Value, fit_elastic_net_at, fit_pls, fit_svc, fit_svr, fit_tree, log_marginal_likelihood,
};

/// A reference file: `(key, numbers, words)` per line, comments skipped.
fn read(name: &str) -> Vec<(String, Vec<f64>, Vec<String>)> {
    let path = format!("{}/tests/data/sk_{name}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut parts = l.split_whitespace();
            let key = parts.next().unwrap().to_string();
            let rest: Vec<String> = parts.map(str::to_string).collect();
            let nums = rest.iter().filter_map(|v| v.parse::<f64>().ok()).collect();
            (key, nums, rest)
        })
        .collect()
}

fn rows<'a>(file: &'a [(String, Vec<f64>, Vec<String>)], key: &str) -> Vec<&'a Vec<f64>> {
    file.iter().filter(|(k, _, _)| k == key).map(|(_, v, _)| v).collect()
}

fn word<'a>(file: &'a [(String, Vec<f64>, Vec<String>)], key: &str) -> &'a str {
    &file.iter().find(|(k, _, _)| k == key).unwrap().2[0]
}

/// Record and assert `|got − want| ≤ rel·(scale + |want|)`.
fn close(got: f64, want: f64, rel: f64, scale: f64, what: &str) {
    let allowed = rel * (scale + want.abs());
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: {got} vs {want}");
}

/// Training data `x … y` split into predictor rows and responses (the last
/// `responses` numbers of each line).
fn training(file: &[(String, Vec<f64>, Vec<String>)], responses: usize) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    rows(file, "x")
        .into_iter()
        .map(|v| {
            let p = v.len() - responses;
            (v[..p].to_vec(), v[p..].to_vec())
        })
        .unzip()
}

// ------------------------------------------------------------------ trees

fn check_tree(name: &str, classify: bool) {
    let file = read(name);
    let (x, y) = training(&file, 1);
    let n = x.len();
    let p = x[0].len();
    let settings = rows(&file, "settings")[0];
    let features: Vec<Feature> = (0..p).map(|j| Feature::Numeric(x.iter().map(|r| r[j]).collect())).collect();
    let target = if classify {
        Target::Classification { classes: y.iter().map(|v| v[0] as usize).collect(), n_classes: 3 }
    } else {
        Target::Regression(y.iter().map(|v| v[0]).collect())
    };
    let options = TreeOptions {
        min_split: settings[0] as usize,
        min_leaf: settings[1] as usize,
        max_depth: settings[2] as usize,
        max_surrogates: 0,
        ..TreeOptions::default()
    };
    let all: Vec<usize> = (0..n).collect();
    let tree = fit_tree(&features, &target, &all, &options).unwrap();
    // The grown tree: α below zero keeps every split, also those a
    // misclassification risk would prune at α = 0 (they change no row's
    // predicted class), which scikit-learn keeps.
    let grown = -1.0;
    let leaves = tree.leaves(grown);
    let want_leaves = rows(&file, "leaves")[0][0];
    close(leaves.len() as f64, want_leaves, 0.0, 0.0, &format!("{name} leaves"));
    // Every split: predictor, threshold and node size, in the same order.
    let mut splits: Vec<(usize, f64, usize)> = Vec::new();
    let mut stack = vec![0];
    while let Some(t) = stack.pop() {
        if let (Some((l, r)), false) = (tree.nodes[t].children, tree.is_leaf_at(t, grown)) {
            let s = tree.nodes[t].split.as_ref().unwrap();
            let threshold = match s.rule {
                stat_predictive::Rule::Below(v) | stat_predictive::Rule::AtLeast(v) => v,
                stat_predictive::Rule::Levels(_) => panic!("numeric split expected"),
            };
            splits.push((s.feature, threshold, tree.nodes[t].rows.len()));
            stack.push(l);
            stack.push(r);
        }
    }
    splits.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let want = rows(&file, "split");
    assert_eq!(splits.len(), want.len(), "{name}: number of splits");
    for (k, ((f, t, m), w)) in splits.iter().zip(&want).enumerate() {
        assert_eq!(*f, w[0] as usize, "{name}: split {k} predictor");
        close(*t, w[1], 1e-15, 1e-300, &format!("{name} split {k} threshold"));
        close(*m as f64, w[2], 0.0, 0.0, &format!("{name} split {k} rows"));
    }
    // Importance: impurity decrease per predictor, normalized to sum 1.
    let imp = tree.importance(p, grown);
    let total: f64 = imp.iter().sum();
    for (j, (a, b)) in imp.iter().zip(rows(&file, "importance")[0]).enumerate() {
        close(a / total, *b, 1e-10, 1e-3, &format!("{name} importance {j}"));
    }
    // Predictions at new points (mean, or class probabilities).
    for (i, v) in rows(&file, "predict").into_iter().enumerate() {
        let point = &v[..p];
        let leaf = tree.leaf_for(&|j| Value::Number(point[j]), grown);
        let node = &tree.nodes[leaf];
        if classify {
            for (k, (a, b)) in node.probabilities().iter().zip(&v[p..]).enumerate() {
                close(*a, *b, 1e-14, 1e-3, &format!("{name} prediction {i} P(class {k})"));
            }
        } else {
            close(node.mean, v[p], 1e-12, 1e-3, &format!("{name} prediction {i}"));
        }
    }
}

#[test]
fn regression_tree_matches_scikit_learn() {
    check_tree("tree_regression", false);
}

#[test]
fn classification_tree_matches_scikit_learn() {
    check_tree("tree_classification", true);
}

// ------------------------------------------------------------------ SVM

fn check_svm(name: &str) {
    let file = read(name);
    let (x, y) = training(&file, 1);
    let params = rows(&file, "params")[0];
    let (cost, gamma, degree, coef0, epsilon) = (params[0], params[1], params[2] as u32, params[3], params[4]);
    let kernel = match word(&file, "kernel") {
        "rbf" => Kernel::Rbf { gamma },
        "linear" => Kernel::Linear,
        _ => Kernel::Polynomial { degree, gamma, coef0 },
    };
    let options = SvmOptions { tolerance: 1e-12, ..SvmOptions::default() };
    let refs: Vec<&[f64]> = x.iter().map(Vec::as_slice).collect();
    let machine = if word(&file, "kind") == "svc" {
        let positive: Vec<bool> = y.iter().map(|v| v[0] == 1.0).collect();
        fit_svc(&refs, &positive, cost, kernel, &options).unwrap()
    } else {
        let z: Vec<f64> = y.iter().map(|v| v[0]).collect();
        fit_svr(&refs, &z, cost, epsilon, kernel, &options).unwrap()
    };
    assert!(machine.converged, "{name}: solver did not converge");
    close(-machine.rho, rows(&file, "intercept")[0][0], 1e-9, 1.0, &format!("{name} intercept"));
    close(machine.coef.len() as f64, rows(&file, "n_support")[0][0], 0.0, 0.0, &format!("{name} support vectors"));
    let mut dual = vec![0.0; x.len()];
    for (&i, &c) in machine.support_index.iter().zip(&machine.coef) {
        dual[i] = c;
    }
    for (i, (a, b)) in dual.iter().zip(rows(&file, "dual")[0]).enumerate() {
        close(*a, *b, 1e-8, cost, &format!("{name} dual coefficient {i}"));
    }
    let p = x[0].len();
    for (i, v) in rows(&file, "decision").into_iter().enumerate() {
        let got = machine.decision(&v[..p]);
        close(got, v[p], 1e-9, 1.0, &format!("{name} decision value {i}"));
        // LIBSVM's own, unpolished values carry about six digits.
        close(got, v[p + 1], 1e-5, 1.0, &format!("{name} decision value {i} (LIBSVM as stopped)"));
    }
}

#[test]
fn radial_svc_matches_scikit_learn() {
    check_svm("svc_rbf");
}

#[test]
fn linear_svc_matches_scikit_learn() {
    check_svm("svc_linear");
}

#[test]
fn polynomial_svc_matches_scikit_learn() {
    check_svm("svc_poly");
}

#[test]
fn radial_svr_matches_scikit_learn() {
    check_svm("svr_rbf");
}

// ------------------------------------------------------------------ GP

fn check_gp(name: &str) {
    let file = read(name);
    let (x, y) = training(&file, 1);
    let y: Vec<f64> = y.into_iter().map(|v| v[0]).collect();
    let kernel =
        if word(&file, "kernel") == "se" { CovarianceKernel::SquaredExponential } else { CovarianceKernel::Matern52 };
    let theta = rows(&file, "theta")[0];
    let d = x[0].len();
    let n = y.len() as f64;
    let m = y.iter().sum::<f64>() / n;
    let s = (y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / n).sqrt();
    let ys: Vec<f64> = y.iter().map(|v| (v - m) / s).collect();
    let (lml, _) = log_marginal_likelihood(&x, &ys, kernel, theta, None).unwrap();
    close(lml, rows(&file, "lml")[0][0], 1e-11, 1.0, &format!("{name} log marginal likelihood"));
    let gp =
        GaussianProcess::with_hyperparameters(&x, &y, kernel, GpHyperparameters::from_theta(theta, d, None), (m, s))
            .unwrap();
    for (i, v) in rows(&file, "predict").into_iter().enumerate() {
        let (pm, ps) = gp.predict(&v[..d]);
        // scikit-learn's standard deviation includes the white-noise term.
        let ps = (ps * ps + gp.noise_sd().powi(2)).sqrt();
        close(pm, v[d], 1e-10, 1.0, &format!("{name} predicted mean {i}"));
        close(ps, v[d + 1], 1e-9, 0.0, &format!("{name} predicted sd {i}"));
    }
}

#[test]
fn squared_exponential_gp_with_fixed_hyperparameters_matches_scikit_learn() {
    check_gp("gp_se_fixed");
}

#[test]
fn matern_gp_with_fixed_hyperparameters_matches_scikit_learn() {
    check_gp("gp_matern_fixed");
}

// ------------------------------------------------------------------ PLS

fn check_pls(name: &str, responses: usize) {
    let file = read(name);
    let (x, y) = training(&file, responses);
    let settings = rows(&file, "settings")[0];
    let (factors, scale) = (settings[0] as usize, settings[1] == 1.0);
    let p = x[0].len();
    let xc: Vec<Vec<f64>> = (0..p).map(|j| x.iter().map(|r| r[j]).collect()).collect();
    let yc: Vec<Vec<f64>> = (0..responses).map(|k| y.iter().map(|r| r[k]).collect()).collect();
    for algorithm in [PlsAlgorithm::Nipals, PlsAlgorithm::Simpls] {
        // SIMPLS differs from NIPALS for several responses beyond the first factor.
        if algorithm == PlsAlgorithm::Simpls && responses > 1 {
            continue;
        }
        let tag = format!("{name} {algorithm:?}");
        let fit = fit_pls(&xc, &yc, factors, scale, scale, algorithm).unwrap();
        for a in 1..=factors {
            let (b0, b) = fit.coefficients(a);
            let coef = rows(&file, &format!("coef{a}"))[0];
            for k in 0..responses {
                for j in 0..p {
                    close(b[j][k], coef[k * p + j], 1e-8, 1e-3, &format!("{tag} {a} factors coefficient {j},{k}"));
                }
                let want = rows(&file, &format!("intercept{a}"))[0][k];
                close(b0[k], want, 1e-8, 1.0, &format!("{tag} {a} factors intercept {k}"));
            }
            for (i, v) in rows(&file, &format!("predict{a}")).into_iter().enumerate() {
                for (k, got) in fit.predict(a, &v[..p]).iter().enumerate() {
                    close(*got, v[p + k], 1e-9, 1.0, &format!("{tag} {a} factors prediction {i},{k}"));
                }
            }
        }
        // NIPALS scores, up to the sign of each factor (SIMPLS normalizes
        // its scores differently).
        if algorithm == PlsAlgorithm::Simpls {
            continue;
        }
        for (a, want) in rows(&file, "scores").into_iter().enumerate() {
            let got = &fit.scores[a];
            let sign = if got.iter().zip(want).map(|(g, w)| g * w).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
            for (i, (g, w)) in got.iter().zip(want).enumerate() {
                close(sign * g, *w, 1e-8, 1.0, &format!("{tag} score {a},{i}"));
            }
        }
    }
}

#[test]
fn pls_one_response_matches_scikit_learn() {
    check_pls("pls1_scaled", 1);
}

#[test]
fn pls_three_responses_matches_scikit_learn() {
    check_pls("pls2_scaled", 3);
}

#[test]
fn pls_unscaled_matches_scikit_learn() {
    check_pls("pls2_unscaled", 3);
}

// ------------------------------------------------------------------ elastic net

fn check_enet(name: &str) {
    let file = read(name);
    let (x, y) = training(&file, 1);
    let y: Vec<f64> = y.into_iter().map(|v| v[0]).collect();
    let matrix = Matrix::from_rows(&x).unwrap();
    for v in rows(&file, "fit") {
        let (alpha, lambda) = (v[0], v[1]);
        let (b0, b, _) = fit_elastic_net_at(&matrix, &y, alpha, lambda).unwrap();
        let tag = format!("{name} α {alpha} λ {lambda}");
        close(b0, v[2], 1e-8, 1.0, &format!("{tag} intercept"));
        for (j, (got, want)) in b.iter().zip(&v[3..]).enumerate() {
            close(*got, *want, 1e-8, 1.0, &format!("{tag} coefficient {j}"));
        }
    }
}

#[test]
fn elastic_net_matches_scikit_learn() {
    check_enet("enet_n40");
}

#[test]
fn elastic_net_with_more_predictors_than_rows_matches_scikit_learn() {
    check_enet("enet_wide");
}
