//! App store pictures: the app as it looks on a Mac and on an iPad, drawn
//! at twice the window's size in points (as on a Retina screen), for the
//! product page's screenshots.
//!
//! ```sh
//! ANOVACRAFT_GUI_SHOTS=/tmp/store cargo test -p app-gui store_screenshots -- --ignored --nocapture
//! ```
//!
//! Pictures go to `<ANOVACRAFT_GUI_SHOTS>/mac` and `…/ipad`. Set
//! `STORE_SHOTS` to a comma-separated list of names to take only those.
//! The captions and frames are added afterwards (`scripts/store/compose.py`).

use std::path::PathBuf;

use super::manual::{open_report, park, scroll_to, show};
use super::*;

/// The Mac window, in points (16:10, a little smaller than the manual's
/// window so the text reads at App Store sizes).
const MAC_WINDOW: [f32; 2] = [1160.0, 725.0];

/// The iPad window, in points (4:3, the iPad's own shape).
const IPAD_WINDOW: [f32; 2] = [1120.0, 840.0];

/// Device pixels per point.
const SCALE: f32 = 2.0;

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Mac,
    Ipad,
}

impl Device {
    fn folder(self) -> &'static str {
        match self {
            Self::Mac => "mac",
            Self::Ipad => "ipad",
        }
    }
}

/// A fresh app as `device` shows it, in light colours, tips hidden, with
/// sample `name` (the start of its catalog name) open.
fn store_app(device: Device, sample: &str, dark: bool) -> Gui {
    let size = match device {
        Device::Mac => MAC_WINDOW,
        Device::Ipad => IPAD_WINDOW,
    };
    let harness = Harness::builder().with_size(size).with_pixels_per_point(SCALE).wgpu();
    let mut gui = Gui {
        harness: harness.build_eframe(move |cc| {
            let app = StatsApp::new(cc, Vec::new());
            if device == Device::Ipad {
                // As `apply_window_style` does on iPadOS, after the desktop style.
                theme::apply_touch_style(&cc.egui_ctx);
                theme::apply_text_scale(&cc.egui_ctx, 1.0);
            }
            app
        }),
    };
    if device == Device::Mac {
        // The Mac's own frame: menus in the title bar beside the window buttons.
        gui.app_mut().window_frame = WindowFrame::Unified;
    }
    gui.run();
    gui.app_mut().settings.tips_dismissed = true;
    let scheme = if dark { ColorScheme::Dark } else { ColorScheme::Light };
    apply_color_scheme(&gui.harness.ctx.clone(), scheme);
    let n = app_model::sample::catalog()
        .iter()
        .position(|s| s.name.starts_with(sample))
        .unwrap_or_else(|| panic!("no sample named {sample}"));
    gui.perform(Action::OpenSample(n));
    gui.harness.set_size(egui::vec2(size[0], size[1]));
    gui.run();
    gui
}

/// One report of a sample, opened (others folded), scrolled to a section.
fn report(device: Device, sample: &str, title: &str, section: Option<&str>, dark: bool) -> Gui {
    let mut gui = store_app(device, sample, dark);
    open_report(&mut gui, title);
    if let Some(section) = section {
        // A section not found leaves the report at its top (reported, not fatal).
        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scroll_to(&mut gui, section)));
        if found.is_err() {
            eprintln!("STORE: no section {section} in {title}");
            if std::env::var_os("STORE_DEBUG").is_some() {
                let texts: Vec<String> =
                    gui.painted_text_rects().into_iter().map(|(t, r, _)| format!("{t}@{:.0}", r.top())).collect();
                eprintln!("STORE texts: {texts:?}");
            }
        }
    }
    park(&mut gui);
    gui
}

/// Scroll the results down by `by` points more (the pointer over the reports).
fn scroll_more(gui: &mut Gui, by: f32, across: f32) {
    let screen = gui.harness.ctx.screen_rect();
    let centre = egui::pos2(screen.width() * across, screen.height() * 0.55);
    let events = &mut gui.harness.input_mut().events;
    events.push(egui::Event::PointerMoved(centre));
    events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -by),
        modifiers: egui::Modifiers::NONE,
    });
    gui.harness.run_steps(12);
    park(gui);
}

type StoreShot = (&'static str, Box<dyn Fn(Device) -> Gui>);

fn store_shots() -> Vec<StoreShot> {
    vec![
        (
            "response-surface",
            Box::new(|d| report(d, "Reaction yield —", "Response Surface", Some("Contour Plot"), false)),
        ),
        ("response-explorer", Box::new(|d| report(d, "Catalyst", "Linear Model", Some("Response Explorer"), false))),
        ("mixed-model", Box::new(|d| report(d, "Plant growth", "Mixed", Some("Observed vs Predicted"), false))),
        ("control-chart", Box::new(|d| report(d, "Fill weights", "by phase", Some("Mean Chart"), false))),
        ("control-chart-dark", Box::new(|d| report(d, "Fill weights", "by phase", Some("Mean Chart"), true))),
        ("survival", Box::new(|d| report(d, "Leukemia remission", "Survival", Some("Survival Curves"), false))),
        (
            "proportional-hazards",
            Box::new(|d| report(d, "Leukemia with covariates", "Proportional Hazards", None, false)),
        ),
        (
            "discriminant",
            Box::new(|d| match d {
                Device::Mac => report(d, "Honey origins", "Linear Discriminant", Some("Canonical Plot"), false),
                // The touch layout's section headings are not found by their text:
                // scroll to the table above the plot, then past it.
                Device::Ipad => {
                    let mut gui = report(d, "Honey origins", "Linear Discriminant", Some("Eigenvalue"), false);
                    scroll_more(&mut gui, 170.0, 0.6);
                    gui
                }
            }),
        ),
        ("scatterplot-matrix", Box::new(|d| report(d, "Flower", "Scatterplot", None, false))),
        ("bayes-model", Box::new(|d| report(d, "Eight schools", "Bayesian Hierarchical", Some("Trace of"), false))),
        ("factorial", Box::new(|d| report(d, "Filtration rate", "Factorial Analysis", None, false))),
        ("arima", Box::new(|d| report(d, "Reactor temperature", "ARIMA", Some("Forecast"), false))),
        (
            "brushing-fit",
            Box::new(|d| {
                let mut gui = store_app(d, "Norris", false);
                open_report(&mut gui, "Linear Model");
                let active = gui.app().active;
                gui.app_mut().documents[active].rows.select([4, 9, 13, 21, 25, 30], SelectionMode::Replace);
                show(&mut gui, Workspace::SideBySide);
                let by = if d == Device::Mac { 640.0 } else { 1380.0 };
                // The pointer over the report, at the right of the side-by-side view.
                scroll_more(&mut gui, by, 0.85);
                gui
            }),
        ),
        (
            "brushing",
            Box::new(|d| {
                let mut gui = store_app(d, "Plant growth", false);
                open_report(&mut gui, "Linear Model");
                let active = gui.app().active;
                gui.app_mut().documents[active].rows.select([3, 11, 17, 24, 30], SelectionMode::Replace);
                show(&mut gui, Workspace::SideBySide);
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    scroll_to(&mut gui, "Residuals vs Predicted")
                }));
                park(&mut gui);
                gui
            }),
        ),
        (
            "notebook",
            Box::new(|d| {
                let mut gui = store_app(d, "Plant growth", false);
                gui.menu(&["Scripts", "New notebook"]);
                let project = gui.app().documents[gui.app().active].project;
                let notebook = &mut gui.app_mut().project_mut(project).expect("the project").notebooks[0];
                notebook.cells[0].source = "## Greenhouse trial\n\nHeight by fertilizer and light, \
                                            refitted whenever the data change."
                    .into();
                notebook.cells[1].source = "let t = current_table();\n\
                                            let m = t.analyze(\"linear_model\", #{\n    \
                                            response: \"Height\",\n    \
                                            predictors: [\"Fertilizer\", \"Light hours\", \"Greenhouse\"],\n});\n\
                                            print(`R² = ${m.value(\"Fit Statistics\", \"R²\")}`);\n\
                                            m"
                .into();
                gui.run();
                gui.click("▶ Run all");
                super::data_and_scripts::settle_notebooks(&mut gui);
                park(&mut gui);
                gui
            }),
        ),
    ]
}

/// Render the app store pictures into `ANOVACRAFT_GUI_SHOTS`/mac and /ipad.
#[test]
#[ignore = "renders the app store screenshots; run on demand"]
fn store_screenshots() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let Some(root) = std::env::var_os(SHOTS) else { panic!("set {SHOTS} to the folder for the pictures") };
    let only: Option<Vec<String>> = std::env::var("STORE_SHOTS")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.split(',').map(|n| n.trim().to_owned()).collect());
    let devices: Vec<Device> = match std::env::var("STORE_DEVICES").as_deref() {
        Ok("mac") => vec![Device::Mac],
        Ok("ipad") => vec![Device::Ipad],
        _ => vec![Device::Mac, Device::Ipad],
    };
    let mut failed = Vec::new();
    for (name, step) in store_shots() {
        if only.as_ref().is_some_and(|o| !o.iter().any(|n| n == name)) {
            continue;
        }
        for &device in &devices {
            let take = || {
                let mut gui = step(device);
                let image = gui.harness.render().unwrap_or_else(|e| panic!("could not render {name}: {e}"));
                let dir = PathBuf::from(&root).join(device.folder());
                std::fs::create_dir_all(&dir).expect("screenshot folder");
                image.save(dir.join(format!("{name}.png"))).expect("screenshot written");
            };
            if catch_unwind(AssertUnwindSafe(take)).is_err() {
                failed.push(format!("{}/{name}", device.folder()));
            }
        }
    }
    assert!(failed.is_empty(), "could not take: {failed:?}");
}
