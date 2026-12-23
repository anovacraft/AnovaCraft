//! Explaining fitted models: how the prediction depends on each predictor,
//! and how much each predictor moved one row's prediction.
//!
//! * **Partial dependence** (Friedman 2001, §8.2): the average prediction
//!   when predictor `j` is set to `g` in every row,
//!   `PD_j(g) = (1/n) Σᵢ f(g, x_{i,−j})`. **Individual conditional
//!   expectation** curves (Goldstein, Kapelner, Bleich & Pitkin 2015) are
//!   the terms of that average, one curve per row, `ICEᵢ(g) = f(g, x_{i,−j})`;
//!   they show interactions the average hides. Centred ICE subtracts each
//!   curve's value at the first grid point.
//! * **Shapley values** (Shapley 1953; Štrumbelj & Kononenko 2014; Lundberg
//!   & Lee 2017) split a prediction `f(x)` among the predictors:
//!   `φⱼ = Σ_{S ⊆ N∖{j}} |S|! (p−|S|−1)! / p! · (v(S ∪ {j}) − v(S))`, with
//!   `Σⱼ φⱼ = v(N) − v(∅)`. Two value functions are used:
//!   * *interventional* (any model): `v(S)` is the mean prediction over a
//!     background sample `B` with the predictors in `S` set to `x`'s values,
//!     `v(S) = (1/|B|) Σ_{b∈B} f(x_S, b_{S̄})`. [`exact_shapley`] evaluates
//!     all `2ᵖ` coalitions; [`sampled_shapley`] estimates the values from
//!     random orderings of the predictors (each ordering adds the predictors
//!     one at a time and credits each with the change it makes), taken in
//!     antithetic pairs (an ordering and its reverse), with a Monte Carlo
//!     standard error from the spread between pairs. Every ordering's
//!     credits sum exactly to `f(x) − v(∅)`.
//!   * *path-dependent* (trees): [`tree_shap`] is Lundberg, Erion et al.
//!     (2020), Algorithm 2, which computes exactly, in polynomial time, the
//!     Shapley values of `v(S) = E[f(x) | x_S]` with the expectation taken
//!     over the tree's own training-row counts ("cover"): at a split on a
//!     predictor outside `S` both branches are followed, weighted by the rows
//!     that went each way. Sums of trees (forests, boosting) add the trees'
//!     values.
//!
//! These functions are generic over how a row's predictor value is stored
//! (`V`), and take the model as a prediction function over a batch of rows,
//! so they work for any fitted model.

use crate::boost::Boosted;
use crate::forest::Forest;
use crate::tree::{Tree, Value};
use stat_core::rng::Rng;
use stat_core::{Result, StatError};

fn invalid(message: impl Into<String>) -> StatError {
    StatError::InvalidArgument { message: message.into() }
}

/// A batch prediction function: one prediction per row of predictor values.
pub type PredictBatch<'a, V> = dyn FnMut(&[Vec<V>]) -> Result<Vec<f64>> + 'a;

/// Largest number of rows handed to the prediction function at once.
const CHUNK: usize = 4096;

fn predict_chunked<V: Clone>(points: &[Vec<V>], predict: &mut PredictBatch<'_, V>) -> Result<Vec<f64>> {
    let mut out = Vec::with_capacity(points.len());
    for chunk in points.chunks(CHUNK) {
        let p = predict(chunk)?;
        if p.len() != chunk.len() {
            return Err(invalid("the model returned the wrong number of predictions"));
        }
        out.extend(p);
    }
    Ok(out)
}

/// Partial dependence of one predictor, with its individual conditional
/// expectation (ICE) curves.
#[derive(Debug, Clone, PartialEq)]
pub struct PartialDependence {
    /// `average[g]`: the mean of the ICE curves at grid point `g`.
    pub average: Vec<f64>,
    /// `ice[i][g]`: the prediction for row `i` with the predictor set to
    /// grid point `g`.
    pub ice: Vec<Vec<f64>>,
}

impl PartialDependence {
    /// The ICE curves centred at grid point `anchor`
    /// (`ICEᵢ(g) − ICEᵢ(anchor)`), and their mean.
    #[must_use]
    pub fn centred(&self, anchor: usize) -> Self {
        let ice: Vec<Vec<f64>> =
            self.ice.iter().map(|c| c.iter().map(|v| v - c.get(anchor).copied().unwrap_or(0.0)).collect()).collect();
        let average = column_means(&ice, self.average.len());
        Self { average, ice }
    }
}

fn column_means(curves: &[Vec<f64>], width: usize) -> Vec<f64> {
    (0..width)
        .map(|g| {
            let v: Vec<f64> = curves.iter().map(|c| c[g]).filter(|v| v.is_finite()).collect();
            if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 }
        })
        .collect()
}

/// Partial dependence of predictor `feature` over `grid`, averaged over
/// `rows` (each a vector of predictor values), with every row's ICE curve.
/// Predictions that are not finite are left out of the average.
///
/// # Errors
/// No rows, an empty grid, a feature index beyond a row, or a prediction
/// error.
pub fn partial_dependence<V: Clone>(
    rows: &[Vec<V>],
    feature: usize,
    grid: &[V],
    predict: &mut PredictBatch<'_, V>,
) -> Result<PartialDependence> {
    if rows.is_empty() || grid.is_empty() {
        return Err(invalid("partial dependence needs rows and grid points"));
    }
    if rows.iter().any(|r| feature >= r.len()) {
        return Err(invalid("the predictor is not in every row"));
    }
    let mut points = Vec::with_capacity(rows.len() * grid.len());
    for r in rows {
        for g in grid {
            let mut x = r.clone();
            x[feature] = g.clone();
            points.push(x);
        }
    }
    let p = predict_chunked(&points, predict)?;
    let ice: Vec<Vec<f64>> = p.chunks(grid.len()).map(<[f64]>::to_vec).collect();
    let average = column_means(&ice, grid.len());
    Ok(PartialDependence { average, ice })
}

/// Grid for a continuous predictor: its distinct values when there are at
/// most `points` of them, otherwise `points` equally spaced values from the
/// smallest to the largest. Non-finite values are ignored.
#[must_use]
pub fn numeric_grid(values: &[f64], points: usize) -> Vec<f64> {
    let mut v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    v.dedup();
    if v.len() <= points.max(1) {
        return v;
    }
    let (lo, hi) = (v[0], v[v.len() - 1]);
    let n = points.max(2);
    (0..n).map(|i| if i + 1 == n { hi } else { lo + (hi - lo) * i as f64 / (n - 1) as f64 }).collect()
}

/// Shapley values of one row's prediction.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapleyValues {
    /// `φⱼ` per predictor.
    pub values: Vec<f64>,
    /// `v(∅)`: the mean prediction the values start from.
    pub baseline: f64,
    /// `v(N)`: the row's prediction (`baseline + Σ φⱼ`).
    pub prediction: f64,
    /// Monte Carlo standard error of each value (sampled values only).
    pub standard_errors: Option<Vec<f64>>,
}

/// Shapley weight `s! (p − s − 1)! / p!` of a coalition of size `s` among
/// `p` players.
#[must_use]
pub fn shapley_weight(p: usize, s: usize) -> f64 {
    // 1 / (p · C(p−1, s)), built up without factorials.
    let mut c = 1.0;
    for k in 0..s {
        c = c * (p - 1 - k) as f64 / (k + 1) as f64;
    }
    1.0 / (p as f64 * c)
}

/// Most predictors [`exact_shapley`] accepts (2²⁰ coalitions).
pub const MAX_EXACT_PREDICTORS: usize = 20;

fn check_background<V>(x: &[V], background: &[Vec<V>]) -> Result<()> {
    if x.is_empty() {
        return Err(invalid("Shapley values need at least one predictor"));
    }
    if background.is_empty() {
        return Err(invalid("Shapley values need at least one background row"));
    }
    if background.iter().any(|b| b.len() != x.len()) {
        return Err(invalid("the background rows do not match the row explained"));
    }
    Ok(())
}

fn mean_finite(v: &[f64]) -> f64 {
    let f: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if f.is_empty() { f64::NAN } else { f.iter().sum::<f64>() / f.len() as f64 }
}

/// Exact interventional Shapley values of row `x` against `background`:
/// every one of the `2ᵖ` coalitions `S` is valued as the mean prediction
/// over the background rows with the predictors in `S` set to `x`'s values.
///
/// # Errors
/// No predictors, more than [`MAX_EXACT_PREDICTORS`], no background rows,
/// rows of the wrong length, or a prediction error.
pub fn exact_shapley<V: Clone>(
    x: &[V],
    background: &[Vec<V>],
    predict: &mut PredictBatch<'_, V>,
) -> Result<ShapleyValues> {
    check_background(x, background)?;
    let p = x.len();
    if p > MAX_EXACT_PREDICTORS {
        return Err(invalid(format!("exact Shapley values take at most {MAX_EXACT_PREDICTORS} predictors")));
    }
    let masks = 1usize << p;
    let m = background.len();
    let mut value = vec![0.0; masks];
    // Coalitions in blocks, so a block's points fit one prediction call.
    let per_block = (CHUNK / m).max(1);
    let mut start = 0;
    while start < masks {
        let end = (start + per_block).min(masks);
        let mut points = Vec::with_capacity((end - start) * m);
        for mask in start..end {
            for b in background {
                let mut z = b.clone();
                for j in 0..p {
                    if mask >> j & 1 == 1 {
                        z[j] = x[j].clone();
                    }
                }
                points.push(z);
            }
        }
        let pred = predict_chunked(&points, predict)?;
        for (k, mask) in (start..end).enumerate() {
            value[mask] = mean_finite(&pred[k * m..(k + 1) * m]);
        }
        start = end;
    }
    let weights: Vec<f64> = (0..p).map(|s| shapley_weight(p, s)).collect();
    let mut phi = vec![0.0; p];
    for mask in 0..masks {
        let s = mask.count_ones() as usize;
        for (j, f) in phi.iter_mut().enumerate() {
            if mask >> j & 1 == 0 {
                *f += weights[s] * (value[mask | 1 << j] - value[mask]);
            }
        }
    }
    Ok(ShapleyValues { values: phi, baseline: value[0], prediction: value[masks - 1], standard_errors: None })
}

/// Interventional Shapley values of row `x` against `background`, estimated
/// from `pairs` antithetic pairs of random orderings of the predictors (an
/// ordering and its reverse). Each ordering starts from the background rows
/// and sets the predictors to `x`'s values one at a time, crediting each
/// with the change in the mean prediction; the estimate is the mean credit,
/// and its standard error the spread of the pairs' means over `√pairs`.
/// The estimates always sum to `prediction − baseline` exactly.
///
/// # Errors
/// No predictors or background rows, rows of the wrong length, no pairs,
/// or a prediction error.
pub fn sampled_shapley<V: Clone>(
    x: &[V],
    background: &[Vec<V>],
    pairs: usize,
    seed: u64,
    predict: &mut PredictBatch<'_, V>,
) -> Result<ShapleyValues> {
    check_background(x, background)?;
    if pairs == 0 {
        return Err(invalid("sampled Shapley values need at least one pair of orderings"));
    }
    let p = x.len();
    let m = background.len();
    let baseline = mean_finite(&predict_chunked(background, predict)?);
    let prediction = mean_finite(&predict_chunked(&[x.to_vec()], predict)?);
    let mut rng = Rng::new(seed);
    let mut pair_means: Vec<Vec<f64>> = Vec::with_capacity(pairs);
    for _ in 0..pairs {
        let mut order: Vec<usize> = (0..p).collect();
        rng.shuffle(&mut order);
        let mut credit = vec![0.0; p];
        for pass in 0..2 {
            let ord: Vec<usize> = if pass == 0 { order.clone() } else { order.iter().rev().copied().collect() };
            // The background rows after the first t predictors of the
            // ordering are set to x's values, for t = 1..p−1 (t = 0 is the
            // baseline and t = p the row itself).
            let mut points = Vec::with_capacity(p.saturating_sub(1) * m);
            for t in 1..p {
                for b in background {
                    let mut z = b.clone();
                    for &j in &ord[..t] {
                        z[j] = x[j].clone();
                    }
                    points.push(z);
                }
            }
            let pred = predict_chunked(&points, predict)?;
            let mut previous = baseline;
            for (t, &j) in ord.iter().enumerate() {
                let current = if t + 1 == p { prediction } else { mean_finite(&pred[t * m..(t + 1) * m]) };
                credit[j] += 0.5 * (current - previous);
                previous = current;
            }
        }
        pair_means.push(credit);
    }
    let k = pairs as f64;
    let values: Vec<f64> = (0..p).map(|j| pair_means.iter().map(|c| c[j]).sum::<f64>() / k).collect();
    let standard_errors = (0..p)
        .map(|j| {
            if pairs < 2 {
                return f64::NAN;
            }
            let ss: f64 = pair_means.iter().map(|c| (c[j] - values[j]).powi(2)).sum();
            (ss / (k - 1.0) / k).sqrt()
        })
        .collect();
    Ok(ShapleyValues { values, baseline, prediction, standard_errors: Some(standard_errors) })
}

/// A node of a tree for [`tree_shap`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapNode {
    /// Predictor the node splits on (ignored for a leaf).
    pub feature: usize,
    /// Left and right children (`None` for a leaf).
    pub children: Option<(usize, usize)>,
    /// Training rows (or weight) that reached the node.
    pub cover: f64,
    /// The node's output as a leaf.
    pub value: f64,
}

/// The mean output of a tree over its training rows: each leaf's value
/// weighted by its share of the root's cover along its path.
#[must_use]
pub fn tree_expected_value(nodes: &[ShapNode]) -> f64 {
    fn walk(nodes: &[ShapNode], k: usize) -> f64 {
        let n = &nodes[k];
        match n.children {
            None => n.value,
            Some((l, r)) => {
                let (wl, wr) = branch_shares(nodes, k, l, r);
                wl * walk(nodes, l) + wr * walk(nodes, r)
            }
        }
    }
    if nodes.is_empty() { f64::NAN } else { walk(nodes, 0) }
}

/// Shares of a node's cover that went left and right (half each when the
/// children have no cover).
fn branch_shares(nodes: &[ShapNode], _k: usize, l: usize, r: usize) -> (f64, f64) {
    let (cl, cr) = (nodes[l].cover.max(0.0), nodes[r].cover.max(0.0));
    let total = cl + cr;
    if total > 0.0 { (cl / total, cr / total) } else { (0.5, 0.5) }
}

#[derive(Debug, Clone, Copy)]
struct PathElement {
    feature: Option<usize>,
    zero: f64,
    one: f64,
    weight: f64,
}

fn extend_path(path: &mut Vec<PathElement>, zero: f64, one: f64, feature: Option<usize>) {
    let d = path.len();
    path.push(PathElement { feature, zero, one, weight: if d == 0 { 1.0 } else { 0.0 } });
    let df = d as f64;
    for i in (0..d).rev() {
        let wi = path[i].weight;
        path[i + 1].weight += one * wi * (i as f64 + 1.0) / (df + 1.0);
        path[i].weight = zero * wi * (df - i as f64) / (df + 1.0);
    }
}

fn unwind_path(path: &mut Vec<PathElement>, index: usize) {
    let d = path.len() - 1;
    let df = d as f64;
    let (one, zero) = (path[index].one, path[index].zero);
    let mut next_one = path[d].weight;
    for i in (0..d).rev() {
        if one != 0.0 {
            let tmp = path[i].weight;
            path[i].weight = next_one * (df + 1.0) / ((i as f64 + 1.0) * one);
            next_one = tmp - path[i].weight * zero * (df - i as f64) / (df + 1.0);
        } else {
            path[i].weight = path[i].weight * (df + 1.0) / (zero * (df - i as f64));
        }
    }
    for i in index..d {
        path[i].feature = path[i + 1].feature;
        path[i].zero = path[i + 1].zero;
        path[i].one = path[i + 1].one;
    }
    path.pop();
}

fn unwound_path_sum(path: &[PathElement], index: usize) -> f64 {
    let d = path.len() - 1;
    let df = d as f64;
    let (one, zero) = (path[index].one, path[index].zero);
    let mut next_one = path[d].weight;
    let mut total = 0.0;
    for i in (0..d).rev() {
        if one != 0.0 {
            let tmp = next_one * (df + 1.0) / ((i as f64 + 1.0) * one);
            total += tmp;
            next_one = path[i].weight - tmp * zero * (df - i as f64) / (df + 1.0);
        } else if zero != 0.0 {
            total += path[i].weight / zero / ((df - i as f64) / (df + 1.0));
        }
    }
    total
}

#[allow(clippy::too_many_arguments)]
fn tree_shap_recurse(
    nodes: &[ShapNode],
    k: usize,
    goes_left: &dyn Fn(usize) -> bool,
    phi: &mut [f64],
    parent: &[PathElement],
    zero: f64,
    one: f64,
    feature: Option<usize>,
) {
    let mut path = parent.to_vec();
    extend_path(&mut path, zero, one, feature);
    let node = &nodes[k];
    let Some((l, r)) = node.children else {
        for i in 1..path.len() {
            let w = unwound_path_sum(&path, i);
            let el = path[i];
            if let Some(f) = el.feature {
                phi[f] += w * (el.one - el.zero) * node.value;
            }
        }
        return;
    };
    let (hot, cold) = if goes_left(k) { (l, r) } else { (r, l) };
    let (wl, wr) = branch_shares(nodes, k, l, r);
    let (hot_zero, cold_zero) = if hot == l { (wl, wr) } else { (wr, wl) };
    let (mut incoming_zero, mut incoming_one) = (1.0, 1.0);
    if let Some(index) = path.iter().position(|e| e.feature == Some(node.feature)) {
        incoming_zero = path[index].zero;
        incoming_one = path[index].one;
        unwind_path(&mut path, index);
    }
    tree_shap_recurse(nodes, hot, goes_left, phi, &path, hot_zero * incoming_zero, incoming_one, Some(node.feature));
    tree_shap_recurse(nodes, cold, goes_left, phi, &path, cold_zero * incoming_zero, 0.0, Some(node.feature));
}

/// Path-dependent TreeSHAP (Lundberg, Erion et al. 2020, Algorithm 2): the
/// exact Shapley values of one row's tree output, adding them to `phi`
/// (one entry per predictor). `goes_left(k)` says which way the row goes at
/// split node `k`. The values sum to the row's output minus
/// [`tree_expected_value`].
///
/// # Panics
/// If a node's feature is beyond `phi`.
pub fn tree_shap(nodes: &[ShapNode], goes_left: &dyn Fn(usize) -> bool, phi: &mut [f64]) {
    if nodes.is_empty() {
        return;
    }
    tree_shap_recurse(nodes, 0, goes_left, phi, &[], 1.0, 1.0, None);
}

/// Path-dependent Shapley values by brute force (Lundberg, Erion et al.
/// 2020, Algorithm 1 for every coalition): slow (`2ᵖ` tree walks), for
/// checking [`tree_shap`].
#[cfg(test)]
#[must_use]
pub(crate) fn tree_shap_brute_force(nodes: &[ShapNode], goes_left: &dyn Fn(usize) -> bool, n_features: usize) -> Vec<f64> {
    fn expected(nodes: &[ShapNode], k: usize, goes_left: &dyn Fn(usize) -> bool, mask: usize) -> f64 {
        let n = &nodes[k];
        match n.children {
            None => n.value,
            Some((l, r)) => {
                if mask >> n.feature & 1 == 1 {
                    expected(nodes, if goes_left(k) { l } else { r }, goes_left, mask)
                } else {
                    let (wl, wr) = branch_shares(nodes, k, l, r);
                    wl * expected(nodes, l, goes_left, mask) + wr * expected(nodes, r, goes_left, mask)
                }
            }
        }
    }
    let p = n_features;
    let value: Vec<f64> = (0..1usize << p).map(|mask| expected(nodes, 0, goes_left, mask)).collect();
    let mut phi = vec![0.0; p];
    for mask in 0..1usize << p {
        let s = mask.count_ones() as usize;
        for (j, f) in phi.iter_mut().enumerate() {
            if mask >> j & 1 == 0 {
                *f += shapley_weight(p, s) * (value[mask | 1 << j] - value[mask]);
            }
        }
    }
    phi
}

/// The nodes of the subtree of a CART tree for `alpha` (pruned nodes become
/// leaves), each node's output the mean response, or the probability of
/// `class` for a classification tree; covers are the training rows.
#[must_use]
pub fn cart_shap_nodes(tree: &Tree, alpha: f64, class: usize) -> Vec<ShapNode> {
    tree.nodes
        .iter()
        .enumerate()
        .map(|(k, n)| ShapNode {
            feature: n.split.as_ref().map_or(0, |s| s.feature),
            children: if tree.is_leaf_at(k, alpha) || n.split.is_none() { None } else { n.children },
            cover: n.cover as f64,
            value: if tree.n_classes == 0 { n.mean } else { n.probabilities().get(class).copied().unwrap_or(0.0) },
        })
        .collect()
}

/// Exact path-dependent Shapley values (TreeSHAP) of a CART tree's output
/// for the row with predictor values `value(j)`, among `n_features`
/// predictors: `(φ, expected output)`. A row missing a split's predictor
/// goes the way its surrogates send it, and that split's predictor is
/// credited.
#[must_use]
pub fn cart_tree_shap(
    tree: &Tree,
    alpha: f64,
    class: usize,
    value: &dyn Fn(usize) -> Value,
    n_features: usize,
) -> (Vec<f64>, f64) {
    let nodes = cart_shap_nodes(tree, alpha, class);
    let goes_left = |k: usize| tree.nodes[k].split.as_ref().is_some_and(|s| crate::tree::route(s, value));
    let mut phi = vec![0.0; n_features];
    tree_shap(&nodes, &goes_left, &mut phi);
    (phi, tree_expected_value(&nodes))
}

/// TreeSHAP of a random forest's prediction (the mean response, or the
/// probability of `class`): the mean of its trees' values.
#[must_use]
pub fn forest_tree_shap(
    forest: &Forest,
    class: usize,
    value: &dyn Fn(usize) -> Value,
    n_features: usize,
) -> (Vec<f64>, f64) {
    let mut phi = vec![0.0; n_features];
    let mut expected = 0.0;
    for tree in &forest.trees {
        let (p, e) = cart_tree_shap(tree, crate::forest::FULL_TREE, class, value, n_features);
        phi.iter_mut().zip(p).for_each(|(a, b)| *a += b);
        expected += e;
    }
    let b = forest.trees.len().max(1) as f64;
    (phi.iter().map(|v| v / b).collect(), expected / b)
}

/// TreeSHAP of a boosted model's score `score` (before the link: the
/// prediction for a continuous response, the log-odds of the second class
/// for two classes, a class's score for several): the sum of its trees'
/// values, the expected score including the starting score.
#[must_use]
pub fn boosted_tree_shap(
    model: &Boosted,
    score: usize,
    value: &dyn Fn(usize) -> Value,
    n_features: usize,
) -> (Vec<f64>, f64) {
    let mut phi = vec![0.0; n_features];
    let mut expected = model.base.get(score).copied().unwrap_or(0.0);
    for round in &model.trees {
        let Some(tree) = round.get(score) else { continue };
        let nodes: Vec<ShapNode> = tree
            .nodes
            .iter()
            .map(|n| ShapNode {
                feature: n.split.as_ref().map_or(0, |s| s.feature),
                children: if n.split.is_some() { n.children } else { None },
                cover: n.count as f64,
                value: n.value,
            })
            .collect();
        let goes_left =
            |k: usize| tree.nodes[k].split.as_ref().is_some_and(|s| crate::boost::goes_left(s, value(s.feature)));
        tree_shap(&nodes, &goes_left, &mut phi);
        expected += tree_expected_value(&nodes);
    }
    (phi, expected)
}

/// Rows chosen evenly through `rows` (every `rows.len() / k`-th one), at
/// most `k` of them: a deterministic sample for background and explained
/// rows.
#[must_use]
pub fn even_sample(rows: &[usize], k: usize) -> Vec<usize> {
    if rows.len() <= k {
        return rows.to_vec();
    }
    (0..k).map(|i| rows[i * rows.len() / k]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(z: &[f64]) -> f64 {
        2.0 * z[0] + z[1] * z[2] + (z[3] * 0.5).sin() - z[0] * z[3]
    }

    fn predictor() -> impl FnMut(&[Vec<f64>]) -> Result<Vec<f64>> {
        |pts: &[Vec<f64>]| Ok(pts.iter().map(|z| f(z)).collect())
    }

    fn background() -> Vec<Vec<f64>> {
        (0..7)
            .map(|i| {
                let t = f64::from(i);
                vec![t * 0.3 - 1.0, (t * 1.7).cos(), t * 0.5, 2.0 - t * 0.4]
            })
            .collect()
    }

    #[test]
    fn shapley_weights_sum_to_one_over_sizes() {
        for p in 1..8 {
            // Σ_s C(p−1, s) w(s) = 1.
            let mut c = 1.0;
            let mut total = 0.0;
            for s in 0..p {
                total += c * shapley_weight(p, s);
                c = c * (p - 1 - s) as f64 / (s + 1) as f64;
            }
            assert!((total - 1.0).abs() < 1e-12, "p {p}: {total}");
        }
    }

    #[test]
    fn exact_shapley_is_efficient_and_additive_for_linear_models() {
        let bg = background();
        let x = vec![0.7, -0.2, 1.5, 0.3];
        let mut pr = predictor();
        let s = exact_shapley(&x, &bg, &mut pr).unwrap();
        let sum: f64 = s.values.iter().sum();
        assert!((s.baseline + sum - f(&x)).abs() < 1e-12);
        // A linear model: φⱼ = βⱼ (xⱼ − mean bⱼ).
        let mut lin = |pts: &[Vec<f64>]| Ok(pts.iter().map(|z| 3.0 * z[0] - 2.0 * z[2]).collect());
        let s = exact_shapley(&x, &bg, &mut lin).unwrap();
        let mean = |j: usize| bg.iter().map(|b| b[j]).sum::<f64>() / bg.len() as f64;
        assert!((s.values[0] - 3.0 * (x[0] - mean(0))).abs() < 1e-12);
        assert!((s.values[2] + 2.0 * (x[2] - mean(2))).abs() < 1e-12);
        assert!(s.values[1].abs() < 1e-12 && s.values[3].abs() < 1e-12, "dummy players get zero");
    }

    #[test]
    fn sampled_shapley_converges_to_exact_and_is_efficient() {
        let bg = background();
        let x = vec![0.7, -0.2, 1.5, 0.3];
        let mut pr = predictor();
        let exact = exact_shapley(&x, &bg, &mut pr).unwrap();
        let s = sampled_shapley(&x, &bg, 400, 7, &mut pr).unwrap();
        let sum: f64 = s.values.iter().sum();
        assert!((s.baseline + sum - s.prediction).abs() < 1e-12, "every ordering is efficient");
        let se = s.standard_errors.as_ref().unwrap();
        for j in 0..4 {
            assert!(
                (s.values[j] - exact.values[j]).abs() < 4.0 * se[j] + 1e-12,
                "{j}: {} vs {}",
                s.values[j],
                exact.values[j]
            );
        }
        // With two predictors one antithetic pair visits both orderings:
        // exact.
        let mut two = |pts: &[Vec<f64>]| Ok(pts.iter().map(|z| z[0] * z[1] + z[0]).collect());
        let bg2: Vec<Vec<f64>> = bg.iter().map(|b| b[..2].to_vec()).collect();
        let e = exact_shapley(&x[..2], &bg2, &mut two).unwrap();
        let s = sampled_shapley(&x[..2], &bg2, 1, 3, &mut two).unwrap();
        for j in 0..2 {
            assert!((e.values[j] - s.values[j]).abs() < 1e-12);
        }
    }

    #[test]
    fn partial_dependence_averages_ice_curves() {
        let rows = background();
        let grid = numeric_grid(&rows.iter().map(|r| r[2]).collect::<Vec<_>>(), 5);
        assert_eq!(grid.len(), 5);
        assert_eq!(grid[0], 0.0);
        assert_eq!(grid[4], 3.0);
        let mut pr = predictor();
        let pd = partial_dependence(&rows, 2, &grid, &mut pr).unwrap();
        for (g, &v) in grid.iter().enumerate() {
            let want: f64 = rows
                .iter()
                .map(|r| {
                    let mut z = r.clone();
                    z[2] = v;
                    f(&z)
                })
                .sum::<f64>()
                / rows.len() as f64;
            assert!((pd.average[g] - want).abs() < 1e-12);
        }
        let c = pd.centred(0);
        assert!(c.ice.iter().all(|curve| curve[0] == 0.0));
        // Distinct values are the grid when there are few.
        assert_eq!(numeric_grid(&[3.0, 1.0, 3.0, f64::NAN], 10), vec![1.0, 3.0]);
    }

    /// A small tree on three predictors, splitting twice on predictor 0.
    fn small_tree() -> Vec<ShapNode> {
        let n = |feature, children, cover, value| ShapNode { feature, children, cover, value };
        vec![
            n(0, Some((1, 2)), 100.0, 0.0),
            n(1, Some((3, 4)), 60.0, 0.0),
            n(0, Some((5, 6)), 40.0, 0.0),
            n(0, None, 25.0, 1.0),
            n(2, Some((7, 8)), 35.0, 0.0),
            n(0, None, 10.0, 4.0),
            n(0, None, 30.0, -2.0),
            n(0, None, 20.0, 3.0),
            n(0, None, 15.0, 0.5),
        ]
    }

    #[test]
    fn tree_shap_matches_brute_force_and_is_efficient() {
        let nodes = small_tree();
        let e = tree_expected_value(&nodes);
        for route in 0..32usize {
            // Each split node's direction from a bit of `route`.
            let split_nodes = [0usize, 1, 2, 4];
            let goes_left = |k: usize| split_nodes.iter().position(|&s| s == k).is_some_and(|b| route >> b & 1 == 1);
            let mut phi = vec![0.0; 3];
            tree_shap(&nodes, &goes_left, &mut phi);
            let brute = tree_shap_brute_force(&nodes, &goes_left, 3);
            for j in 0..3 {
                assert!((phi[j] - brute[j]).abs() < 1e-12, "route {route} feature {j}: {} vs {}", phi[j], brute[j]);
            }
            let mut k = 0;
            while let Some((l, r)) = nodes[k].children {
                k = if goes_left(k) { l } else { r };
            }
            assert!((e + phi.iter().sum::<f64>() - nodes[k].value).abs() < 1e-12);
        }
    }

    #[test]
    fn model_tree_shap_is_efficient() {
        use crate::{BoostOptions, ForestOptions, Target, TreeOptions, fit_boosted, fit_forest, fit_tree};
        let n = 120;
        let x0: Vec<f64> = (0..n).map(|i| ((i * 37) % 101) as f64 / 10.0).collect();
        let x1: Vec<f64> = (0..n).map(|i| ((i * 53) % 97) as f64 / 9.0).collect();
        let c: Vec<Option<usize>> = (0..n).map(|i| Some(i % 3)).collect();
        let features = vec![
            crate::Feature::Numeric(x0.clone()),
            crate::Feature::Numeric(x1.clone()),
            crate::Feature::Categorical { codes: c, levels: 3 },
        ];
        let y: Vec<f64> = (0..n).map(|i| x0[i] * x1[i] + if i % 3 == 1 { 4.0 } else { 0.0 }).collect();
        let rows: Vec<usize> = (0..n).collect();
        let target = Target::Regression(y);
        let tree = fit_tree(&features, &target, &rows, &TreeOptions::default()).unwrap();
        let forest =
            fit_forest(&features, &target, &rows, &ForestOptions { trees: 20, ..ForestOptions::default() }).unwrap();
        let boosted =
            fit_boosted(&features, &target, &rows, &[], &BoostOptions { rounds: 30, ..BoostOptions::default() })
                .unwrap();
        for i in [0, 17, 63] {
            let value = |j: usize| features[j].value(i);
            let (phi, e) = cart_tree_shap(&tree, 0.0, 0, &value, 3);
            let leaf = &tree.nodes[tree.leaf_for(&value, 0.0)];
            assert!((e + phi.iter().sum::<f64>() - leaf.mean).abs() < 1e-9);
            let (phi, e) = forest_tree_shap(&forest, 0, &value, 3);
            assert!((e + phi.iter().sum::<f64>() - forest.predict(&value)[0]).abs() < 1e-9);
            // The baseline weights branches by their training rows: each tree's
            // expected value is the mean response of its own (bootstrap) sample,
            // although a forest keeps no row lists.
            assert!(forest.trees.iter().all(|t| t.nodes.iter().all(|n| n.rows.is_empty())));
            let roots = forest.trees.iter().map(|t| t.nodes[0].mean).sum::<f64>() / forest.trees.len() as f64;
            assert!((e - roots).abs() < 1e-9, "baseline {e}, mean of the trees' samples {roots}");
            let (phi, e) = boosted_tree_shap(&boosted, 0, &value, 3);
            assert!((e + phi.iter().sum::<f64>() - boosted.predict(&value)[0]).abs() < 1e-9);
        }
    }

    #[test]
    fn even_sample_spreads_rows() {
        assert_eq!(even_sample(&[1, 2, 3], 5), vec![1, 2, 3]);
        assert_eq!(even_sample(&(0..10).collect::<Vec<_>>(), 5), vec![0, 2, 4, 6, 8]);
    }
}
