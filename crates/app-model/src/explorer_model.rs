//! The fitted model behind a report's Response Explorer, for views that
//! draw the explorer outside the desktop report (the iPhone app).
//!
//! The desktop report keeps each fitted analysis while it is open and
//! draws the explorer from it when the report's options turn it on. A
//! view that only holds the saved request (analysis, columns and display
//! options) fits the model again here and gets it as a
//! [`SurfaceModel`], whose [`crate::surface_profiler::profile`] gives the
//! explorer's panels at any settings.

use stat_core::Result;
use stat_data::{DataTable, RowStateManager};

use crate::project::SavedReport;
use crate::surface_profiler::SurfaceModel;

/// A report's explorer: its heading and the fitted model it explores.
pub struct ExplorerModel {
    /// Heading of the explorer section, as the desktop report shows it
    /// (e.g. "Response Explorer", "Curve Explorer").
    pub title: &'static str,
    /// The fitted model.
    pub model: Box<dyn SurfaceModel>,
}

impl std::fmt::Debug for ExplorerModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExplorerModel").field("title", &self.title).field("response", &self.model.response_name()).finish()
    }
}

fn boxed<M: SurfaceModel + 'static>(title: &'static str, model: M) -> ExplorerModel {
    ExplorerModel { title, model: Box::new(model) }
}

/// Whether `saved` shows a Response Explorer (its options turn it on and
/// the analysis has one).
#[must_use]
pub fn shows_explorer(saved: &SavedReport) -> bool {
    match saved {
        SavedReport::Scoped { report, .. } => shows_explorer(report),
        SavedReport::Linear { options, .. } => options.show_profiler,
        SavedReport::Surface { options, .. } => options.show_profiler,
        SavedReport::Stepwise { options, .. } => options.show_profiler,
        SavedReport::Glm { profilers, .. }
        | SavedReport::Mixed { profilers, .. }
        | SavedReport::RegressionModel { profilers, .. }
        | SavedReport::ProportionalHazards { profilers, .. }
        | SavedReport::SurvivalRegression { profilers, .. }
        | SavedReport::Regularized { profilers, .. }
        | SavedReport::DecisionTree { profilers, .. }
        | SavedReport::RandomForest { profilers, .. }
        | SavedReport::BoostedTrees { profilers, .. }
        | SavedReport::PartialLeastSquares { profilers, .. }
        | SavedReport::SupportVectorMachine { profilers, .. }
        | SavedReport::Mars { profilers, .. }
        | SavedReport::Nonlinear { profilers, .. }
        | SavedReport::NeuralNetwork { profilers, .. }
        | SavedReport::GaussianProcess { profilers, .. }
        | SavedReport::FunctionalData { profilers, .. }
        | SavedReport::Mixture { profilers, .. } => profilers.show_profiler,
        _ => false,
    }
}

/// The model `saved`'s Response Explorer explores, fitted to `table` with
/// row states `rows` (a scoped report's filter applied), or `None` when
/// the report shows no explorer ([`shows_explorer`]) or its model has no
/// factors to explore.
///
/// # Errors
/// Whatever fitting the analysis reports.
pub fn explorer_model(saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> Result<Option<ExplorerModel>> {
    if !shows_explorer(saved) {
        return Ok(None);
    }
    fitted_model(saved, table, rows)
}

/// Whether `saved` shows a 3-D surface profiler (its options turn it on;
/// mixtures have none, since their components cannot vary independently).
#[must_use]
pub fn shows_surface(saved: &SavedReport) -> bool {
    match saved {
        SavedReport::Scoped { report, .. } => shows_surface(report),
        SavedReport::Linear { options, .. } => options.show_surface_profiler,
        SavedReport::Surface { options, .. } => options.show_surface_profiler,
        SavedReport::Stepwise { options, .. } => options.show_surface_profiler,
        SavedReport::Glm { profilers, .. }
        | SavedReport::Mixed { profilers, .. }
        | SavedReport::RegressionModel { profilers, .. }
        | SavedReport::ProportionalHazards { profilers, .. }
        | SavedReport::SurvivalRegression { profilers, .. }
        | SavedReport::Regularized { profilers, .. }
        | SavedReport::DecisionTree { profilers, .. }
        | SavedReport::RandomForest { profilers, .. }
        | SavedReport::BoostedTrees { profilers, .. }
        | SavedReport::PartialLeastSquares { profilers, .. }
        | SavedReport::SupportVectorMachine { profilers, .. }
        | SavedReport::Mars { profilers, .. }
        | SavedReport::Nonlinear { profilers, .. }
        | SavedReport::NeuralNetwork { profilers, .. }
        | SavedReport::GaussianProcess { profilers, .. }
        | SavedReport::FunctionalData { profilers, .. } => profilers.show_surface_profiler,
        _ => false,
    }
}

/// Whether `saved`'s 3-D surface profiler shows the observed rows.
#[must_use]
pub fn surface_shows_observed(saved: &SavedReport) -> bool {
    match saved {
        SavedReport::Scoped { report, .. } => surface_shows_observed(report),
        SavedReport::Linear { options, .. } => options.show_surface_observed,
        SavedReport::Surface { options, .. } => options.show_surface_observed,
        SavedReport::Stepwise { options, .. } => options.show_observed,
        SavedReport::Glm { profilers, .. }
        | SavedReport::Mixed { profilers, .. }
        | SavedReport::RegressionModel { profilers, .. }
        | SavedReport::ProportionalHazards { profilers, .. }
        | SavedReport::SurvivalRegression { profilers, .. }
        | SavedReport::Regularized { profilers, .. }
        | SavedReport::DecisionTree { profilers, .. }
        | SavedReport::RandomForest { profilers, .. }
        | SavedReport::BoostedTrees { profilers, .. }
        | SavedReport::PartialLeastSquares { profilers, .. }
        | SavedReport::SupportVectorMachine { profilers, .. }
        | SavedReport::Mars { profilers, .. }
        | SavedReport::Nonlinear { profilers, .. }
        | SavedReport::NeuralNetwork { profilers, .. }
        | SavedReport::GaussianProcess { profilers, .. }
        | SavedReport::FunctionalData { profilers, .. } => profilers.show_observed,
        _ => false,
    }
}

/// The model `saved`'s 3-D surface profiler draws, fitted as for
/// [`explorer_model`], or `None` when the report shows no surface
/// ([`shows_surface`]) or its model has fewer than two continuous factors
/// that vary independently.
///
/// # Errors
/// Whatever fitting the analysis reports.
pub fn surface_model(saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> Result<Option<ExplorerModel>> {
    if !shows_surface(saved) {
        return Ok(None);
    }
    Ok(fitted_model(saved, table, rows)?.filter(|e| {
        e.model.independent_factors() && e.model.profile_factors().iter().filter(|f| f.is_continuous()).count() >= 2
    }))
}

/// The fitted model of a report with profilers, whether or not they show.
fn fitted_model(saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> Result<Option<ExplorerModel>> {
    const RESPONSE: &str = "Response Explorer";
    Ok(match saved {
        SavedReport::Scoped { scope, report } => {
            return match scope.apply(table, rows) {
                Some(filtered) => fitted_model(report, table, &filtered),
                None => fitted_model(report, table, rows),
            };
        }
        SavedReport::Linear { spec, .. } => Some(boxed(RESPONSE, crate::LinearModelAnalysis::run(table, rows, spec)?)),
        SavedReport::Surface { request, .. } => Some(boxed(RESPONSE, crate::SurfaceAnalysis::run(table, rows, request)?)),
        SavedReport::Stepwise { request, .. } => crate::StepwiseAnalysis::run(table, rows, request)?
            .selected()
            .cloned()
            .map(|m| boxed("Selected Model: Response Explorer", m)),
        SavedReport::Glm { request, .. } => Some(boxed(RESPONSE, crate::GlmAnalysis::run(table, rows, request)?)),
        SavedReport::Mixed { request, .. } => {
            let a = crate::MixedAnalysis::run(table, rows, request)?;
            (!a.request().predictors.is_empty()).then(|| boxed(RESPONSE, a))
        }
        SavedReport::RegressionModel { request, .. } => {
            Some(boxed(RESPONSE, crate::RegressionModelAnalysis::run(table, rows, request)?))
        }
        SavedReport::ProportionalHazards { request, .. } => {
            Some(boxed(RESPONSE, crate::ProportionalHazardsAnalysis::run(table, rows, request)?))
        }
        SavedReport::SurvivalRegression { request, .. } => {
            let a = crate::SurvivalRegressionAnalysis::run(table, rows, request)?;
            (!a.request().predictors.is_empty()).then(|| boxed(RESPONSE, a))
        }
        SavedReport::Regularized { request, .. } => {
            Some(boxed(RESPONSE, crate::RegularizedAnalysis::run(table, rows, request)?))
        }
        SavedReport::DecisionTree { request, .. } => Some(boxed(RESPONSE, crate::TreeAnalysis::run(table, rows, request)?)),
        SavedReport::RandomForest { request, .. } => {
            Some(boxed(RESPONSE, crate::ForestAnalysis::run(table, rows, request)?))
        }
        SavedReport::BoostedTrees { request, .. } => Some(boxed(RESPONSE, crate::BoostAnalysis::run(table, rows, request)?)),
        SavedReport::PartialLeastSquares { request, .. } => {
            Some(boxed(RESPONSE, crate::PlsAnalysis::run(table, rows, request)?))
        }
        SavedReport::SupportVectorMachine { request, .. } => {
            Some(boxed(RESPONSE, crate::SvmAnalysis::run(table, rows, request)?))
        }
        SavedReport::Mars { request, .. } => Some(boxed(RESPONSE, crate::MarsAnalysis::run(table, rows, request)?)),
        SavedReport::Nonlinear { request, .. } => {
            let a = crate::NonlinearAnalysis::run(table, rows, request)?;
            a.surface_model().is_some().then(|| boxed(RESPONSE, a))
        }
        SavedReport::NeuralNetwork { request, .. } => {
            Some(boxed(RESPONSE, crate::NeuralAnalysis::run(table, rows, request)?))
        }
        SavedReport::GaussianProcess { request, .. } => {
            Some(boxed(RESPONSE, crate::GaussianProcessAnalysis::run(table, rows, request)?))
        }
        SavedReport::FunctionalData { request, .. } => {
            let a = crate::FunctionalAnalysis::run(table, rows, request)?;
            a.has_model().then(|| boxed("Curve Explorer", a))
        }
        SavedReport::Mixture { request, .. } => {
            Some(boxed("Response Explorer (mixture)", crate::MixtureAnalysis::run(table, rows, request)?))
        }
        _ => None,
    }
    .filter(|e| !e.model.profile_factors().is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface_profiler::profile;

    /// Every sample report whose options show a Response Explorer gives a
    /// fitted model whose profile has a panel per factor.
    #[test]
    fn sample_explorers_fit_and_profile() {
        let mut found = 0;
        for info in crate::sample::catalog() {
            let sample = (info.build)();
            let rows = RowStateManager::new(sample.table.n_rows());
            for saved in &sample.reports {
                if !shows_explorer(saved) {
                    continue;
                }
                let Some(e) = explorer_model(saved, &sample.table, &rows).expect("the sample report fits") else {
                    continue;
                };
                let settings = e.model.default_profile_settings();
                let p = profile(e.model.as_ref(), &settings).expect("a profile");
                assert_eq!(p.panels.len(), e.model.profile_factors().len(), "{}", info.name);
                found += 1;
            }
        }
        assert!(found >= 3, "only {found} sample explorers");
    }

    /// A linear model with two continuous factors gives a surface model when
    /// its 3-D profiler is on, and none when it is off.
    #[test]
    fn surface_models_follow_their_switch() {
        let sample = crate::sample::catalog()
            .into_iter()
            .map(|s| (s.build)())
            .find(|s| s.reports.iter().any(|r| matches!(r, SavedReport::Linear { .. })))
            .expect("a sample with a linear model");
        let rows = RowStateManager::new(sample.table.n_rows());
        let mut saved = sample.reports.iter().find(|r| matches!(r, SavedReport::Linear { .. })).unwrap().clone();
        if let SavedReport::Linear { options, .. } = &mut saved {
            options.show_surface_profiler = false;
        }
        assert!(surface_model(&saved, &sample.table, &rows).unwrap().is_none());
        if let SavedReport::Linear { options, .. } = &mut saved {
            options.show_surface_profiler = true;
        }
        let continuous = |e: &ExplorerModel| e.model.profile_factors().iter().filter(|f| f.is_continuous()).count();
        if let Some(e) = fitted_model(&saved, &sample.table, &rows).unwrap() {
            assert_eq!(surface_model(&saved, &sample.table, &rows).unwrap().is_some(), continuous(&e) >= 2);
        }
    }

    /// A report with the explorer switched off has none.
    #[test]
    fn switched_off_explorers_are_none() {
        let sample = crate::sample::catalog()
            .into_iter()
            .map(|s| (s.build)())
            .find(|s| s.reports.iter().any(|r| matches!(r, SavedReport::Linear { .. })))
            .expect("a sample with a linear model");
        let rows = RowStateManager::new(sample.table.n_rows());
        let mut saved = sample.reports.iter().find(|r| matches!(r, SavedReport::Linear { .. })).unwrap().clone();
        if let SavedReport::Linear { options, .. } = &mut saved {
            options.show_profiler = false;
        }
        assert!(explorer_model(&saved, &sample.table, &rows).unwrap().is_none());
        if let SavedReport::Linear { options, .. } = &mut saved {
            options.show_profiler = true;
        }
        assert!(explorer_model(&saved, &sample.table, &rows).unwrap().is_some());
    }
}
