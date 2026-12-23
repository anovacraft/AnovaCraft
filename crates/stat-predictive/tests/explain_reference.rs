//! Model explanation against scikit-learn 1.10.0 and shap 0.54.1 (see
//! `tests/data/explain_reference.py`): partial dependence and ICE curves
//! (`sklearn.inspection.partial_dependence`, brute force), exact
//! interventional Shapley values (`shap.explainers.Exact` with an
//! independent masker) and path-dependent TreeSHAP of scikit-learn trees
//! and a forest (`shap.TreeExplainer`), rebuilt node for node. Each
//! comparison is recorded in the validation record (`stat_core::accuracy`).

use stat_core::Result;
use stat_core::accuracy::record_value;
use stat_predictive::explain::{ShapNode, exact_shapley, partial_dependence, tree_expected_value, tree_shap};

type Line = (String, Vec<f64>);

fn read(name: &str) -> Vec<Line> {
    let path = format!("{}/tests/data/explain_{name}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut parts = l.split_whitespace();
            let key = parts.next().unwrap().to_string();
            (key, parts.map(|v| v.parse::<f64>().unwrap()).collect())
        })
        .collect()
}

fn lines<'a>(file: &'a [Line], key: &str) -> Vec<&'a Vec<f64>> {
    file.iter().filter(|(k, _)| k == key).map(|(_, v)| v).collect()
}

fn close(got: f64, want: f64, allowed: f64, what: &str) {
    record_value(file!(), what, got, want, allowed);
    assert!((got - want).abs() <= allowed, "{what}: {got} vs {want}");
}

/// The fixed function of the reference script.
fn f(x: &[f64]) -> f64 {
    2.0 * x[0] + x[1] * x[2] + (0.5 * x[3]).sin() - x[0] * x[3]
}

fn predict(points: &[Vec<f64>]) -> Result<Vec<f64>> {
    Ok(points.iter().map(|x| f(x)).collect())
}

fn data() -> Vec<Vec<f64>> {
    lines(&read("pdp"), "x").into_iter().cloned().collect()
}

#[test]
fn partial_dependence_matches_scikit_learn() {
    let file = read("pdp");
    let x = data();
    for j in 0..4 {
        let grid = &lines(&file, "grid").into_iter().find(|v| v[0] as usize == j).unwrap()[1..];
        let average = &lines(&file, "average").into_iter().find(|v| v[0] as usize == j).unwrap()[1..];
        let pd = partial_dependence(&x, j, grid, &mut predict).unwrap();
        for (g, (&got, &want)) in pd.average.iter().zip(average).enumerate() {
            close(got, want, 1e-12 * (1.0 + want.abs()), &format!("partial dependence x{j}[{g}]"));
        }
        for ice in lines(&file, "ice").into_iter().filter(|v| v[0] as usize == j) {
            let i = ice[1] as usize;
            for (g, (&got, &want)) in pd.ice[i].iter().zip(&ice[2..]).enumerate() {
                close(got, want, 1e-12 * (1.0 + want.abs()), &format!("ICE x{j} row {i}[{g}]"));
            }
        }
    }
}

#[test]
fn exact_shapley_matches_shap_exact_explainer() {
    let x = data();
    let background = &x[..10];
    for line in lines(&read("exact"), "shap") {
        let i = line[0] as usize;
        let s = exact_shapley(&x[i], background, &mut predict).unwrap();
        close(s.baseline, line[1], 1e-12, &format!("Shapley baseline row {i}"));
        for j in 0..4 {
            close(s.values[j], line[2 + j], 1e-12 * (1.0 + line[2 + j].abs()), &format!("Shapley row {i} x{j}"));
        }
    }
}

/// The trees of a reference file, as `(nodes, thresholds)` per tree.
fn trees(file: &[Line]) -> Vec<(Vec<ShapNode>, Vec<f64>)> {
    let mut out: Vec<(Vec<ShapNode>, Vec<f64>)> = Vec::new();
    for v in lines(file, "node") {
        let k = v[0] as usize;
        if out.len() <= k {
            out.push((Vec::new(), Vec::new()));
        }
        let (left, right) = (v[2], v[3]);
        out[k].0.push(ShapNode {
            feature: v[4].max(0.0) as usize,
            children: (left >= 0.0).then_some((left as usize, right as usize)),
            cover: v[6],
            value: v[7],
        });
        out[k].1.push(v[5]);
    }
    out
}

fn check_trees(name: &str) {
    let file = read(name);
    let x = data();
    let trees = trees(&file);
    let b = trees.len() as f64;
    for line in lines(&file, "shap") {
        let i = line[0] as usize;
        let mut phi = [0.0; 4];
        let mut expected = 0.0;
        for (nodes, thresholds) in &trees {
            // scikit-learn compares single-precision values with the threshold.
            let goes_left = |k: usize| f64::from(x[i][nodes[k].feature] as f32) <= thresholds[k];
            let mut one = vec![0.0; 4];
            tree_shap(nodes, &goes_left, &mut one);
            phi.iter_mut().zip(one).for_each(|(a, v)| *a += v / b);
            expected += tree_expected_value(nodes) / b;
        }
        close(expected, line[1], 1e-12 * (1.0 + line[1].abs()), &format!("TreeSHAP {name} expected value"));
        for j in 0..4 {
            let want = line[2 + j];
            close(phi[j], want, 1e-10 * (1.0 + want.abs()), &format!("TreeSHAP {name} row {i} x{j}"));
        }
    }
}

#[test]
fn tree_shap_matches_shap_for_a_regression_tree() {
    check_trees("tree_regression");
}

#[test]
fn tree_shap_matches_shap_for_a_classification_tree() {
    check_trees("tree_classification");
}

#[test]
fn tree_shap_matches_shap_for_a_forest() {
    check_trees("tree_forest");
}
