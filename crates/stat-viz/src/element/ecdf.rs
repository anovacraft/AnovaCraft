//! Empirical cumulative distribution function of the horizontal column.
//!
//! For values x₍₁₎ ≤ … ≤ x₍ₙ₎ with frequencies f₍ᵢ₎ the step function is
//! F̂(x) = Σ_{x₍ᵢ₎ ≤ x} f₍ᵢ₎ / Σ f₍ᵢ₎, drawn per subgroup in its color. The
//! optional band is the Dvoretzky–Kiefer–Wolfowitz simultaneous band with
//! Massart's constant: F̂(x) ± ε, ε = √(ln(2/α) / (2n)), clipped to [0, 1]
//! (Massart 1990, *Ann. Probab.* 18(3), 1269–1283), which covers the whole
//! true distribution function with probability at least 1 − α. Weights are
//! not used (as in histograms); frequencies count rows.

use stat_data::RowStateManager;

use super::histogram::one_variable;
use super::{Element, ElementKind, group_color, group_prefix, included_by_group, split_key_color};
use crate::frame::{Panel, PanelPoint};
use crate::layer::{KeyGlyph, Layer, LinePattern, Mark, MarkShape};
use crate::palette;

/// An empirical CDF per subgroup, optionally with a simultaneous
/// confidence band. Selected rows are ringed on the curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EcdfElement {
    /// Draw the Dvoretzky–Kiefer–Wolfowitz band.
    pub band: bool,
    /// Coverage of the band.
    pub level: f64,
}

impl Default for EcdfElement {
    fn default() -> Self {
        Self { band: false, level: 0.95 }
    }
}

/// The steps of one subgroup: distinct sorted values with the cumulative
/// proportion at and after each, and the total frequency.
#[must_use]
pub fn ecdf_steps(values: &[(f64, f64)]) -> (Vec<(f64, f64)>, f64) {
    let mut v: Vec<(f64, f64)> = values.iter().copied().filter(|(x, f)| x.is_finite() && *f > 0.0).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n: f64 = v.iter().map(|(_, f)| f).sum();
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut cum = 0.0;
    for (x, f) in v {
        cum += f;
        match out.last_mut() {
            Some(last) if last.0 == x => last.1 = cum / n,
            _ => out.push((x, cum / n)),
        }
    }
    if let Some(last) = out.last_mut() {
        last.1 = 1.0;
    }
    (out, n)
}

/// Half-width of the DKW band at coverage `level` for `n` observations.
#[must_use]
pub fn dkw_epsilon(n: f64, level: f64) -> f64 {
    let alpha = (1.0 - level).clamp(1e-12, 1.0);
    ((2.0 / alpha).ln() / (2.0 * n)).sqrt()
}

/// A staircase through `steps` (with `shift` added to each level, clipped
/// to [0, 1]) from `(x₍₁₎, 0 + shift)`.
fn staircase(steps: &[(f64, f64)], shift: f64) -> Vec<[f64; 2]> {
    let clip = |y: f64| y.clamp(0.0, 1.0);
    let mut out = Vec::with_capacity(2 * steps.len() + 1);
    let mut level = clip(shift);
    for &(x, f) in steps {
        out.push([x, level]);
        level = clip(f + shift);
        out.push([x, level]);
    }
    out
}

impl Element for EcdfElement {
    fn kind(&self) -> ElementKind {
        ElementKind::Ecdf
    }

    fn layer(&self, panel: &Panel, state: &RowStateManager) -> Layer {
        let mut layer = Layer::default();
        if let Err(why) = one_variable(panel) {
            layer.notes.push(format!("The empirical CDF {why}."));
            return layer;
        }
        let groups = included_by_group(panel);
        let mut band_drawn = false;
        for (g, pts) in groups.iter().enumerate() {
            let obs: Vec<(f64, f64)> = pts.iter().map(|p| (p.x, p.freq)).collect();
            let (steps, n) = ecdf_steps(&obs);
            if steps.is_empty() {
                continue;
            }
            let color = group_color(panel, g, palette::LINE);
            let prefix = group_prefix(panel, g);
            if self.band && n >= 1.0 {
                let eps = dkw_epsilon(n, self.level);
                layer.marks.push(Mark::Band {
                    lower: staircase(&steps, -eps),
                    upper: staircase(&steps, eps),
                    color: color.with_alpha(0.18),
                    name: format!("{prefix}empirical CDF band"),
                });
                band_drawn = true;
            }
            layer.marks.push(Mark::Line {
                points: staircase(&steps, 0.0),
                color,
                width: 1.8,
                pattern: LinePattern::Solid,
                name: format!("{prefix}empirical CDF"),
            });
            let selected: Vec<[f64; 2]> = selected_on_curve(pts, &steps, state);
            if !selected.is_empty() {
                layer.marks.push(Mark::Points {
                    points: selected,
                    color: palette::SELECTED,
                    shape: MarkShape::Circle,
                    radius: 4.5,
                    filled: false,
                    name: "Selected rows".to_owned(),
                });
            }
        }
        if !layer.marks.is_empty() {
            let color = split_key_color(panel, palette::LINE);
            layer.key_entry("Empirical CDF", color, KeyGlyph::Line(LinePattern::Solid));
            if band_drawn {
                layer.key_entry(
                    format!("{} simultaneous band (Dvoretzky–Kiefer–Wolfowitz)", super::percent(self.level)),
                    color,
                    KeyGlyph::Area(color.with_alpha(0.18)),
                );
            }
        }
        layer
    }
}

/// Selected rows placed on the curve at the top of their step.
fn selected_on_curve(pts: &[&PanelPoint], steps: &[(f64, f64)], state: &RowStateManager) -> Vec<[f64; 2]> {
    pts.iter()
        .filter(|p| p.row < state.len() && state.is_selected(p.row))
        .filter_map(|p| {
            let i = steps.partition_point(|(x, _)| *x < p.x);
            steps.get(i).filter(|(x, _)| *x == p.x).map(|(x, f)| [*x, *f])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_merge_ties_and_use_frequencies() {
        let (s, n) = ecdf_steps(&[(3.0, 1.0), (1.0, 1.0), (2.0, 2.0), (2.0, 1.0), (f64::NAN, 1.0), (5.0, 0.0)]);
        assert_eq!(n, 5.0);
        assert_eq!(s, vec![(1.0, 0.2), (2.0, 0.8), (3.0, 1.0)]);
        let st = staircase(&s, 0.0);
        assert_eq!(st.first(), Some(&[1.0, 0.0]));
        assert_eq!(st.last(), Some(&[3.0, 1.0]));
        assert_eq!(st.len(), 6);
    }

    /// ε = √(ln(2/α)/(2n)): for n = 100 at 95 %, √(ln 40 / 200) = 0.135810…
    /// (Massart's constant; e.g. Wasserman, *All of Nonparametric
    /// Statistics*, §2.2).
    #[test]
    fn dkw_half_width() {
        let e = dkw_epsilon(100.0, 0.95);
        assert!((e - (40f64.ln() / 200.0).sqrt()).abs() < 1e-15);
        assert!((e - 0.135_810_15).abs() < 1e-8);
        let band = staircase(&[(1.0, 0.5), (2.0, 1.0)], 0.6);
        assert!(band.iter().all(|p| p[1] <= 1.0));
    }
}
