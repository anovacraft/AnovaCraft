//! Parquet, Stata and SAS transport files opened from File ▸ Open (and the
//! start page's Import chip): each opens as a new table without the Open
//! Data dialog, Stata value labels name the levels, and a SAS transport
//! library with two data sets opens as one project of two tables.

use super::*;

fn foreign(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app-model/tests/data/foreign").join(name)
}

fn message(gui: &Gui) -> String {
    gui.app().message.clone().map(|(m, _)| m).unwrap_or_default()
}

#[test]
fn start_page_offers_statistics_files() {
    let gui = Gui::start();
    assert!(gui.shows("Parquet, Stata, SAS"), "the Import chip for statistics files");
}

#[test]
fn stata_file_opens_with_value_labels() {
    let mut gui = Gui::start();
    gui.perform(Action::OpenPaths(vec![foreign("study_118_lsf.dta")]));
    assert!(gui.app().open_data.is_empty(), "no Open Data dialog for a Stata file");
    assert_eq!(gui.app().documents.len(), 1);
    let doc = &gui.app().documents[gui.app().active];
    assert_eq!(doc.table.name(), "study_118_lsf");
    assert_eq!(doc.table.n_rows(), 7);
    let group = doc.table.columns().iter().find(|c| c.name == "group").unwrap();
    assert_eq!(group.level, stat_data::MeasurementLevel::Nominal);
    assert_eq!(group.level_text(1), "Low dose");
    assert_eq!(group.cell_text(1), "2", "the cells keep the codes");
    let visit = doc.table.columns().iter().find(|c| c.name == "visit").unwrap();
    assert!(visit.temporal().is_some(), "%td dates open as dates");
    let note = message(&gui);
    assert!(note.contains("Stata data file (format 118)"), "{note}");
    gui.shot("statistics-file-stata");
}

#[test]
fn parquet_file_opens_as_a_table() {
    let mut gui = Gui::start();
    gui.perform(Action::OpenPaths(vec![foreign("mixed_zstd.parquet")]));
    assert_eq!(gui.app().documents.len(), 1);
    let doc = &gui.app().documents[gui.app().active];
    let names: Vec<&str> = doc.table.columns().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["id", "weight", "group", "city", "visit", "stamp", "f32", "flag", "level"]);
    assert_eq!(doc.table.columns()[3].cell_text(0), "Zürich");
}

#[test]
fn transport_library_opens_as_one_project() {
    let mut gui = Gui::start();
    gui.perform(Action::OpenPaths(vec![foreign("two_members.xpt")]));
    let names: Vec<String> = gui.app().documents.iter().map(|d| d.table.name().to_owned()).collect();
    assert_eq!(names, ["two_members \u{2013} TRIAL", "two_members \u{2013} SECOND"]);
    let projects: std::collections::BTreeSet<_> = gui.app().documents.iter().map(|d| d.project).collect();
    assert_eq!(projects.len(), 1, "both data sets in one project");
}

#[test]
fn damaged_statistics_file_reports_an_error() {
    let dir = temp_dir("statistics-files");
    let path = dir.join("broken.dta");
    std::fs::write(&path, b"<stata_dta><header><release>118</release>").unwrap();
    let mut gui = Gui::start();
    gui.perform(Action::OpenPaths(vec![path]));
    assert!(gui.app().documents.is_empty());
    let (text, is_error) = gui.app().message.clone().unwrap();
    assert!(is_error && text.contains("broken.dta (Stata file)"), "{text}");
}

/// The three example files hold the same study; each opens ready to
/// analyse, with the arms named.
#[test]
fn example_files_open_ready_to_analyse() {
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/data");
    for (file, arm, response) in [
        ("clinic_study.dta", "arm", "sbp_week8"),
        ("clinic_study.parquet", "arm", "sbp_week8"),
        ("clinic_study.xpt", "ARM", "SBPWK8"),
    ] {
        let mut gui = Gui::start();
        gui.perform(Action::OpenPaths(vec![examples.join(file)]));
        let doc = &gui.app().documents[gui.app().active];
        assert_eq!(doc.table.n_rows(), 60, "{file}");
        let arm = doc.table.columns().iter().find(|c| c.name == arm).unwrap();
        assert_eq!(arm.level_text(0), "Placebo", "{file}");
        assert_eq!(arm.level_text(59), "High dose", "{file}");
        assert_ne!(arm.level, stat_data::MeasurementLevel::Continuous, "{file}: arm is a factor");
        let y = doc.table.columns().iter().find(|c| c.name == response).unwrap().as_numeric().unwrap();
        assert_eq!(y.iter().filter(|v| v.is_nan()).count(), 2, "{file}: two missed visits");
    }
}
