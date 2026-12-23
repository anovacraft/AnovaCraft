//! Multiplicity adjustments shared by the comparison routines.

/// Holm's (1979) step-down adjusted p-values,
/// `p̃₍ᵢ₎ = maxⱼ≤ᵢ min(1, (m − j + 1) p₍ⱼ₎)`, where `m` counts the p-values
/// that are not NaN (a NaN stays NaN). Ties keep their input order.
///
/// Holm, S. (1979), "A simple sequentially rejective multiple test
/// procedure", *Scandinavian Journal of Statistics* 6(2).
#[must_use]
pub fn holm(p: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..p.len()).filter(|&i| !p[i].is_nan()).collect();
    order.sort_by(|&a, &b| p[a].total_cmp(&p[b]));
    let m = order.len();
    let mut out = vec![f64::NAN; p.len()];
    let mut running: f64 = 0.0;
    for (rank, &i) in order.iter().enumerate() {
        running = running.max(((m - rank) as f64 * p[i]).min(1.0));
        out[i] = running;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holm_by_hand() {
        // Sorted 0.01, 0.03, 0.04 → 3·0.01, max(0.03, 2·0.03), max(0.06, 0.04).
        assert_eq!(holm(&[0.01, 0.04, 0.03]), [0.03, 0.06, 0.06]);
        let with_gap = holm(&[0.02, f64::NAN, 0.5]);
        assert_eq!(with_gap[0], 0.04);
        assert!(with_gap[1].is_nan());
        assert_eq!(with_gap[2], 0.5);
    }
}
