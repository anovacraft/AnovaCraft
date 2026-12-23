//! AnovaCraft desktop application.
//!
//! Run with `cargo run -p app-gui` to open the built-in sample dataset, or
//! `cargo run -p app-gui -- file1.csv file2.acraft …` to open files, each in
//! its own tab. Data files (CSV, TSV, delimited text, JSON, Excel and
//! OpenDocument spreadsheets) and project files can also be opened from the
//! File menu or dropped onto the window.
//!
//! All application logic (analyses, report content, brushing) lives in the
//! `app-model` crate; this crate only draws it and forwards user input.
// Release builds on Windows run as a windowed program, without a console window.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(target_arch = "wasm32")]
fn main() {
    app_gui::run();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    app_gui::run()
}
