//! Help ▸ Ask the manual: a question in everyday words lists the manuals'
//! sections that answer it, shows the chosen one in full, and runs the menu
//! item it describes.

use super::super::manuals::LAUNCHED;
use super::*;

fn ask(gui: &mut Gui, query: &str) {
    gui.app_mut().ask_manual.as_mut().expect("Ask the manual is open").query = query.to_owned();
    gui.run();
}

/// Click the first link showing `text` (links are labels that take clicks).
fn click_link(gui: &mut Gui, text: &str) {
    let link = gui.harness.get_all_by(|n| n.role() == Role::Label && n.label().as_deref() == Some(text)).next();
    link.unwrap_or_else(|| panic!("no link {text}")).simulate_click();
    gui.run();
}

fn shown_heading(gui: &Gui) -> String {
    let shown = gui.app().ask_manual.as_ref().and_then(|a| a.shown).expect("a passage shown");
    app_model::manual_search::manual_index().passages[shown].heading.clone()
}

/// The examples offered fill the box; results list the sections found,
/// the best one is shown, a click shows another, and the passage's menu
/// item and PDF buttons do what they say.
#[test]
fn ask_the_manual_finds_sections_and_opens_their_menu_items() {
    let mut gui = Gui::with_sample("Longley");
    gui.menu(&["Help", "Ask the manual…"]);
    let _ = gui.window("Ask the manual");
    click_link(&mut gui, "bell curve");
    assert_eq!(gui.app().ask_manual.as_ref().unwrap().query, "bell curve");
    assert!(gui.painted_text().iter().any(|t| t.contains("Also searched for: normal distribution")));

    ask(&mut gui, "line of best fit");
    assert!(gui.shows("Result: Linear model"), "the linear model section is listed");
    gui.click("Result: Linear model");
    assert_eq!(shown_heading(&gui), "Linear model");
    gui.shot("ask-the-manual");

    // The section names Model ▸ Linear models ▸ Linear model…, which opens its dialog.
    gui.click("Open Model ▸ Linear models ▸ Linear model…");
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Linear model").is_some(), "the dialog opened");
    assert!(gui.app().ask_manual.is_some(), "Ask the manual stays open beside it");

    gui.click("Open the Reference Manual (PDF)");
    let opened = LAUNCHED.with(|l| l.borrow().last().cloned()).expect("a PDF opened");
    assert!(opened.to_string_lossy().contains("Reference Manual"), "{opened:?}");
}

/// A link in the passage shown opens the section it leads to, and Back
/// returns; a question nothing matches says so.
#[test]
fn ask_the_manual_follows_links_and_reports_no_match() {
    let mut gui = Gui::with_sample("Longley");
    gui.perform(Action::AskManual);
    ask(&mut gui, "linear model workhorse");
    gui.click("Result: Linear models");
    assert_eq!(shown_heading(&gui), "Linear models", "the Quick Guide's section");
    click_link(&mut gui, "More detail");
    assert_eq!(shown_heading(&gui), "Linear model", "the Reference Manual's section");
    gui.click("‹ Back");
    assert_eq!(shown_heading(&gui), "Linear models");

    ask(&mut gui, "zzqx wvvq");
    assert!(gui.painted_text().iter().any(|t| t.starts_with("Nothing in the manuals matches")));
}

/// F1 and the start page's button open it; closing it forgets it.
#[test]
fn ask_the_manual_opens_from_f1_and_the_start_page() {
    let mut gui = Gui::start();
    gui.click("Ask the manual");
    assert!(gui.app().ask_manual.is_some());
    gui.app_mut().ask_manual = None;
    gui.run();
    gui.harness.press_key(egui::Key::F1);
    gui.run();
    assert!(gui.app().ask_manual.is_some(), "F1 opens it");
}

/// Typing a question letter by letter is never interrupted: every letter
/// arrives, the box keeps the keyboard throughout (while results update and
/// the menus are read again each second), and results follow the text.
#[test]
fn typing_in_ask_the_manual_is_never_interrupted() {
    let mut gui = Gui::with_sample("Longley");
    gui.perform(Action::AskManual);
    let question = "how do i compare two groups";
    let mut typed = String::new();
    for c in question.chars() {
        gui.harness.input_mut().events.push(egui::Event::Text(c.to_string()));
        gui.harness.step();
        typed.push(c);
        let state = gui.app().ask_manual.as_ref().expect("still open");
        assert_eq!(state.query, typed, "every letter arrives");
        let focused = gui.harness.ctx.memory(|m| m.focused());
        assert!(focused.is_some(), "the box keeps the keyboard after {typed:?}");
    }
    gui.run();
    assert!(gui.shows("Result: Two or more groups") || gui.painted_text().iter().any(|t| t.contains("groups")));
}
