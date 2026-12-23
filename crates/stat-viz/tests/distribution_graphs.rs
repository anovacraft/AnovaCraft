//! Integration tests for the empirical CDF layer, stacked area charts and
//! scatter plots with margin histograms: the whole pipeline from a table to
//! marks.

use stat_data::{Column, DataTable, RowStateManager, SelectionMode};
use stat_viz::{
    EcdfElement, EncodingPlan, GraphForm, GraphSpec, HistogramElement, LineConnect, LineElement, LineFill, Mark,
    PanelExtra, dkw_epsilon, stack_lines,
};

fn table() -> DataTable {
    DataTable::new(
        "t",
        vec![
            Column::numeric("x", vec![3.0, 1.0, 2.0, 2.0, 5.0, 4.0, 6.0, 8.0]),
            Column::numeric("y", vec![1.0, 2.0, 2.0, 3.0, 5.0, 4.0, 7.0, 9.0]),
            Column::text("g", ["a", "a", "a", "a", "b", "b", "b", "b"].map(String::from).to_vec()),
            Column::numeric("t", vec![1.0, 2.0, 3.0, 4.0, 1.0, 2.0, 3.0, 4.0]),
        ],
    )
    .unwrap()
}

fn lines(marks: &[Mark]) -> Vec<&Vec<[f64; 2]>> {
    marks.iter().filter_map(|m| if let Mark::Line { points, .. } = m { Some(points) } else { None }).collect()
}

#[test]
fn ecdf_layer_steps_to_one_with_band_and_selection() {
    let t = table();
    let mut state = RowStateManager::new(t.n_rows());
    let spec = GraphSpec {
        encoding: EncodingPlan { x: vec!["x".into()], ..Default::default() },
        points: None,
        ecdf: Some(EcdfElement { band: true, level: 0.95 }),
        ..GraphSpec::default()
    };
    assert_eq!(spec.y_title(&spec.frame(&t, &state).unwrap().panels[0].y), "Cumulative proportion");
    state.select([2], SelectionMode::Replace);
    let f = spec.frame(&t, &state).unwrap();
    let layer = &spec.layers(&f, &state)[0][0];
    let curve = lines(&layer.marks)[0];
    // Values 1, 2, 2, 3, 4, 5, 6, 8: F = 1/8, 3/8, 4/8, … 1.
    assert_eq!(curve[0], [1.0, 0.0]);
    assert_eq!(curve[1], [1.0, 0.125]);
    assert_eq!(curve[3], [2.0, 0.375]);
    assert_eq!(*curve.last().unwrap(), [8.0, 1.0]);
    let eps = dkw_epsilon(8.0, 0.95);
    let Some(Mark::Band { lower, upper, .. }) = layer.marks.iter().find(|m| matches!(m, Mark::Band { .. })) else {
        panic!("band")
    };
    assert!((upper[1][1] - (0.125_f64 + eps).min(1.0)).abs() < 1e-12);
    assert!(lower.iter().all(|p| p[1] >= 0.0));
    // Row 2 (x = 2) is ringed at the top of its step.
    assert!(layer.marks.iter().any(|m| matches!(m, Mark::Points { points, name, .. }
        if name == "Selected rows" && points == &vec![[2.0, 0.375]])));
    assert!(layer.key.iter().any(|k| k.label.contains("Dvoretzky")));
    // A vertical column makes the layer explain itself instead.
    let mut both = spec.clone();
    both.encoding.y = vec!["y".into()];
    let f = both.frame(&t, &state).unwrap();
    let layer = &both.layers(&f, &state)[0][0];
    assert!(layer.marks.is_empty() && !layer.notes.is_empty());
}

#[test]
fn stacked_areas_add_subgroups_at_shared_positions() {
    let t = table();
    let state = RowStateManager::new(t.n_rows());
    let mut spec = GraphSpec {
        encoding: EncodingPlan { x: vec!["t".into()], y: vec!["y".into()], color: Some("g".into()), ..Default::default() },
        points: None,
        line: Some(LineElement { connect: LineConnect::XOrder, fill: LineFill::Stacked, ..LineElement::default() }),
        ..GraphSpec::default()
    };
    let f = spec.frame(&t, &state).unwrap();
    let layer = &spec.layers(&f, &state)[0][0];
    let tops = lines(&layer.marks);
    assert_eq!(tops.len(), 2);
    // a: 1, 2, 2, 3; b stacked on it: 5, 4, 7, 9.
    assert_eq!(tops[0].iter().map(|p| p[1]).collect::<Vec<_>>(), [1.0, 2.0, 2.0, 3.0]);
    assert_eq!(tops[1].iter().map(|p| p[1]).collect::<Vec<_>>(), [6.0, 6.0, 9.0, 12.0]);
    assert_eq!(layer.marks.iter().filter(|m| matches!(m, Mark::Band { .. })).count(), 2);
    // Overlaid areas shade from zero.
    spec.line.as_mut().unwrap().fill = LineFill::Area;
    let layer = &spec.layers(&f, &state)[0][0];
    let Some(Mark::Band { lower, .. }) = layer.marks.iter().find(|m| matches!(m, Mark::Band { .. })) else { panic!() };
    assert!(lower.iter().all(|p| p[1] == 0.0));
    // Positions missing from one subgroup are interpolated, zero outside.
    let mut m = std::collections::BTreeMap::new();
    m.insert(0, vec![[0.0, 2.0], [2.0, 4.0]]);
    m.insert(1, vec![[1.0, 1.0], [3.0, 1.0]]);
    let s = stack_lines(&m);
    assert_eq!(s[&0], vec![(0.0, 0.0, 2.0), (1.0, 0.0, 3.0), (2.0, 0.0, 4.0), (3.0, 0.0, 0.0)]);
    assert_eq!(s[&1], vec![(0.0, 2.0, 2.0), (1.0, 3.0, 4.0), (2.0, 4.0, 5.0), (3.0, 0.0, 1.0)]);
    // A log scale cannot hold zero: lines only, with a note.
    spec.options.y_scale = stat_viz::AxisScale::Log10;
    let f = spec.frame(&t, &state).unwrap();
    let layer = &spec.layers(&f, &state)[0][0];
    assert!(layer.marks.iter().all(|m| !matches!(m, Mark::Band { .. })));
    assert!(layer.notes.iter().any(|n| n.contains("zero")));
}

#[test]
fn margins_form_has_scatter_and_two_histograms() {
    let t = table();
    let state = RowStateManager::new(t.n_rows());
    let spec = GraphSpec {
        encoding: EncodingPlan { x: vec!["x".into()], y: vec!["y".into()], ..Default::default() },
        form: GraphForm::Margins,
        ..GraphSpec::default()
    };
    let f = spec.frame(&t, &state).unwrap();
    assert_eq!((f.n_rows, f.n_cols, f.panels.len()), (2, 2, 3));
    let (rows, cols) = f.grid_shares();
    assert!((rows[0] - 0.25).abs() < 1e-12 && (cols[1] - 0.25).abs() < 1e-12);
    assert!(matches!(f.panels[0].extra, PanelExtra::MarginTop));
    assert!(matches!(f.panels[2].extra, PanelExtra::MarginRight));
    assert_eq!(f.panels[0].x.name, "x");
    assert_eq!(f.panels[2].y.name, "y");
    let layers = spec.layers(&f, &state);
    // The top histogram equals an ordinary histogram of x.
    let plain = GraphSpec {
        encoding: EncodingPlan { x: vec!["x".into()], ..Default::default() },
        points: None,
        histogram: Some(HistogramElement::default()),
        ..GraphSpec::default()
    };
    let pf = plain.frame(&t, &state).unwrap();
    let expected = &plain.layers(&pf, &state)[0][0].marks;
    let top: Vec<&Mark> = layers[0].iter().flat_map(|l| &l.marks).collect();
    assert_eq!(top, expected.iter().collect::<Vec<_>>());
    // The right one runs across: bars start at zero counts on the left.
    let right: Vec<&Mark> = layers[2].iter().flat_map(|l| &l.marks).collect();
    assert!(!right.is_empty());
    for m in &right {
        let Mark::Polygon { points, .. } = m else { panic!() };
        assert!(points.iter().any(|p| p[0] == 0.0));
        assert!(points.iter().all(|p| p[1] >= 0.0 && p[1] <= 10.0));
    }
    let total: usize = layers[2].iter().flat_map(|l| &l.regions).map(|r| r.rows.len()).sum();
    assert_eq!(total, 8);
    // The scatter panel draws points and no histogram.
    assert!(layers[1].iter().flat_map(|l| &l.marks).all(|m| matches!(m, Mark::Points { .. })));
    // Categorical columns are refused.
    let bad = GraphSpec { encoding: EncodingPlan { x: vec!["g".into()], y: vec!["y".into()], ..Default::default() }, ..spec };
    assert!(bad.frame(&t, &state).is_err());
}

/// Layers drawn with a row state shorter than the frame's table (as other
/// layers allow) count the rows they can see instead of panicking.
#[test]
fn a_short_row_state_does_not_panic() {
    let t = table();
    let full = RowStateManager::new(t.n_rows());
    let mut short = RowStateManager::new(2);
    short.select([1], SelectionMode::Replace);
    for spec in [
        GraphSpec {
            encoding: EncodingPlan { x: vec!["x".into()], ..Default::default() },
            points: None,
            ecdf: Some(EcdfElement { band: true, level: 0.95 }),
            ..GraphSpec::default()
        },
        GraphSpec {
            encoding: EncodingPlan { x: vec!["x".into()], ..Default::default() },
            points: None,
            histogram: Some(HistogramElement::default()),
            dot_plot: Some(stat_viz::DotPlotElement::default()),
            ..GraphSpec::default()
        },
    ] {
        let f = spec.frame(&t, &full).unwrap();
        assert!(!spec.layers(&f, &short)[0].is_empty());
    }
}
