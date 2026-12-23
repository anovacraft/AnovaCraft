//! The Script window.

use super::*;

/// Ask the app to quit, as the window's close button would.
fn request_quit(gui: &mut Gui) {
    let input = gui.harness.input_mut();
    input.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    gui.run();
}

/// Closing the Script window while it asks about unsaved changes counts as
/// Cancel; the unanswered question used to stop quitting from going on.
#[test]
fn closing_the_script_window_mid_question_does_not_block_quitting() {
    let mut gui = Gui::start();
    gui.menu(&["Scripts", "Script window"]);
    gui.harness.get_by_role(Role::MultilineTextInput).type_text("print(1);");
    gui.run();
    gui.click("New");
    assert!(gui.shows("Save the changes to this script before starting a new script?"));
    gui.click("Close window");
    request_quit(&mut gui);
    assert!(!gui.app().quit_confirmed, "the unsaved script is asked about first");
    assert!(gui.shows("Save the changes to this script before quitting?"));
    gui.click("Don't Save");
    assert!(gui.app().quit_confirmed);
}

/// "Don't Save" before opening another script, then cancelling the file
/// picker, keeps the script marked as unsaved.
#[test]
fn dont_save_then_cancelling_open_keeps_the_changes_unsaved() {
    let mut gui = Gui::start();
    gui.menu(&["Scripts", "Script window"]);
    gui.harness.get_by_role(Role::MultilineTextInput).type_text("print(1);");
    gui.run();
    let open = |n: &Node<'_>| n.role() == Role::Button && n.label().as_deref() == Some("Open…");
    gui.harness.get_all_by(open).last().expect("the Script window's Open…").simulate_click();
    gui.run();
    assert!(gui.shows("Save the changes to this script before opening another script?"));
    crate::file_io::test_save_answer::set(None);
    gui.click("Don't Save");
    assert!(gui.app().script.is_modified());
}
