use super::*;

/// A small confounded data set: one covariate raises both the chance of
/// treatment and the outcome; the true effect is 2.
fn data(n: usize) -> (Matrix, Vec<f64>, Vec<f64>) {
    let mut rng = Rng::new(7);
    let (mut x, mut t, mut y) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..n {
        let c = rng.normal();
        let tr = f64::from(rng.next_f64() < logistic(0.8 * c));
        x.push(vec![c]);
        t.push(tr);
        y.push(1.0 + 3.0 * c + 2.0 * tr + 0.5 * rng.normal());
    }
    (Matrix::from_rows(&x).unwrap(), t, y)
}

fn names() -> Vec<String> {
    vec!["c".to_owned()]
}

#[test]
fn weighting_removes_confounding() {
    let (x, t, y) = data(600);
    let naive = {
        let m = |g: f64| {
            let v: Vec<f64> = (0..y.len()).filter(|&i| t[i] == g).map(|i| y[i]).collect();
            v.iter().sum::<f64>() / v.len() as f64
        };
        m(1.0) - m(0.0)
    };
    assert!(naive > 3.0, "confounded difference {naive}");
    for method in [
        EffectMethod::Weighting,
        EffectMethod::DoublyRobust,
        EffectMethod::Matching(MatchingOptions { replace: true, ..MatchingOptions::default() }),
    ] {
        let options = TreatmentEffectOptions {
            method,
            estimand: if matches!(method, EffectMethod::Matching(_)) { Estimand::Att } else { Estimand::Ate },
            ..TreatmentEffectOptions::new(OutcomeKind::Continuous)
        };
        let f = estimate_treatment_effect(&x, &names(), &t, &y, &options).unwrap();
        let d = &f.effects[0];
        assert!(d.interval.0 < 2.0 && 2.0 < d.interval.1, "{method:?}: {d:?}");
        assert!((d.estimate - 2.0).abs() < 0.4, "{method:?}: {}", d.estimate);
    }
}

#[test]
fn doubly_robust_is_exact_with_a_correct_outcome_model() {
    // Without noise the outcome models fit exactly, so the estimate is the
    // true effect whatever the weights.
    let (x, t, _) = data(200);
    let y: Vec<f64> = (0..t.len()).map(|i| 1.0 + 3.0 * x[(i, 0)] + 2.0 * t[i]).collect();
    for estimand in Estimand::ALL {
        let options = TreatmentEffectOptions {
            method: EffectMethod::DoublyRobust,
            estimand,
            ..TreatmentEffectOptions::new(OutcomeKind::Continuous)
        };
        let f = estimate_treatment_effect(&x, &names(), &t, &y, &options).unwrap();
        assert!((f.effects[0].estimate - 2.0).abs() < 1e-9, "{estimand:?}: {}", f.effects[0].estimate);
    }
}

#[test]
fn stabilized_weights_change_the_weights_not_the_estimate() {
    let (x, t, y) = data(300);
    let run = |stabilized| {
        let o = TreatmentEffectOptions { stabilized, ..TreatmentEffectOptions::new(OutcomeKind::Continuous) };
        estimate_treatment_effect(&x, &names(), &t, &y, &o).unwrap()
    };
    let (a, b) = (run(false), run(true));
    assert!((a.effects[0].estimate - b.effects[0].estimate).abs() < 1e-12);
    assert!((a.effects[0].std_error - b.effects[0].std_error).abs() < 1e-12);
    // Stabilized ATE weights sum to the group sizes in expectation; their
    // sum over all rows is close to n.
    let s: f64 = b.weights.iter().sum();
    assert!((s / t.len() as f64 - 1.0).abs() < 0.15, "{s}");
    assert!(a.weights.iter().sum::<f64>() > s);
}

#[test]
fn bootstrap_intervals_agree_with_the_sandwich() {
    let (x, t, y) = data(300);
    let base = TreatmentEffectOptions::new(OutcomeKind::Continuous);
    let s = estimate_treatment_effect(&x, &names(), &t, &y, &base).unwrap();
    let b = estimate_treatment_effect(
        &x,
        &names(),
        &t,
        &y,
        &TreatmentEffectOptions { intervals: IntervalMethod::Bootstrap { replicates: 400, seed: 11 }, ..base },
    )
    .unwrap();
    assert_eq!(s.effects[0].estimate, b.effects[0].estimate);
    let ratio = b.effects[0].std_error / s.effects[0].std_error;
    assert!((0.8..1.25).contains(&ratio), "bootstrap / sandwich SE = {ratio}");
    assert_eq!(b.failed_replicates, 0);
}

#[test]
fn matching_without_replacement_uses_each_control_once() {
    let (x, t, y) = data(300);
    let o = TreatmentEffectOptions {
        method: EffectMethod::Matching(MatchingOptions { ratio: 2, replace: false, caliper: None }),
        estimand: Estimand::Att,
        ..TreatmentEffectOptions::new(OutcomeKind::Continuous)
    };
    let f = estimate_treatment_effect(&x, &names(), &t, &y, &o).unwrap();
    let sets: Vec<usize> = f.matched_set.iter().flatten().copied().collect();
    let n_sets = sets.iter().max().copied().unwrap();
    for s in 1..=n_sets {
        let members: Vec<usize> = (0..t.len()).filter(|&i| f.matched_set[i] == Some(s)).collect();
        assert_eq!(members.iter().filter(|&&i| t[i] == 1.0).count(), 1, "one treated row per set");
        assert!((1..=2).contains(&members.iter().filter(|&&i| t[i] == 0.0).count()));
    }
    // Control weights sum to the number of matched controls.
    let controls: Vec<usize> = (0..t.len()).filter(|&i| t[i] == 0.0 && f.weights[i] > 0.0).collect();
    let s: f64 = controls.iter().map(|&i| f.weights[i]).sum();
    assert!((s - controls.len() as f64).abs() < 1e-9);
}

#[test]
fn trimming_leaves_out_extreme_scores() {
    let (x, t, y) = data(300);
    let o = TreatmentEffectOptions { trim: 0.1, ..TreatmentEffectOptions::new(OutcomeKind::Continuous) };
    let f = estimate_treatment_effect(&x, &names(), &t, &y, &o).unwrap();
    let expected = f.propensity.scores.iter().filter(|&&e| !(0.1..=0.9).contains(&e)).count();
    assert_eq!(f.n_trimmed, expected);
    assert!(expected > 0);
    assert!((0..t.len()).all(|i| f.used[i] == (0.1..=0.9).contains(&f.propensity.scores[i])));
    assert!((0..t.len()).all(|i| f.used[i] || f.weights[i] == 0.0));
}

#[test]
fn invalid_inputs_are_errors() {
    let (x, t, y) = data(50);
    let o = TreatmentEffectOptions::new(OutcomeKind::Continuous);
    let mut bad = t.clone();
    bad[0] = 2.0;
    assert!(estimate_treatment_effect(&x, &names(), &bad, &y, &o).is_err());
    let binary = TreatmentEffectOptions::new(OutcomeKind::Binary);
    assert!(estimate_treatment_effect(&x, &names(), &t, &y, &binary).is_err(), "outcome not 0/1");
    let ate_without = TreatmentEffectOptions {
        method: EffectMethod::Matching(MatchingOptions { replace: false, ..MatchingOptions::default() }),
        ..o.clone()
    };
    assert!(estimate_treatment_effect(&x, &names(), &t, &y, &ate_without).is_err());
    let one: Vec<f64> = (0..t.len()).map(|i| f64::from(i == 0)).collect();
    assert!(estimate_treatment_effect(&x, &names(), &one, &y, &o).is_err(), "one treated row");
    assert!(estimate_treatment_effect(&x, &names(), &t, &y, &TreatmentEffectOptions { trim: 0.4, ..o }).is_err());
}

#[test]
fn heterogeneity_q_by_hand() {
    // Two estimates 1 ± 1 and 3 ± 1: mean 2, Q = 1 + 1 = 2 on 1 df.
    let (q, df, p) = heterogeneity_test(&[(1.0, 1.0), (3.0, 1.0)]).unwrap();
    assert!((q - 2.0).abs() < 1e-12);
    assert_eq!(df, 1);
    // P(χ²₁ > 2) = erfc(1).
    assert!((p - 0.157_299_207_050_285_1).abs() < 1e-12, "{p}");
    assert!(heterogeneity_test(&[(1.0, 1.0)]).is_none());
}

/// With one matched pair the spread between matched sets cannot be
/// estimated: no standard error (it was reported as 0, with p = 0 and a
/// zero-width interval), and a warning.
#[test]
fn a_single_matched_pair_has_no_standard_error() {
    // Only rows 3 and 4 share a covariate value; every other score differs
    // by far more than the tiny caliper.
    let c = [0.0, 1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let t = [0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    let y: Vec<f64> = c.iter().zip(&t).map(|(c, t)| c + 2.0 * t).collect();
    let x = Matrix::from_rows(&c.iter().map(|&v| vec![v]).collect::<Vec<_>>()).unwrap();
    let options = TreatmentEffectOptions {
        method: EffectMethod::Matching(MatchingOptions { caliper: Some(1e-6), ..MatchingOptions::default() }),
        estimand: Estimand::Att,
        ..TreatmentEffectOptions::new(OutcomeKind::Continuous)
    };
    let f = estimate_treatment_effect(&x, &names(), &t, &y, &options).unwrap();
    assert_eq!(f.used.iter().filter(|u| **u).count(), 2);
    let d = &f.effects[0];
    assert!((d.estimate - 2.0).abs() < 1e-12);
    assert!(d.std_error.is_nan() && d.p_value.is_nan() && d.interval.0.is_nan(), "{d:?}");
    assert!(f.warnings.iter().any(|w| w.contains("two matched sets")), "{:?}", f.warnings);
}

/// For the ATT a covariate constant among the treated is not balanced just
/// because the treated SD is 0: every treated row has category 1 and half
/// the controls do (it reported SMD 0, "balanced").
#[test]
fn att_balance_with_constant_treated_covariate() {
    let t = [1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let category = vec![1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0];
    let rows = covariate_balance(&[("c".to_owned(), category)], &t, &[1.0; 8], Estimand::Att);
    // Pooled SD √((0 + 0.25)/2).
    assert!((rows[0].smd - 0.5 / 0.125_f64.sqrt()).abs() < 1e-12, "{:?}", rows[0]);
    // Both groups constant at different values: the SD of all rows.
    let split = vec![1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let rows = covariate_balance(&[("c".to_owned(), split)], &t, &[1.0; 8], Estimand::Ate);
    assert!(rows[0].smd.is_finite() && rows[0].smd > 1.0, "{:?}", rows[0]);
}

/// Bootstrap replicates in which a rare event does not occur among the
/// treated have a risk ratio of 0: they stay in the percentile interval
/// (they were dropped silently, narrowing it), and p is never exactly 0.
#[test]
fn bootstrap_keeps_replicates_without_events() {
    let n = 40;
    let c: Vec<Vec<f64>> = (0..n).map(|i| vec![f64::from(i % 7) / 7.0]).collect();
    let t: Vec<f64> = (0..n).map(|i| f64::from(i % 2 == 0)).collect();
    // One event among the 20 treated, five among the 20 controls.
    let y: Vec<f64> = (0..n).map(|i| f64::from(i == 0 || [1, 5, 9, 13, 17].contains(&i))).collect();
    let x = Matrix::from_rows(&c).unwrap();
    let options = TreatmentEffectOptions {
        intervals: IntervalMethod::Bootstrap { replicates: 200, seed: 3 },
        ..TreatmentEffectOptions::new(OutcomeKind::Binary)
    };
    let f = estimate_treatment_effect(&x, &names(), &t, &y, &options).unwrap();
    let ratio = f.effects.iter().find(|e| e.scale == EffectScale::Ratio).unwrap();
    assert_eq!(ratio.interval.0, 0.0, "{ratio:?}");
    assert!(ratio.p_value > 0.0);
    assert!(f.warnings.iter().any(|w| w.contains("edge of the scale")), "{:?}", f.warnings);
    assert!(f.effects.iter().all(|e| e.p_value > 0.0 && e.std_error.is_finite()));
}

/// The matching as first written: a scan or sort of the whole pool for each
/// anchor. Kept as the oracle for the sorted-pool search.
fn match_rows_by_scan(
    d: &[f64],
    t: &[f64],
    keep: &[bool],
    groups_wanted: &[f64],
    m: MatchingOptions,
    caliper: Option<f64>,
) -> Vec<Vec<usize>> {
    let n = d.len();
    let estimand = if groups_wanted.len() == 2 { Estimand::Ate } else { Estimand::Att };
    let within = |a: usize, b: usize| caliper.is_none_or(|c| (d[a] - d[b]).abs() <= c);
    let coarse = |v: f64| (v * 4_294_967_296.0).round();
    let dist = |a: usize, c: usize| coarse((d[c] - d[a]).abs());
    // matches[i]: the rows matched to row i (an anchor).
    let mut matches: Vec<Vec<usize>> = vec![Vec::new(); n];
    let anchors_of = |g: f64| {
        let mut a: Vec<usize> = (0..n).filter(|&i| keep[i] && t[i] == g).collect();
        // Decreasing score, ties by row.
        a.sort_by(|&i, &j| coarse(d[j]).total_cmp(&coarse(d[i])).then(i.cmp(&j)));
        a
    };
    let groups: &[f64] = if estimand == Estimand::Ate { &[1.0, 0.0] } else { &[1.0] };
    for &g in groups {
        let anchors = anchors_of(g);
        let pool: Vec<usize> = (0..n).filter(|&i| keep[i] && t[i] != g).collect();
        if m.replace {
            for &a in &anchors {
                let mut near: Vec<usize> = pool.iter().copied().filter(|&c| within(a, c)).collect();
                near.sort_by(|&i, &j| dist(a, i).total_cmp(&dist(a, j)).then(i.cmp(&j)));
                // The k nearest and every row tied with the k-th (Abadie and
                // Imbens, 2006): tied rows share the anchor's weight.
                if let Some(&kth) = near.get(m.ratio.max(1) - 1) {
                    let cut = dist(a, kth);
                    near.retain(|&c| dist(a, c) <= cut);
                }
                matches[a] = near;
            }
        } else {
            let mut available = vec![false; n];
            for &c in &pool {
                available[c] = true;
            }
            for _round in 0..m.ratio {
                for &a in &anchors {
                    // A row left without a first match gets no later ones.
                    if _round > 0 && matches[a].len() < _round {
                        continue;
                    }
                    let best = pool
                        .iter()
                        .copied()
                        .filter(|&c| available[c] && within(a, c))
                        .min_by(|&i, &j| dist(a, i).total_cmp(&dist(a, j)).then(i.cmp(&j)));
                    if let Some(c) = best {
                        available[c] = false;
                        matches[a].push(c);
                    }
                }
            }
        }
    }
    matches
}

#[test]
fn sorted_pool_matching_equals_the_full_scan() {
    let mut rng = Rng::new(17);
    for case in 0..240 {
        let n = 5 + (case % 7) * 9;
        // Scores on a coarse grid give many exact ties; others are continuous.
        let d: Vec<f64> = (0..n)
            .map(|_| if case % 3 == 0 { (rng.next_f64() * 6.0).round() / 4.0 } else { rng.normal() })
            .collect();
        let t: Vec<f64> = (0..n).map(|_| f64::from(u8::from(rng.next_f64() < 0.4))).collect();
        let keep: Vec<bool> = (0..n).map(|_| rng.next_f64() < 0.95).collect();
        let m = MatchingOptions { ratio: 1 + case % 3, replace: case % 2 == 0, caliper: None };
        let caliper = (case % 4 == 1).then_some(0.3);
        let groups: &[f64] = if case % 5 == 0 { &[1.0, 0.0] } else { &[1.0] };
        assert_eq!(match_rows(&d, &t, &keep, groups, m, caliper), match_rows_by_scan(&d, &t, &keep, groups, m, caliper), "case {case}");
    }
}
