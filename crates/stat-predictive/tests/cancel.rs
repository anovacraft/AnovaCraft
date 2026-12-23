//! Cancel stops every predictive fit: with a cancelled interrupt installed
//! (as the report's Cancel button does) each one returns `Cancelled`
//! instead of running to the end, also when it works on rayon's threads.

use stat_core::interrupt::{Interrupt, with};
use stat_core::{Matrix, StatError};
use stat_predictive::{
    ElasticNetOptions, Feature, GpOptions, Kernel, MarsOptions, NetworkOptions, NetworkTask, PlsAlgorithm, SvmOptions,
    SvmTask, Target, TreeOptions, TuningSplit, cross_validate_pls, fit_elastic_net, fit_gaussian_process, fit_mars,
    fit_network, fit_svc, fit_tree, tune,
};

fn data() -> (Vec<Vec<f64>>, Vec<f64>) {
    let x: Vec<Vec<f64>> = (0..40).map(|i| vec![f64::from(i) / 10.0, f64::from((i * 7) % 11)]).collect();
    let y = x.iter().map(|r| r[0].sin() + 0.1 * r[1]).collect();
    (x, y)
}

fn cancelled<T>(f: impl FnOnce() -> stat_core::Result<T>) -> bool {
    let i = Interrupt::new();
    i.cancel();
    matches!(with(i, f), Err(StatError::Cancelled))
}

#[test]
fn every_fit_stops_when_cancelled() {
    let (x, y) = data();
    let refs: Vec<&[f64]> = x.iter().map(Vec::as_slice).collect();
    let rows: Vec<usize> = (0..x.len()).collect();
    let features: Vec<Feature> = (0..2).map(|j| Feature::Numeric(x.iter().map(|r| r[j]).collect())).collect();
    let matrix = Matrix::from_rows(&x).unwrap();
    assert!(cancelled(|| fit_elastic_net(&matrix, &y, &ElasticNetOptions::new(1.0))), "elastic net");
    assert!(cancelled(|| fit_tree(&features, &Target::Regression(y.clone()), &rows, &TreeOptions::default())), "tree");
    assert!(cancelled(|| fit_mars(&features, &[false, false], &y, &rows, &MarsOptions::default())), "MARS");
    let positive: Vec<bool> = y.iter().map(|v| *v > 0.5).collect();
    assert!(cancelled(|| fit_svc(&refs, &positive, 1.0, Kernel::Linear, &SvmOptions::default())), "SVM");
    let task = SvmTask::Regression { target: y.clone(), epsilon: 0.1 };
    let split = TuningSplit::Holdout { train: (0..30).collect(), valid: (30..40).collect() };
    assert!(cancelled(|| tune(&refs, &task, &[(Kernel::Linear, 1.0)], &split, &SvmOptions::default())), "SVM tuning");
    assert!(cancelled(|| fit_gaussian_process(&x, &y, &GpOptions::default())), "Gaussian process");
    let net = NetworkTask::Regression { target: y.clone() };
    assert!(cancelled(|| fit_network(&refs, &net, &NetworkOptions::default())), "neural network");
    let columns: Vec<Vec<f64>> = (0..2).map(|j| x.iter().map(|r| r[j]).collect()).collect();
    let folds: Vec<usize> = (0..x.len()).map(|i| i % 4).collect();
    assert!(
        cancelled(|| cross_validate_pls(&columns, std::slice::from_ref(&y), &folds, 2, true, true, PlsAlgorithm::Nipals)),
        "PLS cross-validation"
    );
}
