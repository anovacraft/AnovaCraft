//! Simulation checks of the bootstrap (`stat_inference::bootstrap`),
//! recorded in the validation record (`stat_core::accuracy`):
//!
//! * coverage of 90% percentile and BCa intervals for a mean over 1000
//!   simulated samples of 25, normal and exponential (Efron & Tibshirani
//!   1993, §14.3: BCa corrects the skewness the percentile interval misses);
//! * the bootstrap bias estimate of the plug-in variance (divisor n), whose
//!   expectation over samples is known exactly;
//! * seeded reproducibility: the same seed gives the same replicates,
//!   intervals and bias, on any number of threads.

use stat_core::accuracy::record_value;
use stat_core::rng::Rng;
use stat_inference::bootstrap::{BootstrapSummary, bootstrap_statistic};

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

fn plug_in_variance(x: &[f64]) -> f64 {
    let m = mean(x);
    x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / x.len() as f64
}

#[test]
fn percentile_and_bca_intervals_cover_the_mean() {
    const SAMPLES: usize = 1000;
    let r = SAMPLES as f64;
    for (skewed, truth) in [(false, 0.0), (true, 1.0)] {
        let shape = if skewed { "exponential" } else { "normal" };
        let mut rng = Rng::new(if skewed { 121 } else { 120 });
        let (mut pct, mut bca) = (0usize, 0usize);
        for t in 0..SAMPLES {
            let x: Vec<f64> =
                (0..25).map(|_| if skewed { -(1.0 - rng.next_f64()).ln() } else { rng.normal() }).collect();
            let s = bootstrap_statistic(&x, mean, 1000, t as u64, 0.9).unwrap();
            pct += usize::from(s.percentile.0 <= truth && truth <= s.percentile.1);
            let b = s.bca.unwrap();
            bca += usize::from(b.lower <= truth && truth <= b.upper);
        }
        // Binomial standard error ≈ 0.95%. Both intervals are first-order
        // accurate, so with n = 25 they fall a little short of 90% (the
        // percentile interval more so for skewed data): allowed 3.5 standard
        // errors plus a 2% (BCa) or 4% (percentile) small-sample shortfall.
        let se = (0.9 * 0.1 / r).sqrt();
        for (name, hits, shortfall) in [("percentile", pct, 0.04), ("BCa", bca, 0.02)] {
            let share = hits as f64 / r;
            let allowed = 3.5 * se + shortfall;
            record_value(
                file!(),
                &format!("bootstrap {name} 90% interval coverage of a mean, {shape} samples of 25"),
                share,
                0.9,
                allowed,
            );
            assert!((share - 0.9).abs() <= allowed, "{name} coverage {share} ({shape})");
        }
    }
}

#[test]
fn bias_estimate_of_the_plug_in_variance_has_its_known_expectation() {
    // For the plug-in variance v = Σ(x − x̄)²/n, the bootstrap bias estimate
    // has expectation −(n − 1)/n · v / n over resampling, and so
    // −(n − 1)σ²/n² over samples (Efron & Tibshirani §10.3).
    const SAMPLES: usize = 400;
    let (n, sigma2) = (20usize, 4.0);
    let mut rng = Rng::new(130);
    let bias: Vec<f64> = (0..SAMPLES)
        .map(|t| {
            let x: Vec<f64> = (0..n).map(|_| 2.0 * rng.normal()).collect();
            bootstrap_statistic(&x, plug_in_variance, 2000, 1000 + t as u64, 0.9).unwrap().bias
        })
        .collect();
    let r = SAMPLES as f64;
    let m = bias.iter().sum::<f64>() / r;
    let sd = (bias.iter().map(|b| (b - m).powi(2)).sum::<f64>() / (r - 1.0)).sqrt();
    let nf = n as f64;
    let want = -(nf - 1.0) * sigma2 / (nf * nf);
    let allowed = 3.5 * sd / r.sqrt();
    record_value(file!(), "bootstrap bias estimate of the plug-in variance, mean over 400 samples", m, want, allowed);
    assert!((m - want).abs() <= allowed, "mean bias estimate {m} vs {want} (allowed {allowed})");
}

fn summary_values(s: &BootstrapSummary) -> Vec<f64> {
    let b = s.bca.unwrap();
    vec![s.estimate, s.mean, s.bias, s.std_error, s.percentile.0, s.percentile.1, b.lower, b.upper, b.acceleration]
}

#[test]
fn same_seed_gives_the_same_summary_on_any_number_of_threads() {
    let mut rng = Rng::new(140);
    let x: Vec<f64> = (0..40).map(|_| (rng.normal() * 0.5).exp()).collect();
    let run = |seed: u64, threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| summary_values(&bootstrap_statistic(&x, mean, 4000, seed, 0.95).unwrap()))
    };
    let first = run(9, 1);
    for threads in [1, 4] {
        for (i, (a, b)) in run(9, threads).iter().zip(&first).enumerate() {
            record_value(file!(), &format!("bootstrap same seed, {threads} threads [{i}]"), *a, *b, 0.0);
            assert_eq!(a.to_bits(), b.to_bits(), "{threads} threads, value {i}");
        }
    }
    assert_ne!(run(10, 4)[1], first[1], "another seed gave the same replicates");
}
