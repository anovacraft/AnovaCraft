//! Results kept for as long as they stay true.
//!
//! The iPhone app asks for a report in several steps (its sections, its menu,
//! its plots, the table's list of report titles), each of which needs the
//! computed report. A computed report depends only on its request, its table
//! and the row states other than the selection, so the last few are kept and
//! handed out again while all three are unchanged. Nothing is kept until
//! [`enable`] is called: the desktop application holds its open reports
//! itself.

use std::sync::{Arc, Mutex, PoisonError};
use std::sync::atomic::{AtomicBool, Ordering};

use stat_core::Result;
use stat_data::{DataTable, MeasurementLevel, RowStateManager};

use crate::{ComputedReport, SavedReport, analysis_key, run_report};

/// One result and what it was worked out from.
#[derive(Debug)]
struct Entry<T> {
    table: u64,
    name: String,
    rows: Arc<RowStateManager>,
    saved: SavedReport,
    value: Arc<T>,
}

/// The most recently used results of one kind, by request, table revision
/// and row states (without the selection, which no analysis reads).
#[derive(Debug)]
pub struct Kept<T> {
    /// Most recently used last.
    entries: Vec<Entry<T>>,
}

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Table rows the kept results may add up to: a report's plots hold a point
/// per row, so fewer reports of large tables are kept.
const ROWS_KEPT: usize = 400_000;
/// Most and fewest results kept.
const MOST: usize = 32;
const FEWEST: usize = 2;

impl<T> Kept<T> {
    /// Nothing kept.
    #[must_use]
    pub const fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// The result kept for exactly this request, table and row states.
    pub fn get(&mut self, saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> Option<Arc<T>> {
        let i = self.entries.iter().rposition(|e| {
            e.table == table.revision() && e.name == table.name() && e.saved == *saved && e.rows.same_apart_from_selection(rows)
        })?;
        let entry = self.entries.remove(i);
        let value = Arc::clone(&entry.value);
        self.entries.push(entry);
        Some(value)
    }

    /// Keep `value`; the least recently used results go to make room.
    pub fn put(&mut self, saved: &SavedReport, table: &DataTable, rows: &RowStateManager, value: Arc<T>) {
        // Results of one table share a copy of its row states.
        let rows = self
            .entries
            .iter()
            .rev()
            .find(|e| e.rows.same_apart_from_selection(rows))
            .map_or_else(|| Arc::new(rows.clone()), |e| Arc::clone(&e.rows));
        self.entries.retain(|e| {
            !(e.table == table.revision() && e.name == table.name() && e.saved == *saved && Arc::ptr_eq(&e.rows, &rows))
        });
        self.entries.push(Entry { table: table.revision(), name: table.name().to_owned(), rows, saved: saved.clone(), value });
        let size = |e: &Entry<T>| e.rows.len();
        while self.entries.len() > FEWEST
            && (self.entries.len() > MOST || self.entries.iter().map(size).sum::<usize>() > ROWS_KEPT)
        {
            self.entries.remove(0);
        }
    }

    /// Drop everything kept.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// A column as titles know it: its name, its level and whether it is numeric.
type TitleColumn = (String, MeasurementLevel, bool);

/// A report's title, kept by what most titles are made of: the request and
/// the columns' names and kinds.
struct Title {
    columns: Vec<TitleColumn>,
    saved: SavedReport,
    title: String,
}

const TITLES_KEPT: usize = 500;

static ENABLED: AtomicBool = AtomicBool::new(false);
static REPORTS: Mutex<Kept<ComputedReport>> = Mutex::new(Kept::new());
static TITLES: Mutex<Vec<Title>> = Mutex::new(Vec::new());

fn reports() -> std::sync::MutexGuard<'static, Kept<ComputedReport>> {
    REPORTS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn titles() -> std::sync::MutexGuard<'static, Vec<Title>> {
    TITLES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Keep computed reports from now on (the iPhone app).
pub fn enable() {
    ENABLED.store(true, Ordering::Relaxed);
}

/// Drop the computed reports kept (their tables were closed).
pub fn clear() {
    reports().clear();
}

/// Keep `computed`, just worked out for `saved` on `table` with `rows` (when
/// [`enable`]d), so that showing it does not compute it again.
pub fn offer(saved: &SavedReport, table: &DataTable, rows: &RowStateManager, computed: &ComputedReport) {
    if ENABLED.load(Ordering::Relaxed) {
        keep(saved, table, rows, Arc::new(computed.clone()));
    }
}

fn keep(saved: &SavedReport, table: &DataTable, rows: &RowStateManager, computed: Arc<ComputedReport>) {
    if title_follows_names(saved) {
        let columns = names(table);
        let mut all = titles();
        all.retain(|t| !(t.saved == *saved && t.columns == columns));
        if all.len() >= TITLES_KEPT {
            all.remove(0);
        }
        all.push(Title { columns, saved: saved.clone(), title: computed.title.clone() });
    }
    reports().put(saved, table, rows, computed);
}

/// [`run_report`], or the report kept from an earlier call with the same
/// request, table and row states.
///
/// # Errors
/// As [`run_report`]; a failure is not kept.
pub fn computed(saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> Result<Arc<ComputedReport>> {
    if let Some(kept) = reports().get(saved, table, rows) {
        return Ok(kept);
    }
    let fresh = Arc::new(run_report(saved, table, rows)?);
    if ENABLED.load(Ordering::Relaxed) {
        keep(saved, table, rows, Arc::clone(&fresh));
    }
    Ok(fresh)
}

/// The report's title without computing the report again when only values
/// changed, for the analyses whose titles name only the analysis and its
/// columns. A report that cannot be computed goes by its analysis.
#[must_use]
pub fn title(saved: &SavedReport, table: &DataTable, rows: &RowStateManager) -> String {
    if title_follows_names(saved) {
        let columns = names(table);
        if let Some(t) = titles().iter().find(|t| t.saved == *saved && t.columns == columns) {
            return t.title.clone();
        }
    }
    computed(saved, table, rows).map_or_else(|_| analysis_key(saved, table), |c| c.title.clone())
}

fn names(table: &DataTable) -> Vec<TitleColumn> {
    table.columns().iter().map(|c| (c.name.clone(), c.level, c.as_numeric().is_some())).collect()
}

/// Whether the title says nothing worked out from the values. Only analyses
/// known to be so are listed: others name a model the data chose, a count or
/// a category (automatic exponential smoothing, mixtures, functional data,
/// logistic models and more).
fn title_follows_names(saved: &SavedReport) -> bool {
    matches!(
        saved.unscoped(),
        SavedReport::Linear { .. }
            | SavedReport::ControlChart { .. }
            | SavedReport::Gauge { .. }
            | SavedReport::Distribution { .. }
            | SavedReport::Bivariate { .. }
            | SavedReport::Pca { .. }
            | SavedReport::Correspondence { .. }
            | SavedReport::Correlations { .. }
            | SavedReport::RandomForest { .. }
            | SavedReport::Capability { .. }
            | SavedReport::Stepwise { .. }
            | SavedReport::BestSubsets { .. }
            | SavedReport::DistributionFit { .. }
            | SavedReport::OneSample { .. }
            | SavedReport::Groups { .. }
            | SavedReport::Scatter3d { .. }
            | SavedReport::Graph { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DistributionRequest, SavedReport};
    use stat_data::{CellValue, Column, SelectionMode};

    fn table() -> DataTable {
        DataTable::new("t", vec![Column::numeric("a", (0..30).map(f64::from).collect())]).unwrap()
    }

    fn report() -> SavedReport {
        SavedReport::Distribution { request: DistributionRequest::new(0), options: Default::default() }
    }

    /// The same computed report is handed out until the request, the data or
    /// a row's exclusion changes; selecting rows, or row states made anew
    /// with the same content, keep it.
    #[test]
    fn a_report_is_computed_again_only_when_something_it_uses_changed() {
        enable();
        let (mut t, saved) = (table(), report());
        let mut rows = RowStateManager::new(30);
        let first = computed(&saved, &t, &rows).unwrap();
        rows.select([1, 2], SelectionMode::Replace);
        assert!(Arc::ptr_eq(&first, &computed(&saved, &t, &rows).unwrap()), "a selection changes no report");
        let mut again = RowStateManager::new(30);
        assert!(Arc::ptr_eq(&first, &computed(&saved, &t, &again).unwrap()), "equal row states");
        again.set_excluded([0], true);
        let without = computed(&saved, &t, &again).unwrap();
        assert!(!Arc::ptr_eq(&first, &without));
        assert_eq!(*without, run_report(&saved, &t, &again).unwrap());
        t.set_value(5, 0, CellValue::Number(1000.0)).unwrap();
        let edited = computed(&saved, &t, &rows).unwrap();
        assert_eq!(*edited, run_report(&saved, &t, &rows).unwrap());
        assert_ne!(*edited, *first);
    }

    /// The title of an edited table's report needs no run; a renamed column
    /// shows in it.
    #[test]
    fn titles_follow_names_not_values() {
        enable();
        let (mut t, saved) = (table(), report());
        let rows = RowStateManager::new(30);
        let before = title(&saved, &t, &rows);
        assert_eq!(before, run_report(&saved, &t, &rows).unwrap().title);
        t.set_value(5, 0, CellValue::Number(1000.0)).unwrap();
        assert_eq!(title(&saved, &t, &rows), before);
        assert!(reports().get(&saved, &t, &rows).is_none(), "the title did not run the report");
        t.rename_column(0, "b").unwrap();
        assert_eq!(title(&saved, &t, &rows), run_report(&saved, &t, &rows).unwrap().title);
        assert_ne!(title(&saved, &t, &rows), before);
    }

    /// Large tables keep fewer reports, but always the last ones.
    #[test]
    fn large_tables_keep_fewer_results() {
        let t = table();
        let mut kept: Kept<usize> = Kept::new();
        let rows = RowStateManager::new(150_000);
        let request = |i: usize| SavedReport::Distribution { request: DistributionRequest::new(i), options: Default::default() };
        for i in 0..5 {
            kept.put(&request(i), &t, &rows, Arc::new(i));
        }
        assert!(kept.get(&request(2), &t, &rows).is_none());
        assert_eq!(*kept.get(&request(3), &t, &rows).unwrap(), 3);
        assert_eq!(*kept.get(&request(4), &t, &rows).unwrap(), 4);
    }
}
