//! First-impression polish: the grid's column headings, the starting
//! Untitled table, menu headings, the report outline and plot hint, number
//! formats, the GLM's response and event, and the dialogs' script preview.

use super::*;

/// How many times `text` was painted in the last frame.
fn painted(gui: &Gui, text: &str) -> usize {
    gui.painted_text().iter().filter(|t| t.as_str() == text).count()
}

/// Tick the first check box labelled `label`.
fn tick(gui: &mut Gui, label: &str) {
    let tick = |n: &Node<'_>| n.role() == Role::CheckBox && n.label().as_deref() == Some(label);
    gui.harness.get_all_by(tick).next().expect("a check box").simulate_click();
    gui.run();
}

/// Whether the radio button labelled `label` is chosen.
fn radio_on(gui: &Gui, label: &str) -> bool {
    let radio = |n: &Node<'_>| n.role() == Role::RadioButton && n.label().as_deref() == Some(label);
    gui.harness.get_by(radio).toggled() == Some(egui::accesskit::Toggled::True)
}

/// The app starts on the start page with no table open; a new blank table
/// left untouched closes once a sample opens, but a table with any edit stays.
#[test]
fn an_untouched_untitled_table_closes_when_something_opens() {
    let mut gui = Gui::start();
    assert!(gui.app().documents.is_empty(), "no table at startup");
    gui.perform(Action::NewTable);
    assert_eq!(gui.app().documents.len(), 1);
    gui.perform(Action::OpenSample(0));
    assert_eq!(gui.app().documents.len(), 1, "the Untitled table made way for the sample");
    assert!(gui.app().project(gui.app().documents[0].project).unwrap().sample);

    gui.perform(Action::NewTable);
    assert_eq!(gui.app().documents.len(), 2, "a new table opens beside the sample");
    gui.perform(Action::OpenSample(0));
    assert_eq!(gui.app().documents.len(), 2, "the blank new table closed for the second sample");

    gui.perform(Action::NewTable);
    gui.grid(vec![GridRequest::InsertRows { at: 0, count: 1 }]);
    gui.perform(Action::OpenSample(0));
    assert_eq!(gui.app().documents.len(), 4, "a table with an edit is kept");
}

/// Column headings in the grid carry the whole name (no "GNP …or") and a
/// level icon in place of the old letter and type tags.
#[test]
fn grid_headings_fit_whole_names() {
    let mut gui = Gui::with_sample("Longley");
    let active = gui.app().active;
    gui.app_mut().documents[active].workspace = Workspace::Data;
    gui.run();
    gui.shot("grid-fitted-headings");
    for name in ["GNP deflator", "Population 14+", "Armed forces", "Unemployed"] {
        assert_eq!(painted(&gui, name), 2, "{name} in the sidebar and whole in its heading");
    }
    assert_eq!(painted(&gui, "123"), 0, "no number-type tag beside the names");
}

/// The line on how to work plots shows above the reports only while the
/// getting-started tips are on.
#[test]
fn plot_hint_follows_the_tips_setting() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    let hint = |gui: &Gui| gui.painted_text().iter().any(|t| t.starts_with("Plots: drag an axis end"));
    gui.app_mut().settings.tips_dismissed = false;
    gui.run();
    assert!(hint(&gui));
    gui.app_mut().settings.tips_dismissed = true;
    gui.run();
    assert!(!hint(&gui), "hidden once the tips are dismissed");
}

/// The Model menu groups its items under headings.
#[test]
fn model_menu_has_headings() {
    let mut gui = Gui::with_sample("Longley");
    gui.open_menu("Model");
    gui.shot("model-menu-headings");
    for heading in [
        "Linear models",
        "Generalized, nonlinear and mixed",
        "Method comparison and stability",
        "Predictive models",
        "Compare and optimize",
    ] {
        assert!(gui.shows(heading), "{heading}");
    }
}

/// With more than four reports the outline becomes a "Go to" list, whose
/// entries jump to their report.
#[test]
fn go_to_list_with_many_reports() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    assert!(gui.shows("Go to"), "three reports: links");
    let active = gui.app().active;
    let saved: Vec<_> = gui.app().documents[active].reports.iter().map(|r| r.saved()).collect();
    for s in saved.into_iter().take(2) {
        let id = gui.app().next_report_id;
        gui.app_mut().next_report_id += 1;
        let doc = &mut gui.app_mut().documents[active];
        let report = Report::new(id, s, &doc.table, &doc.rows);
        doc.reports.push(report);
    }
    gui.run();
    assert_eq!(gui.app().documents[active].reports.len(), 5);
    assert!(!gui.shows("Go to"), "no line of links");
    gui.click("Go to ▾");
    gui.shot("go-to-list");
    let titles: Vec<String> = gui.app().documents[active].reports.iter().map(|r| r.title()).collect();
    let entries = gui
        .harness
        .query_all_by(|n| n.role() == Role::Button && n.label().is_some_and(|l| titles.contains(&l)))
        .count();
    assert!(entries >= 5, "an entry per report ({entries})");
}

/// Reports of one kind whose titles differ only at their end stay told
/// apart in the sidebar and in the Go to line, where cutting each title at
/// its end (or in its middle) would show the same text for all of them.
#[test]
fn cut_report_titles_stay_told_apart() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    let active = gui.app().active;
    let doc = &gui.app().documents[active];
    let first = doc.reports[0].saved();
    let app_model::SavedReport::Linear { spec, options } = first else { panic!("Longley opens on its linear model") };
    // The same model with another last term, twice, in place of the other reports.
    let mut variants = vec![app_model::SavedReport::Linear { spec: spec.clone(), options }];
    for last in ["GNP deflator", "Population 14+"] {
        let mut spec = spec.clone();
        *spec.predictors.last_mut().expect("predictors") = doc.table.find(last).expect("Longley column");
        variants.push(app_model::SavedReport::Linear { spec, options });
    }
    let reports: Vec<Report> = variants
        .into_iter()
        .enumerate()
        .map(|(k, saved)| Report::new(100 + k as u64, saved, &doc.table, &doc.rows))
        .collect();
    gui.app_mut().documents[active].reports = reports;
    gui.run();
    let titles: Vec<String> = gui.app().documents[active].reports.iter().map(|r| r.title()).collect();
    let rects = gui.painted_text_rects();
    for role in [Role::Label, Role::Link] {
        let mut shown = Vec::new();
        for title in &titles {
            let node = gui
                .harness
                // egui gives a label's text as its value, other widgets' as their label.
                .query_all_by(|n| {
                    n.role() == role
                        && (if role == Role::Label { n.value() } else { n.label() }).as_deref() == Some(title.as_str())
                })
                .next()
                .unwrap_or_else(|| panic!("a {role:?} named {title}"));
            let b = node.raw_bounds().expect("it was drawn");
            let area = egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32));
            let text = rects
                .iter()
                .find(|(_, ink, _)| area.expand(1.0).contains_rect(*ink))
                .map(|(t, ..)| t.clone())
                .unwrap_or_else(|| panic!("text painted for {title}"));
            shown.push(text);
        }
        for (i, a) in shown.iter().enumerate() {
            for b in &shown[i + 1..] {
                assert_ne!(a, b, "{role:?}: two reports show the same text ({shown:?})");
            }
        }
    }
}

/// Folded reports read as one line, kind first: the flower sample's
/// reports share their columns, so their subjects alone read alike.
#[test]
fn folded_reports_name_their_kind_first() {
    let mut gui = Gui::with_sample("Flower measurements");
    gui.results();
    gui.click("Collapse all");
    let active = gui.app().active;
    let titles: Vec<String> = gui.app().documents[active].reports.iter().map(|r| r.title()).collect();
    assert!(titles.len() >= 4);
    let painted = gui.painted_text();
    let mut lines = Vec::new();
    for title in titles.iter().take(4) {
        let (kind, subject) = title.split_once(": ").expect("a kind and a subject");
        // The one line holds the kind, then the subject.
        let start = format!("{kind}{}", subject.chars().take(10).collect::<String>());
        let line = painted
            .iter()
            .find(|t| t.starts_with(&start))
            .unwrap_or_else(|| panic!("a folded line for {title} in {painted:?}"));
        lines.push(line.clone());
        assert!(!painted.iter().any(|t| *t == kind.to_uppercase()), "no kicker over a folded report");
        assert!(gui.shows(title), "the line is named by the whole title");
    }
    gui.shot("reports-folded");
    lines.sort();
    lines.dedup();
    assert_eq!(lines.len(), 4, "folded lines tell the reports apart");
}

/// Beside adjusted p-values the stars mark the adjusted p-value, not the raw
/// one: a gene whose raw p-value is below 0.05 but whose adjusted p-value is
/// not gets no stars, and a key under the table says what the stars mean
/// there (the same `*` to `***` as the Effect Pareto, never ★).
#[test]
fn the_mark_follows_adjusted_p_values() {
    let mut gui = Gui::with_sample("Gene screen");
    gui.harness.set_size(egui::vec2(1440.0, 3000.0));
    gui.results();
    let active = gui.app().active;
    let report = gui.app().documents[active].reports[0].for_export();
    let sections = report.sections.expect("the tests ran");
    let table = sections
        .iter()
        .find_map(|s| match &s.content {
            app_model::SectionContent::Table(t) if t.columns.iter().any(|h| h.starts_with("Adjusted p")) => Some(t.clone()),
            _ => None,
        })
        .expect("a table of tests with adjusted p-values");
    let raw = table.columns.iter().position(|h| h == "p-value").expect("raw p-values");
    let adjusted = table.columns.iter().position(|h| h.starts_with("Adjusted p")).expect("adjusted p-values");
    let significant = |cell: &str| app_model::report::is_significant(cell, 0.05);
    let stars = crate::report_view::table_stars(&table, &app_model::report::significance_columns(&table.columns));
    let only_raw: Vec<usize> =
        (0..table.rows.len()).filter(|&i| significant(&table.rows[i][raw]) && !significant(&table.rows[i][adjusted])).collect();
    assert!(!only_raw.is_empty(), "the sample has a gene significant before adjustment only");
    for i in only_raw {
        assert_eq!(stars[i][raw], "", "no stars on raw p {}", table.rows[i][raw]);
        assert_eq!(stars[i][adjusted], "", "no stars on adjusted p {}", table.rows[i][adjusted]);
    }
    let first = table.rows.iter().position(|r| significant(&r[adjusted])).expect("a discovery");
    let mark = stars[first][adjusted];
    assert_eq!(mark, app_model::report::significance_stars(&table.rows[first][adjusted]));
    assert!(!mark.is_empty(), "the adjusted p-value has stars");
    let painted = gui.painted_text();
    assert!(painted.iter().any(|t| t == mark), "the stars are drawn");
    assert!(painted.iter().any(|t| t == app_model::report::significance_key(true)), "a key under the table");
    assert!(!painted.iter().any(|t| t.contains('★')), "no ★ anywhere");
}

/// An ordinary p-value table marks its p-values with `*` to `***` after
/// the value and keys them under the table, like the Effect Pareto; the
/// setting turns the stars and the key off.
#[test]
fn p_value_tables_use_the_pareto_stars() {
    let mut gui = Gui::with_sample("Longley");
    gui.harness.set_size(egui::vec2(1440.0, 3000.0));
    gui.results();
    let painted = gui.painted_text();
    assert!(painted.iter().any(|t| t == "***"), "a very small p-value gets three stars");
    assert!(painted.iter().any(|t| t == app_model::report::significance_key(false)), "a key under the table");
    assert!(!painted.iter().any(|t| t.contains('★')), "no ★ anywhere");
    gui.app_mut().settings.mark_significant = false;
    gui.run();
    let painted = gui.painted_text();
    assert!(!painted.iter().any(|t| t == app_model::report::significance_key(false)), "no key with the setting off");
}

/// Rectangles filled with `color` in the last frame.
fn filled(gui: &Gui, color: egui::Color32) -> Vec<egui::Rect> {
    fn find(shape: &egui::Shape, color: egui::Color32, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Rect(r) if r.fill == color => out.push(r.rect),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| find(s, color, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    gui.harness.output().shapes.iter().for_each(|s| find(&s.shape, color, &mut out));
    out
}

/// Slider rails show on the white page: each slider (here the 3-D
/// surface's contour levels) has an edge drawn under its rail, which egui
/// paints in the page's own white.
#[test]
fn slider_rails_have_an_edge() {
    let mut gui = Gui::with_sample("Hillside survey");
    apply_color_scheme(&gui.harness.ctx.clone(), ColorScheme::Light);
    gui.harness.set_size(egui::vec2(1400.0, 4000.0));
    gui.results();
    let edges = filled(&gui, crate::theme::Chrome::light().control_edge);
    let sliders: Vec<egui::Rect> = gui
        .harness
        .query_all_by(|n| n.role() == Role::Slider)
        .filter_map(|n| n.raw_bounds())
        .map(|b| egui::Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32)))
        .collect();
    assert!(!sliders.is_empty(), "the surface's Contour levels slider");
    for s in sliders {
        assert!(
            edges.iter().any(|e| (e.left() - s.left()).abs() < 2.0 && e.y_range().contains(s.center().y)),
            "an edge under the rail at {s:?}"
        );
    }
}

/// A table's rules run under all of its columns, however egui widens the
/// narrow ones (here the Analysis of Variance table's DF column).
#[test]
fn table_rules_span_the_whole_table() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    let texts = gui.painted_text_rects();
    let (_, df, _) = texts.iter().find(|(t, ..)| t == "DF").expect("a DF heading").clone();
    // The headings on DF's line, and the rightmost of them.
    let right = texts
        .iter()
        .filter(|(_, r, _)| (r.center().y - df.center().y).abs() < 3.0 && r.left() >= df.left() - 400.0)
        .map(|(_, r, _)| r.right())
        .fold(f32::MIN, f32::max);
    let mut lines = Vec::new();
    fn find(shape: &egui::Shape, out: &mut Vec<[egui::Pos2; 2]>) {
        match shape {
            egui::Shape::LineSegment { points, .. } if (points[0].y - points[1].y).abs() < 0.1 => out.push(*points),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| find(s, out)),
            _ => {}
        }
    }
    gui.harness.output().shapes.iter().for_each(|s| find(&s.shape, &mut lines));
    let rule = lines
        .iter()
        .filter(|p| p[0].y > df.bottom() && p[0].y < df.bottom() + 14.0 && p[0].x.min(p[1].x) <= df.left())
        .max_by(|a, b| (a[1].x - a[0].x).abs().total_cmp(&(b[1].x - b[0].x).abs()))
        .expect("the rule under the headings");
    assert!(rule[0].x.max(rule[1].x) >= right - 0.5, "the rule ends at {rule:?}, the headings at {right}");
}

/// A section cut off at the pane's edge (here a wide table in a narrow
/// window) fades there with a ▸, so the hidden columns are not mistaken
/// for none.
#[test]
fn wide_tables_show_a_cue_at_the_cut_edge() {
    let mut gui = Gui::with_sample("Longley");
    gui.harness.set_size(egui::vec2(760.0, 2400.0));
    gui.results();
    let overflows = gui
        .harness
        .ctx
        .data(|d| d.get_temp::<Vec<crate::report_view::WidthOverflow>>(egui::Id::new(crate::report_view::OVERFLOWS)))
        .unwrap_or_default();
    assert!(!overflows.is_empty(), "something is wider than the pane");
    let texts = gui.painted_text_rects();
    // Below the menu bar: the menu bar has a cue of its own when narrow.
    assert!(texts.iter().any(|(t, r, _)| t == "▸" && r.top() > 80.0), "a ▸ at the cut edge: {overflows:?}");
}

/// Report tables can separate thousands and line up decimal points.
#[test]
fn report_numbers_follow_the_number_format() {
    let mut gui = Gui::with_sample("Longley");
    gui.results();
    assert!(gui.painted_text().iter().any(|t| t == "184150146"));
    gui.app_mut().settings.group_thousands = true;
    gui.app_mut().settings.align_decimals = true;
    gui.run();
    gui.shot("report-number-format");
    let text = gui.painted_text();
    assert!(text.iter().any(|t| t == "184,150,146"), "thousands separated");
    assert!(text.iter().any(|t| t == "-3,598,729"), "signed numbers too");
    assert!(text.iter().any(|t| t == "0.995359"), "short numbers unchanged");
}

/// The GLM dialog asks for the response first, suggests a distribution from
/// its values, and lets the user pick which value is the event.
#[test]
fn glm_suggests_a_distribution_and_takes_an_event() {
    const T: &str = "Generalized linear model";
    let mut gui = Gui::with_sample("Customer churn");
    gui.menu(&["Model", "Generalized linear model…"]);
    gui.choose(T, 0, "Support calls");
    assert!(radio_on(&gui, "Poisson (counts)"), "whole numbers suggest counts");
    gui.choose(T, 0, "Churned");
    assert!(radio_on(&gui, "Binomial (yes/no)"), "two values suggest binomial");
    assert!(gui.painted_text().iter().any(|t| t == "models P(= Yes) against No"));
    gui.choose(T, 1, "No");
    assert!(gui.painted_text().iter().any(|t| t == "models P(= No) against Yes"));
    tick(&mut gui, "Tenure (months)");
    gui.shot("dialog-glm-event");
    gui.click("Run");
    let active = gui.app().active;
    let title = gui.app().documents[active].reports[0].title();
    assert!(title.starts_with("Logistic Regression: P(Churned = No)"), "{title}");
}

/// Analysis dialogs show the script call their settings make, live.
#[test]
fn dialog_script_preview() {
    const T: &str = "Linear model";
    let mut gui = Gui::with_sample("Longley");
    gui.menu(&["Model", "Linear model…"]);
    gui.click("Script");
    assert!(gui.shows("The script appears once the dialog is ready to run."));
    gui.choose(T, 0, "Employed");
    tick(&mut gui, "GNP");
    gui.shot("dialog-script-preview");
    let script = gui
        .painted_text()
        .into_iter()
        .find(|t| t.starts_with("let t = current_table();"))
        .expect("the script is shown");
    assert!(script.contains("t.analyze(") && script.contains("\"Employed\"") && script.contains("\"GNP\""), "{script}");
    assert!(gui.shows("Copy script"));
    // The setting holds for the next dialog too, and turns off again.
    gui.click("Script");
    assert!(!gui.shows("Copy script"));
}

/// Tooltips wait one second of stillness by default, also when the pointer
/// moves on from one control's open tooltip to the next (no grace time), and
/// the Settings window's tooltip delay changes that at once for the light and
/// dark styles.
#[test]
fn tooltip_delay_defaults_to_one_second_and_follows_settings() {
    let mut gui = Gui::start();
    let delays = |gui: &Gui| {
        [egui::Theme::Light, egui::Theme::Dark].map(|t| {
            let style = gui.harness.ctx.style_of(t);
            let i = &style.interaction;
            (i.tooltip_delay, i.tooltip_grace_time, i.show_tooltips_only_when_still)
        })
    };
    assert_eq!(delays(&gui), [(1.0, 0.0, true); 2]);
    gui.menu(&["File", "Settings…"]);
    assert!(radio_on(&gui, "Medium (1 second)"));
    gui.click("Long (2 seconds)");
    assert_eq!(gui.app().settings.tooltip_delay, TooltipDelay::Long);
    assert_eq!(delays(&gui), [(2.0, 0.0, true); 2]);
    gui.click("Short (½ second)");
    assert_eq!(delays(&gui), [(0.5, 0.0, true); 2]);
}

/// A tooltip never swallows a click. A sidebar variable's tooltip covers
/// the variable below it; moving off the first onto the second and pressing
/// at once (the move and the press arriving in one frame) clicks the
/// second: the press waits a frame, in which the tooltip goes, as the app
/// does before each frame of the main window.
#[test]
fn a_press_on_a_tooltip_reaches_the_control_under_it() {
    // Frames a sixtieth of a second apart, so that pointer moves count as movement.
    let builder = Harness::builder().with_size([1360.0, 860.0]).with_step_dt(1.0 / 60.0);
    let mut gui = Gui { harness: builder.build_eframe(|cc| StatsApp::new(cc, Vec::new())) };
    gui.run();
    let longley = app_model::sample::catalog().iter().position(|s| s.name.starts_with("Longley")).unwrap();
    gui.perform(Action::OpenSample(longley));
    let names: Vec<String> = gui.app().documents[0].table.columns().iter().map(|c| c.name.clone()).collect();
    // A variable's name in the sidebar.
    let centre = |gui: &Gui, name: &str| {
        let rects = gui.painted_text_rects();
        rects.into_iter().find(|(t, r, _)| t == name && r.left() < 260.0).map(|(_, r, _)| r.center()).unwrap()
    };
    let (from, to) = (centre(&gui, &names[0]), centre(&gui, &names[1]));
    // Bring the pointer to the first variable and rest there until its tooltip shows.
    let start = from - egui::vec2(40.0, 40.0);
    for k in 0..=12 {
        gui.harness.input_mut().events.push(egui::Event::PointerMoved(start + (from - start) * (k as f32 / 12.0)));
        gui.harness.step();
    }
    for _ in 0..90 {
        gui.harness.step();
    }
    assert!(gui.painted_text().iter().any(|t| t.contains("Click to select the column")), "the tooltip shows");
    let on_tooltip = gui.harness.ctx.layer_id_at(to).is_some_and(|l| l.order == egui::Order::Tooltip);
    assert!(on_tooltip, "the tooltip covers the next variable");

    // Each frame's input goes through the app's hook first, as eframe does.
    let step = |gui: &mut Gui| {
        let ctx = gui.harness.ctx.clone();
        let mut input = std::mem::take(gui.harness.input_mut());
        eframe::App::raw_input_hook(gui.app_mut(), &ctx, &mut input);
        *gui.harness.input_mut() = input;
        gui.harness.step();
    };
    let button = |pressed| egui::Event::PointerButton {
        pos: to,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    gui.harness.input_mut().events.extend([egui::Event::PointerMoved(to), button(true)]);
    step(&mut gui);
    gui.harness.input_mut().events.push(button(false));
    for _ in 0..6 {
        step(&mut gui);
    }
    let column = gui.app().documents[0].grid.cursor().map(|(_, column)| column);
    assert_eq!(column, Some(1), "the click on the second variable selected its column");
}

/// Control charts by phase: a solid boundary keyed as such, every other
/// phase shaded, and each phase named in a label along the top of the chart
/// (they were small text after a faint dotted line, hard to see).
#[test]
fn control_chart_phases_are_easy_to_read() {
    let mut gui = Gui::with_sample("Fill weights");
    gui.harness.set_size(egui::vec2(1500.0, 2600.0));
    gui.results();
    gui.shot("control-chart-phases");
    assert!(painted(&gui, "Phase boundary") >= 1, "the boundary is in the key");
    let rects = gui.painted_text_rects();
    for phase in ["A", "B"] {
        assert!(rects.iter().any(|(t, ..)| t == phase), "phase {phase} is named: {:?}", gui.painted_text());
    }
    assert_eq!(painted(&gui, " A") + painted(&gui, " B"), 0, "the old small labels are gone");
    // The names sit at the top edge of their chart, inside it.
    for (_, rect, clip) in rects.iter().filter(|(t, ..)| t == "B") {
        assert!(clip.contains_rect(*rect), "{rect:?} inside {clip:?}");
    }
}

/// Dialogs whose output is a typed request (a control chart) or a boxed
/// request show the Script toggle too, with the script call.
#[test]
fn typed_dialogs_show_the_script_preview() {
    const T: &str = "Control chart";
    let mut gui = Gui::with_sample("Fill weights");
    gui.menu(&["Quality", "Control chart…"]);
    gui.choose(T, 0, "Weight (g)");
    gui.choose(T, 1, "Subgroup");
    gui.click("Script");
    let script = gui
        .painted_text()
        .into_iter()
        .find(|t| t.starts_with("let t = current_table();"))
        .expect("the script is shown");
    assert!(script.contains("\"Weight (g)\""), "{script}");
    gui.click("Script");
}
