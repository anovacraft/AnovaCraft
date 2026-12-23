//! Random-number battery: the app's generator ([`Rng`], SplitMix64) and the
//! catalogue's seeded draws, tested for the distributions they claim.
//!
//! 1. Known answer: the first outputs from seed 0 equal those of the
//!    reference SplitMix64 (Steele, Lea & Flood 2014; Vigna's `splitmix64.c`).
//! 2. Uniformity of `next_f64` (χ² on 1,024 cells and Kolmogorov–Smirnov on a
//!    million values), independence of successive pairs (χ² on a 64 × 64
//!    grid), and each byte and bit position of `next_u64`.
//! 3. Every family's `draws` against its own distribution function:
//!    Kolmogorov–Smirnov for continuous families, χ² with cells pooled to
//!    an expected count of at least 5 for discrete ones.
//!
//! Every test uses a fixed seed, so the p-values are the same on every run;
//! each must be at least 10⁻⁴ (with about 40 tests, a correct generator
//! fails one by chance with probability under 0.5%). When the validation
//! record is being kept (`ANOVACRAFT_VALIDATION_OUT`), the p-values are also
//! written to `rng-battery.tsv` next to it.

use stat_core::catalog::{Distribution, Family};
use stat_core::rng::Rng;

const ALPHA: f64 = 1e-4;

/// Upper tail of the χ² distribution with `df` degrees of freedom.
fn chi_square_p(stat: f64, df: f64) -> f64 {
    Distribution::new(Family::ChiSquared, &[df]).unwrap().sf(stat)
}

/// Asymptotic Kolmogorov p-value of the statistic `d` from `n` values, with
/// Stephens' (1970) small-sample correction.
fn ks_p(d: f64, n: usize) -> f64 {
    let rn = (n as f64).sqrt();
    let lambda = (rn + 0.12 + 0.11 / rn) * d;
    let mut sum = 0.0;
    for k in 1..=100 {
        let k = f64::from(k);
        let term = (-2.0 * k * k * lambda * lambda).exp();
        sum += if k as u32 % 2 == 1 { term } else { -term };
        if term < 1e-17 {
            break;
        }
    }
    (2.0 * sum).clamp(0.0, 1.0)
}

/// Kolmogorov–Smirnov statistic of `values` against the continuous `cdf`.
fn ks_statistic(values: &mut [f64], cdf: impl Fn(f64) -> f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len() as f64;
    let mut d: f64 = 0.0;
    for (i, &x) in values.iter().enumerate() {
        let f = cdf(x);
        d = d.max(f - i as f64 / n).max((i + 1) as f64 / n - f);
    }
    d
}

/// Pearson χ² of `observed` counts against `expected`, with neighbouring
/// cells pooled until each expected count is at least 5. Returns
/// (statistic, degrees of freedom).
fn pooled_chi_square(observed: &[f64], expected: &[f64]) -> (f64, f64) {
    let mut cells: Vec<(f64, f64)> = Vec::new();
    let (mut o, mut e) = (0.0, 0.0);
    for (&oi, &ei) in observed.iter().zip(expected) {
        o += oi;
        e += ei;
        if e >= 5.0 {
            cells.push((o, e));
            o = 0.0;
            e = 0.0;
        }
    }
    if e > 0.0 || o > 0.0 {
        match cells.last_mut() {
            Some(last) => {
                last.0 += o;
                last.1 += e;
            }
            None => cells.push((o, e)),
        }
    }
    let stat = cells.iter().map(|&(o, e)| (o - e) * (o - e) / e).sum();
    (stat, (cells.len() - 1) as f64)
}

struct Battery {
    rows: Vec<(String, String, f64, f64)>,
}

impl Battery {
    fn new() -> Self {
        Self { rows: Vec::new() }
    }

    fn add(&mut self, name: impl Into<String>, test: &str, statistic: f64, p: f64) {
        self.rows.push((name.into(), test.to_owned(), statistic, p));
    }

    fn finish(self, file: &str) {
        let mut report = String::from("test\tmethod\tstatistic\tp_value\tpass\n");
        let mut failures = Vec::new();
        for (name, test, stat, p) in &self.rows {
            let pass = *p >= ALPHA;
            report.push_str(&format!("{name}\t{test}\t{stat}\t{p}\t{pass}\n"));
            eprintln!("{:<48} {:<22} stat {:>12.5}  p {:.4}", name, test, stat, p);
            if !pass {
                failures.push(format!("{name} ({test}): p = {p:e}"));
            }
        }
        if let Some(path) = std::env::var_os(stat_core::accuracy::RESULTS_ENV).filter(|v| !v.is_empty()) {
            let path = std::path::PathBuf::from(path);
            if let Some(dir) = path.parent() {
                let _ = std::fs::write(dir.join(file), report);
            }
        }
        assert!(failures.is_empty(), "p-values below {ALPHA}:\n{}", failures.join("\n"));
    }
}

#[test]
fn generator_reproduces_reference_splitmix64_outputs() {
    let mut rng = Rng::new(0);
    assert_eq!(rng.next_u64(), 0xe220_a839_7b1d_cdaf);
    assert_eq!(rng.next_u64(), 0x6e78_9e6a_a1b9_65f4);
    assert_eq!(rng.next_u64(), 0x06c4_5d18_8009_454f);
}

#[test]
fn uniform_stream_passes_frequency_serial_byte_and_bit_tests() {
    const N: usize = 1_000_000;
    let mut battery = Battery::new();

    let mut rng = Rng::new(20_261_218);
    let mut u: Vec<f64> = (0..N).map(|_| rng.next_f64()).collect();
    let mut cells = vec![0.0; 1024];
    for &x in &u {
        cells[(x * 1024.0) as usize] += 1.0;
    }
    let expected = vec![N as f64 / 1024.0; 1024];
    let (stat, df) = pooled_chi_square(&cells, &expected);
    battery.add("next_f64 uniform frequency, 1,024 cells", "chi-square", stat, chi_square_p(stat, df));
    let d = ks_statistic(&mut u, |x| x.clamp(0.0, 1.0));
    battery.add("next_f64 uniform distribution", "Kolmogorov-Smirnov", d, ks_p(d, N));

    let mut rng = Rng::new(7);
    let mut grid = vec![0.0; 64 * 64];
    for _ in 0..N {
        let a = (rng.next_f64() * 64.0) as usize;
        let b = (rng.next_f64() * 64.0) as usize;
        grid[a * 64 + b] += 1.0;
    }
    let expected = vec![N as f64 / 4096.0; 4096];
    let (stat, df) = pooled_chi_square(&grid, &expected);
    battery.add("successive pairs, 64 x 64 grid", "chi-square", stat, chi_square_p(stat, df));

    let mut rng = Rng::new(42);
    let words: Vec<u64> = (0..N).map(|_| rng.next_u64()).collect();
    for byte in 0..8 {
        let mut counts = vec![0.0; 256];
        for w in &words {
            counts[((w >> (8 * byte)) & 0xff) as usize] += 1.0;
        }
        let expected = vec![N as f64 / 256.0; 256];
        let (stat, df) = pooled_chi_square(&counts, &expected);
        battery.add(format!("next_u64 byte {byte} frequency"), "chi-square", stat, chi_square_p(stat, df));
    }
    // Each bit position is a fair coin: the 64 squared z-scores sum to χ²(64).
    let half = N as f64 / 2.0;
    let sd = (N as f64 / 4.0).sqrt();
    let stat: f64 = (0..64)
        .map(|bit| {
            let ones = words.iter().filter(|w| (*w >> bit) & 1 == 1).count() as f64;
            ((ones - half) / sd).powi(2)
        })
        .sum();
    battery.add("next_u64 bit positions (64 bits)", "chi-square", stat, chi_square_p(stat, 64.0));

    let mut rng = Rng::new(99);
    let mut z: Vec<f64> = (0..N).map(|_| rng.normal()).collect();
    let normal = Distribution::new(Family::Normal, &[0.0, 1.0]).unwrap();
    let d = ks_statistic(&mut z, |x| normal.cdf(x));
    battery.add("normal (Box-Muller)", "Kolmogorov-Smirnov", d, ks_p(d, N));

    battery.finish("rng-battery.tsv");
}

#[test]
fn catalogue_draws_follow_their_distributions() {
    let continuous: &[(Family, &[f64], usize)] = &[
        (Family::Normal, &[10.0, 2.0], 200_000),
        (Family::Lognormal, &[0.5, 1.2], 200_000),
        (Family::Exponential, &[3.0], 200_000),
        (Family::Gamma, &[0.3, 2.0], 200_000),
        (Family::Gamma, &[2.0, 1.0], 200_000),
        (Family::Gamma, &[50.0, 1.0], 200_000),
        (Family::Weibull, &[0.7, 3.0], 200_000),
        (Family::Weibull, &[4.0, 1.0], 200_000),
        (Family::Logistic, &[1.0, 0.5], 200_000),
        (Family::LogLogistic, &[0.0, 0.5], 200_000),
        (Family::SmallestExtremeValue, &[0.0, 1.0], 200_000),
        (Family::LargestExtremeValue, &[0.0, 1.0], 200_000),
        (Family::Uniform, &[-1.0, 3.0], 200_000),
        (Family::Triangular, &[0.0, 0.2, 1.0], 200_000),
        (Family::Beta, &[0.5, 0.5], 200_000),
        (Family::Beta, &[2.0, 5.0], 200_000),
        (Family::StudentsT, &[3.0], 200_000),
        (Family::StudentsT, &[0.8], 200_000),
        (Family::ChiSquared, &[4.0], 200_000),
        (Family::ChiSquared, &[0.4], 200_000),
        (Family::F, &[3.0, 20.0], 200_000),
        (Family::NoncentralT, &[10.0, 1.5], 20_000),
        (Family::NoncentralChiSquared, &[4.0, 2.0], 20_000),
        (Family::NoncentralF, &[3.0, 20.0, 2.0], 20_000),
        (Family::StudentizedRange, &[3.0, 20.0], 5_000),
    ];
    let mut battery = Battery::new();
    for (i, &(family, params, n)) in continuous.iter().enumerate() {
        let dist = Distribution::new(family, params).unwrap();
        let mut x = dist.draws(n, 1000 + i as u64);
        let d = ks_statistic(&mut x, |v| dist.cdf(v));
        let name = format!("{}({}) draws, n = {n}", family.key(), join(params));
        battery.add(name, "Kolmogorov-Smirnov", d, ks_p(d, n));
    }

    // Beta(0.05, 0.05) puts about 8% of its mass within 2⁻⁵⁴ of 1, where
    // draws round to exactly 1.0, so the upper half cannot be compared on the
    // binary64 grid. The sampler is symmetric in its two gamma draws, so the
    // lower half (where doubles are dense) is tested on its own, and the
    // share below one half by a binomial z-test.
    {
        const N: usize = 200_000;
        let dist = Distribution::new(Family::Beta, &[0.05, 0.05]).unwrap();
        let x = dist.draws(N, 1500);
        let mut lower: Vec<f64> = x.iter().copied().filter(|&v| v < 0.5).collect();
        let m = lower.len();
        let z = (m as f64 - N as f64 / 2.0) / (N as f64 / 4.0).sqrt();
        battery.add(
            "beta(0.05, 0.05) draws below 1/2, n = 200000",
            "binomial z (two-sided)",
            z,
            chi_square_p(z * z, 1.0),
        );
        let half = dist.cdf(0.5);
        let d = ks_statistic(&mut lower, |v| dist.cdf(v) / half);
        battery.add(format!("beta(0.05, 0.05) draws below 1/2, n = {m}"), "Kolmogorov-Smirnov", d, ks_p(d, m));
    }

    let discrete: &[(Family, &[f64])] = &[
        (Family::Binomial, &[20.0, 0.3]),
        (Family::Binomial, &[1000.0, 0.002]),
        (Family::Poisson, &[3.5]),
        (Family::Poisson, &[500.0]),
        (Family::Hypergeometric, &[50.0, 10.0, 8.0]),
    ];
    const N: usize = 200_000;
    for (i, &(family, params)) in discrete.iter().enumerate() {
        let dist = Distribution::new(family, params).unwrap();
        let x = dist.draws(N, 2000 + i as u64);
        let top = x.iter().copied().fold(0.0, f64::max).max(dist.quantile(1.0 - 1e-12).unwrap()) as usize;
        let mut observed = vec![0.0; top + 1];
        for v in &x {
            observed[*v as usize] += 1.0;
        }
        let mut expected: Vec<f64> = (0..=top)
            .map(|k| {
                let k = k as f64;
                let below = if k == 0.0 { 0.0 } else { dist.cdf(k - 1.0) };
                N as f64 * (dist.cdf(k) - below)
            })
            .collect();
        // The last cell takes the whole upper tail.
        *expected.last_mut().unwrap() += N as f64 * dist.sf(top as f64);
        let (stat, df) = pooled_chi_square(&observed, &expected);
        let name = format!("{}({}) draws, n = {N}", family.key(), join(params));
        battery.add(name, "chi-square", stat, chi_square_p(stat, df));
    }
    battery.finish("rng-draws.tsv");
}

fn join(params: &[f64]) -> String {
    params.iter().map(|p| format!("{p}")).collect::<Vec<_>>().join(", ")
}
