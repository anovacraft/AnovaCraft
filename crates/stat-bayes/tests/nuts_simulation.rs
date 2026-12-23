//! Simulation checks of the No-U-Turn sampler, recorded in the validation
//! record (`stat_core::accuracy`):
//!
//! * **Coverage and bias by simulation-based calibration** (Cook, Gelman &
//!   Rubin 2006, *JCGS* 15(3); Talts et al. 2018, arXiv:1804.06788): when the
//!   true parameters are drawn from the prior and the data from the model,
//!   central posterior intervals cover the truth with exactly their nominal
//!   probability, the posterior mean is unbiased for the truth on average,
//!   and the mean posterior variance equals the mean squared error of the
//!   posterior mean. A normal linear regression with an unknown scale (three
//!   parameters, one of them log σ) is simulated 1000 times.
//! * **Exact moments of a badly scaled, correlated target**: a bivariate
//!   normal with standard deviations 1 and 100 and correlation 0.95, whose
//!   means, standard deviations and quantiles are known exactly.
//! * **Seeded reproducibility**: the same seed gives the same draws, whatever
//!   the number of threads the chains run on.

use rayon::prelude::*;
use stat_bayes::diagnostics::diagnose;
use stat_bayes::nuts::{NutsSettings, Target, sample};
use stat_core::accuracy::record_value;
use stat_core::rng::Rng;
use stat_core::{ContinuousDistribution, Normal};

/// y = β₀ + β₁x + N(0, σ²), priors β ~ N(0, 1), log σ ~ N(−0.5, 0.4²).
struct Regression {
    x: Vec<f64>,
    y: Vec<f64>,
}

const LOG_SIGMA_PRIOR: (f64, f64) = (-0.5, 0.4);

impl Target for Regression {
    fn dim(&self) -> usize {
        3
    }
    fn log_density_gradient(&self, theta: &[f64], grad: &mut [f64]) -> f64 {
        let (b0, b1, ls) = (theta[0], theta[1], theta[2]);
        let (m, s) = LOG_SIGMA_PRIOR;
        let inv_var = (-2.0 * ls).exp();
        let mut lp = -0.5 * (b0 * b0 + b1 * b1) - 0.5 * ((ls - m) / s).powi(2);
        grad[0] = -b0;
        grad[1] = -b1;
        grad[2] = -(ls - m) / (s * s);
        let mut ss = 0.0;
        for (x, y) in self.x.iter().zip(&self.y) {
            let r = y - b0 - b1 * x;
            ss += r * r;
            grad[0] += r * inv_var;
            grad[1] += r * x * inv_var;
        }
        let n = self.x.len() as f64;
        lp += -n * ls - 0.5 * ss * inv_var;
        grad[2] += -n + ss * inv_var;
        lp
    }
}

fn draws_of(chains: &[stat_bayes::nuts::Chain], k: usize) -> Vec<f64> {
    chains.iter().flat_map(|c| c.draws.iter().map(move |d| d[k])).collect()
}

fn quantile(sorted: &[f64], p: f64) -> f64 {
    let h = (sorted.len() - 1) as f64 * p;
    let (lo, hi) = (h.floor() as usize, h.ceil() as usize);
    sorted[lo] + (h - lo as f64) * (sorted[hi] - sorted[lo])
}

#[test]
fn regression_posterior_intervals_have_nominal_coverage_and_no_bias() {
    const REPS: usize = 1000;
    let names = ["intercept", "slope", "log σ"];
    let x: Vec<f64> = (0..15).map(|i| -1.0 + 2.0 * i as f64 / 14.0).collect();
    // Per replicate and parameter: covered by the 50% and 90% intervals,
    // posterior mean − truth, posterior variance.
    let results: Vec<[(bool, bool, f64, f64); 3]> = (0..REPS)
        .into_par_iter()
        .map(|rep| {
            let mut rng = Rng::new(50_000 + rep as u64);
            let truth = [rng.normal(), rng.normal(), LOG_SIGMA_PRIOR.0 + LOG_SIGMA_PRIOR.1 * rng.normal()];
            let y = x.iter().map(|xi| truth[0] + truth[1] * xi + truth[2].exp() * rng.normal()).collect();
            let target = Regression { x: x.clone(), y };
            let settings =
                NutsSettings { chains: 2, warmup: 500, draws: 1000, seed: rep as u64, ..NutsSettings::default() };
            let chains = sample(&target, &settings).unwrap();
            std::array::from_fn(|k| {
                let mut d = draws_of(&chains, k);
                let n = d.len() as f64;
                let mean = d.iter().sum::<f64>() / n;
                let var = d.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0);
                d.sort_by(f64::total_cmp);
                let t = truth[k];
                let inside = |level: f64| {
                    let a = (1.0 - level) / 2.0;
                    quantile(&d, a) <= t && t <= quantile(&d, 1.0 - a)
                };
                (inside(0.5), inside(0.9), mean - t, var)
            })
        })
        .collect();
    let r = REPS as f64;
    for (k, name) in names.iter().enumerate() {
        for (level, covered) in
            [(0.5, results.iter().filter(|x| x[k].0).count()), (0.9, results.iter().filter(|x| x[k].1).count())]
        {
            let share = covered as f64 / r;
            // 3.5 binomial standard errors.
            let allowed = 3.5 * (level * (1.0 - level) / r).sqrt();
            record_value(
                file!(),
                &format!("NUTS calibration: {name} {level} interval coverage"),
                share,
                level,
                allowed,
            );
            assert!((share - level).abs() <= allowed, "{name}: {level} interval covers {share}");
        }
        let errors: Vec<f64> = results.iter().map(|x| x[k].2).collect();
        let bias = errors.iter().sum::<f64>() / r;
        let mse = errors.iter().map(|e| e * e).sum::<f64>() / r;
        let sd = (errors.iter().map(|e| (e - bias).powi(2)).sum::<f64>() / (r - 1.0)).sqrt();
        let allowed = 3.5 * sd / r.sqrt();
        record_value(file!(), &format!("NUTS calibration: {name} mean posterior-mean error"), bias, 0.0, allowed);
        assert!(bias.abs() <= allowed, "{name}: bias {bias} (allowed {allowed})");
        // Mean posterior variance against the mean squared error of the
        // posterior mean (equal in expectation); the ratio's sampling error
        // over 1000 replicates is about 4.5%.
        let mean_var = results.iter().map(|x| x[k].3).sum::<f64>() / r;
        let ratio = mse / mean_var;
        record_value(file!(), &format!("NUTS calibration: {name} MSE / mean posterior variance"), ratio, 1.0, 0.15);
        assert!((ratio - 1.0).abs() <= 0.15, "{name}: MSE / posterior variance {ratio}");
    }
}

/// N(μ, Σ) with sds 1 and 100 and correlation 0.95.
struct Correlated;

const MU: [f64; 2] = [3.0, -50.0];
const SD: [f64; 2] = [1.0, 100.0];
const RHO: f64 = 0.95;

impl Target for Correlated {
    fn dim(&self) -> usize {
        2
    }
    fn log_density_gradient(&self, theta: &[f64], grad: &mut [f64]) -> f64 {
        let z = [(theta[0] - MU[0]) / SD[0], (theta[1] - MU[1]) / SD[1]];
        let k = 1.0 / (1.0 - RHO * RHO);
        let q = k * (z[0] * z[0] - 2.0 * RHO * z[0] * z[1] + z[1] * z[1]);
        grad[0] = -k * (z[0] - RHO * z[1]) / SD[0];
        grad[1] = -k * (z[1] - RHO * z[0]) / SD[1];
        -0.5 * q
    }
}

#[test]
fn correlated_badly_scaled_normal_has_exact_moments() {
    let settings = NutsSettings { chains: 4, warmup: 1000, draws: 2500, seed: 31, ..NutsSettings::default() };
    let chains = sample(&Correlated, &settings).unwrap();
    let z95 = Normal::new(0.0, 1.0).unwrap().quantile(0.95).unwrap();
    for k in 0..2 {
        let per: Vec<Vec<f64>> = chains.iter().map(|c| c.draws.iter().map(|d| d[k]).collect()).collect();
        let diag = diagnose(&per);
        let mut all: Vec<f64> = per.concat();
        let n = all.len() as f64;
        let mean = all.iter().sum::<f64>() / n;
        let sd = (all.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
        all.sort_by(f64::total_cmp);
        let allowed = 4.0 * diag.mcse_mean;
        record_value(file!(), &format!("NUTS correlated normal: mean {k}"), mean, MU[k], allowed);
        assert!((mean - MU[k]).abs() <= allowed, "mean {k}: {mean} (allowed {allowed})");
        // The sd of the sd estimate is about sd/√(2 ESS); allow 4 of them.
        let allowed = 4.0 * SD[k] / (2.0 * diag.ess_bulk).sqrt();
        record_value(file!(), &format!("NUTS correlated normal: sd {k}"), sd, SD[k], allowed);
        assert!((sd - SD[k]).abs() <= allowed, "sd {k}: {sd} (allowed {allowed})");
        for (p, sign) in [(0.05, -1.0), (0.95, 1.0)] {
            let want = MU[k] + sign * z95 * SD[k];
            let got = quantile(&all, p);
            // Quantile MCSE ≈ √(p(1−p)/ESS_tail) / density at the quantile.
            let density = (-0.5 * z95 * z95).exp() / (SD[k] * (2.0 * std::f64::consts::PI).sqrt());
            let allowed = 4.0 * (p * (1.0 - p) / diag.ess_tail).sqrt() / density;
            record_value(file!(), &format!("NUTS correlated normal: {p} quantile {k}"), got, want, allowed);
            assert!((got - want).abs() <= allowed, "{p} quantile {k}: {got} vs {want} (allowed {allowed})");
        }
        assert!(diag.rhat < 1.01, "R̂ {}", diag.rhat);
    }
    let divergent = chains.iter().flat_map(|c| &c.divergent).filter(|&&d| d).count();
    record_value(file!(), "NUTS correlated normal: divergent transitions", divergent as f64, 0.0, 0.0);
    assert_eq!(divergent, 0);
}

#[test]
fn same_seed_gives_the_same_draws_on_any_number_of_threads() {
    let mut rng = Rng::new(77);
    let x: Vec<f64> = (0..15).map(|i| i as f64 / 7.0 - 1.0).collect();
    let y = x.iter().map(|xi| 0.5 + 1.2 * xi + 0.4 * rng.normal()).collect();
    let target = Regression { x, y };
    let settings = NutsSettings { chains: 4, warmup: 300, draws: 300, seed: 5, ..NutsSettings::default() };
    let run = |threads: usize| -> Vec<f64> {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        let chains = pool.install(|| sample(&target, &settings).unwrap());
        chains.iter().flat_map(|c| c.draws.iter().step_by(25).flatten().copied().chain([c.step_size])).collect()
    };
    let first = run(1);
    for (threads, again) in [(1, run(1)), (4, run(4))] {
        for (i, (a, b)) in again.iter().zip(&first).enumerate() {
            record_value(file!(), &format!("NUTS same seed, {threads} threads [{i}]"), *a, *b, 0.0);
            assert_eq!(a.to_bits(), b.to_bits(), "{threads} threads, value {i}");
        }
    }
    let other = sample(&target, &NutsSettings { seed: 6, ..settings.clone() }).unwrap();
    assert_ne!(other[0].draws[0], {
        let c = sample(&target, &settings).unwrap();
        c[0].draws[0].clone()
    });
}
