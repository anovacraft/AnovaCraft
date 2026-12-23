use super::*;
use crate::project::{report_from_json, report_to_json};
use stat_data::Column;

/// Counts with extra zeros, a proportion, a positive amount with zeros, a
/// rare binary outcome and a response with an outlier, against two
/// predictors (one continuous, one categorical).
fn table() -> DataTable {
    let n = 60;
    let x: Vec<f64> = (0..n).map(|i| f64::from(i % 12) / 4.0).collect();
    let g: Vec<String> = (0..n).map(|i| ["a", "b", "c"][i as usize % 3].to_owned()).collect();
    let factor = [0.3, 0.6, 1.0, 1.6, 2.5];
    let count: Vec<f64> = (0..n)
        .map(
            |i| if i % 5 == 0 { 0.0 } else { ((0.2 + 0.4 * x[i as usize]).exp() * factor[i as usize * 3 % 5]).round() },
        )
        .collect();
    let prop: Vec<f64> = (0..n)
        .map(|i| {
            let m = 1.0 / (1.0 + (-(-0.5 + 0.4 * x[i as usize])).exp());
            (m + 0.15 * (f64::from(i) * 1.3).sin()).clamp(0.02, 0.98)
        })
        .collect();
    let amount: Vec<f64> = (0..n)
        .map(|i| if i % 4 == 1 { 0.0 } else { (0.3 + 0.3 * x[i as usize]).exp() * factor[i as usize * 2 % 5] })
        .collect();
    let event: Vec<String> =
        (0..n).map(|i| if x[i as usize] > 2.0 && i % 2 == 0 { "yes" } else { "no" }.to_owned()).collect();
    let mut noisy: Vec<f64> = (0..n).map(|i| 1.0 + 2.0 * x[i as usize] + 0.3 * (f64::from(i) * 2.1).sin()).collect();
    noisy[7] += 25.0;
    DataTable::new(
        "t",
        vec![
            Column::numeric("x", x),
            Column::text("g", g),
            Column::numeric("count", count),
            Column::numeric("prop", prop),
            Column::numeric("amount", amount),
            Column::text("event", event),
            Column::numeric("noisy", noisy),
        ],
    )
    .unwrap()
}

fn response_for(model: RegressionModel) -> usize {
    match model {
        RegressionModel::Beta => 3,
        RegressionModel::Tweedie => 4,
        RegressionModel::FirthLogistic => 5,
        RegressionModel::Quantile | RegressionModel::RobustHuber | RegressionModel::RobustBisquare => 6,
        _ => 2,
    }
}

#[test]
fn every_model_runs_reports_and_round_trips() {
    let t = table();
    let rows = RowStateManager::new(t.n_rows());
    for model in RegressionModel::ALL {
        let mut request = RegressionModelRequest::new(model, response_for(model), vec![0, 1]);
        if model.has_zero_part() {
            request.zero_predictors = Some(vec![0]);
        }
        if model == RegressionModel::Quantile {
            request.quantiles = vec![0.25, 0.5, 0.75];
        }
        let a = RegressionModelAnalysis::run(&t, &rows, &request).unwrap_or_else(|e| panic!("{model:?}: {e}"));
        let sections = a.sections();
        assert!(sections.iter().any(|s| s.kind == SectionKind::EffectPareto), "{model:?}");
        assert!(sections.iter().any(|s| s.kind == SectionKind::ModelPartEstimates(0)), "{model:?}");
        assert!(a.title().starts_with(model.label()), "{}", a.title());
        let formula = a.prediction_formula().unwrap_or_else(|e| panic!("{model:?}: {e}"));
        assert!(!formula.is_empty());
        let columns = a.saveable_columns();
        assert_eq!(columns[0].key, "predicted");
        // The saved prediction agrees with the fit for the rows used.
        let fitted = a.fit.fitted();
        for (k, &r) in a.data.rows_used.iter().enumerate() {
            assert!((columns[0].values[r] - fitted[k]).abs() <= 1e-8 * (1.0 + fitted[k].abs()), "{model:?} row {r}");
        }
        // The formula evaluates to the same predictions.
        let saved = SavedReport::RegressionModel { request: request.clone(), profilers: ProfilerOptions::default() };
        let json = report_to_json(&saved, &t);
        assert_eq!(report_from_json(&json, &t).unwrap(), saved, "{model:?}");
    }
}

#[test]
fn prediction_formulas_reproduce_the_fit() {
    let t = table();
    let rows = RowStateManager::new(t.n_rows());
    for model in [
        RegressionModel::ZeroInflatedNegativeBinomial,
        RegressionModel::HurdleNegativeBinomial,
        RegressionModel::HurdlePoisson,
        RegressionModel::Beta,
        RegressionModel::FirthLogistic,
    ] {
        let request = RegressionModelRequest::new(model, response_for(model), vec![0, 1]);
        let a = RegressionModelAnalysis::run(&t, &rows, &request).unwrap();
        let formula = a.prediction_formula().unwrap();
        let eval = crate::formula::evaluate(&t, None, &formula, 0..t.n_rows())
            .unwrap_or_else(|e| panic!("{model:?}: {e:?}\n{formula}"));
        let values: Vec<f64> = eval
            .values
            .iter()
            .map(|v| match v {
                crate::formula::FormulaValue::Number(x) => *x,
                _ => f64::NAN,
            })
            .collect();
        let fitted = a.fit.fitted();
        for (k, &r) in a.data.rows_used.iter().enumerate() {
            assert!(
                (values[r] - fitted[k]).abs() <= 1e-6 * (1.0 + fitted[k].abs()),
                "{model:?}: {} vs {}",
                values[r],
                fitted[k]
            );
        }
    }
}

#[test]
fn estimates_match_the_engines() {
    let t = table();
    let rows = RowStateManager::new(t.n_rows());
    // Robust Huber with one continuous predictor equals the engine fit.
    let request = RegressionModelRequest::new(RegressionModel::RobustHuber, 6, vec![0]);
    let a = RegressionModelAnalysis::run(&t, &rows, &request).unwrap();
    let x = Matrix::from_columns(&[t.column(0).unwrap().as_numeric().unwrap().to_vec()]).unwrap();
    let y = t.column(6).unwrap().as_numeric().unwrap().to_vec();
    let options = RobustRegressionOptions { names: vec!["x".into()], ..Default::default() };
    let direct = fit_robust_regression(&x, &y, &options).unwrap();
    let Fit::Robust(f) = &a.fit else { panic!() };
    assert_eq!(f.coefficients, direct.coefficients);
    // The outlier carries little weight.
    assert!(f.weights[7] < 0.2);
    // Count models list a comparison with simpler models.
    let request = RegressionModelRequest::new(RegressionModel::ZeroInflatedPoisson, 2, vec![0]);
    let a = RegressionModelAnalysis::run(&t, &rows, &request).unwrap();
    assert!(a.sections().iter().any(|s| s.kind == SectionKind::ModelComparison));
    let sections = a.sections();
    let freq = sections.iter().find(|s| s.kind == SectionKind::CountFrequencies).unwrap();
    // The last row's expected count includes every larger count, so it is
    // labelled "or more" even when it is the largest observed count
    // (fix-plan D31, 263).
    let SectionContent::Table(tab) = &freq.content else { panic!() };
    let last = tab.rows.last().unwrap();
    assert!(last[0].ends_with(" or more"), "{last:?}");
    let total: f64 = tab.rows.iter().map(|r| r[2].parse::<f64>().unwrap()).sum();
    let n: usize = tab.rows.iter().map(|r| r[1].parse::<usize>().unwrap()).sum();
    assert!((total - n as f64).abs() < 1e-3 * n as f64, "expected counts add to n");
}

#[test]
fn bad_responses_are_refused() {
    let t = table();
    let rows = RowStateManager::new(t.n_rows());
    // A continuous, negative response for a count model.
    let request = RegressionModelRequest::new(RegressionModel::NegativeBinomial, 2, vec![0]);
    let mut negative = t.clone();
    negative.set_value(0, 2, stat_data::CellValue::Number(-3.0)).unwrap();
    assert!(RegressionModelAnalysis::run(&negative, &rows, &request).is_err());
    // A zero part predictor that is not a predictor.
    let mut request = RegressionModelRequest::new(RegressionModel::ZeroInflatedPoisson, 2, vec![0]);
    request.zero_predictors = Some(vec![3]);
    assert!(RegressionModelAnalysis::run(&t, &rows, &request).is_err());
}

/// The quantile profiler's note keeps the response name's case (fix-plan
/// D31, 612).
#[test]
fn quantile_note_keeps_the_column_name() {
    let mut t = table();
    t.rename_column(6, "Yield MPa").unwrap();
    let rows = RowStateManager::new(t.n_rows());
    let request = RegressionModelRequest { quantiles: vec![0.25], ..RegressionModelRequest::new(RegressionModel::Quantile, 6, vec![0]) };
    let a = RegressionModelAnalysis::run(&t, &rows, &request).unwrap();
    assert_eq!(crate::surface_profiler::SurfaceModel::profile_note(&a).unwrap(), "Predicted quantile 0.25 of Yield MPa.");
}
