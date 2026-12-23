//! Seeded reproducibility of the stochastic machine-learning routines: the
//! same seed gives bit-for-bit the same model (and, for the forest, whatever
//! the number of threads), and a different seed gives a different one, so
//! the seed really drives the randomness. Every repeated value is recorded in
//! the validation record (`stat_core::accuracy`) with an allowed error of 0.

use stat_core::Matrix;
use stat_core::accuracy::record_value;
use stat_core::rng::Rng;
use stat_predictive::{
    BoostOptions, CovarianceKernel, ElasticNetOptions, Feature, ForestOptions, GpOptions, NetworkOptions, NetworkTask,
    Target, TreeOptions, Value, fit_boosted, fit_elastic_net, fit_forest, fit_gaussian_process, fit_network, fit_tree,
    fold_assignment, random_roles,
};

/// Record and assert that a rerun reproduced every value exactly.
fn same(what: &str, rerun: &[f64], first: &[f64]) {
    assert_eq!(rerun.len(), first.len(), "{what}: lengths");
    for (i, (a, b)) in rerun.iter().zip(first).enumerate() {
        record_value(file!(), &format!("{what} (same seed) [{i}]"), *a, *b, 0.0);
        assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{what}[{i}]: {a} vs {b}");
    }
}

/// Assert that another seed changed at least one value.
fn differs(what: &str, other: &[f64], first: &[f64]) {
    assert!(other.iter().zip(first).any(|(a, b)| a != b), "{what}: another seed gave the same result");
}

/// 120 rows, four numeric predictors, a nonlinear response and a three-class
/// label from it.
fn data() -> (Vec<Vec<f64>>, Vec<f64>, Vec<usize>) {
    let mut rng = Rng::new(20_261_218);
    let x: Vec<Vec<f64>> = (0..120).map(|_| (0..4).map(|_| rng.next_f64() * 4.0 - 2.0).collect()).collect();
    let y: Vec<f64> = x.iter().map(|r| r[0].sin() * 2.0 + r[1] * r[2] + 0.3 * rng.normal()).collect();
    let class = y
        .iter()
        .map(|v| {
            if *v < -0.5 {
                0
            } else if *v < 1.0 {
                1
            } else {
                2
            }
        })
        .collect();
    (x, y, class)
}

fn features(x: &[Vec<f64>]) -> Vec<Feature> {
    (0..x[0].len()).map(|j| Feature::Numeric(x.iter().map(|r| r[j]).collect())).collect()
}

fn predictions(x: &[Vec<f64>], predict: impl Fn(&dyn Fn(usize) -> Value) -> Vec<f64>) -> Vec<f64> {
    x.iter().flat_map(|r| predict(&|j| Value::Number(r[j]))).collect()
}

#[test]
fn random_forest_repeats_with_its_seed_on_any_number_of_threads() {
    let (x, y, class) = data();
    let f = features(&x);
    let rows: Vec<usize> = (0..x.len()).collect();
    for (name, target) in [
        ("forest regression", Target::Regression(y.clone())),
        ("forest classification", Target::Classification { classes: class.clone(), n_classes: 3 }),
    ] {
        let fit = |seed: u64, threads: usize| {
            let options = ForestOptions {
                trees: 40,
                features_per_split: 2,
                sample_fraction: 0.8,
                seed,
                ..ForestOptions::default()
            };
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            let forest = pool.install(|| fit_forest(&f, &target, &rows, &options).unwrap());
            let mut out = predictions(&x, |v| forest.predict(v));
            out.extend(forest.oob_error_curve.iter().copied());
            out.extend(forest.impurity_importance(4));
            out
        };
        let first = fit(7, 1);
        same(&format!("{name}, 1 thread"), &fit(7, 1), &first);
        same(&format!("{name}, 4 threads"), &fit(7, 4), &first);
        differs(name, &fit(8, 4), &first);
    }
}

#[test]
fn tree_with_random_candidate_predictors_repeats_with_its_seed() {
    let (x, y, _) = data();
    let f = features(&x);
    let rows: Vec<usize> = (0..x.len()).collect();
    let fit = |seed: u64| {
        let options = TreeOptions { features_per_split: 1, min_split: 10, min_leaf: 4, seed, ..TreeOptions::default() };
        let tree = fit_tree(&f, &Target::Regression(y.clone()), &rows, &options).unwrap();
        predictions(&x, |v| vec![tree.nodes[tree.leaf_for(v, -1.0)].mean])
    };
    let first = fit(3);
    same("tree, one random predictor per split", &fit(3), &first);
    differs("tree, one random predictor per split", &fit(4), &first);
}

#[test]
fn boosted_trees_with_subsampling_repeat_with_their_seed() {
    let (x, y, _) = data();
    let f = features(&x);
    let train: Vec<usize> = (0..90).collect();
    let valid: Vec<usize> = (90..120).collect();
    let fit = |seed: u64| {
        let options = BoostOptions { rounds: 60, subsample: 0.6, seed, ..BoostOptions::default() };
        let b = fit_boosted(&f, &Target::Regression(y.clone()), &train, &valid, &options).unwrap();
        let mut out = predictions(&x, |v| b.predict(v));
        out.extend(b.validation_curve.iter().copied());
        out
    };
    let first = fit(11);
    same("boosted trees, 60% subsamples", &fit(11), &first);
    differs("boosted trees, 60% subsamples", &fit(12), &first);
}

#[test]
fn neural_network_starts_repeat_with_their_seed() {
    let (x, y, class) = data();
    let refs: Vec<&[f64]> = x.iter().map(Vec::as_slice).collect();
    for (name, task) in [
        ("neural network regression", NetworkTask::Regression { target: y.clone() }),
        ("neural network classification", NetworkTask::Classification { class: class.clone(), classes: 3 }),
    ] {
        let fit = |seed: u64| {
            let options =
                NetworkOptions { hidden: vec![4], starts: 2, max_iter: 300, seed, ..NetworkOptions::default() };
            let net = fit_network(&refs, &task, &options).unwrap();
            x.iter().flat_map(|r| net.predict(r)).collect::<Vec<f64>>()
        };
        let first = fit(5);
        same(name, &fit(5), &first);
        differs(name, &fit(6), &first);
    }
}

#[test]
fn gaussian_process_multistart_repeats_with_its_seed() {
    let (x, y, _) = data();
    let (x, y) = (x[..40].to_vec(), y[..40].to_vec());
    let fit = |seed: u64| {
        let options =
            GpOptions { kernel: CovarianceKernel::SquaredExponential, starts: 4, seed, ..GpOptions::default() };
        let gp = fit_gaussian_process(&x, &y, &options).unwrap();
        let mut out = gp.start_log_likelihoods.clone();
        out.push(gp.log_likelihood);
        out.extend(x.iter().flat_map(|r| {
            let (m, s) = gp.predict(r);
            [m, s]
        }));
        out
    };
    let first = fit(2);
    same("Gaussian process, 4 random starts", &fit(2), &first);
    differs("Gaussian process, 4 random starts", &fit(9), &first);
}

#[test]
fn elastic_net_cross_validation_folds_repeat_with_their_seed() {
    let (x, y, _) = data();
    let matrix = Matrix::from_rows(&x).unwrap();
    let fit = |seed: u64| {
        let options = ElasticNetOptions {
            alpha: 0.5,
            n_lambda: 30,
            lambda_min_ratio: None,
            folds: 5,
            seed,
            names: (0..4).map(|j| format!("x{j}")).collect(),
        };
        let path = fit_elastic_net(&matrix, &y, &options).unwrap();
        let mut out = path.cv_mse.clone();
        out.extend(path.cv_se.iter().copied());
        out.push(path.index_min as f64);
        out
    };
    let first = fit(21);
    same("elastic net cross-validation", &fit(21), &first);
    differs("elastic net cross-validation", &fit(22), &first);
}

#[test]
fn validation_roles_and_folds_repeat_with_their_seed() {
    let roles = |seed: u64| -> Vec<f64> {
        random_roles(200, 0.2, 0.1, seed).unwrap().iter().map(|r| f64::from(*r as u8)).collect()
    };
    let folds = |seed: u64| -> Vec<f64> { fold_assignment(200, 7, seed).unwrap().iter().map(|&f| f as f64).collect() };
    same("random validation roles", &roles(4), &roles(4));
    differs("random validation roles", &roles(5), &roles(4));
    same("k-fold assignment", &folds(4), &folds(4));
    differs("k-fold assignment", &folds(5), &folds(4));
}
