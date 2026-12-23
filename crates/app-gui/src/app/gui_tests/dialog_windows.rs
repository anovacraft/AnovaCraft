//! Dialogs in native windows of their own, as on desktop systems: driven
//! through a stand-in for the system's window maker, which runs each native
//! window's frame with the input queued for it (at the place and size the
//! app asked for) and keeps what it drew.

use super::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// One frame of a native window, as the stand-in ran it.
struct NativeFrame {
    id: egui::ViewportId,
    title: Option<String>,
    /// Where the app asked for the window to open.
    asked: Option<egui::Rect>,
    output: egui::FullOutput,
}

/// The stand-in's screen: where each native window is and what it drew.
#[derive(Default)]
struct Screen {
    places: HashMap<egui::ViewportId, egui::Rect>,
    events: Vec<(egui::ViewportId, egui::Event)>,
    close: Vec<egui::ViewportId>,
    frames: Vec<NativeFrame>,
}

thread_local! {
    static SCREEN: RefCell<Screen> = RefCell::new(Screen::default());
}

/// Open native windows through the stand-in from now on (this thread).
fn use_native_windows(gui: &mut Gui) {
    SCREEN.with(|s| *s.borrow_mut() = Screen::default());
    egui::Context::set_immediate_viewport_renderer(|ctx, mut viewport| {
        let id = viewport.ids.this;
        let (rect, events, close) = SCREEN.with(|s| {
            let mut s = s.borrow_mut();
            let builder = &viewport.builder;
            let rect = *s.places.entry(id).or_insert_with(|| {
                let size = builder.inner_size.unwrap_or(egui::vec2(400.0, 300.0));
                egui::Rect::from_min_size(builder.position.unwrap_or(egui::Pos2::ZERO), size)
            });
            let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut s.events).into_iter().partition(|(v, _)| *v == id);
            s.events = rest;
            let close = s.close.contains(&id);
            s.close.retain(|v| *v != id);
            (rect, mine.into_iter().map(|(_, e)| e).collect::<Vec<_>>(), close)
        });
        let mut info = egui::ViewportInfo {
            inner_rect: Some(rect),
            outer_rect: Some(rect),
            focused: Some(true),
            monitor_size: Some(egui::vec2(2560.0, 1440.0)),
            native_pixels_per_point: Some(1.0),
            ..Default::default()
        };
        if close {
            info.events.push(egui::ViewportEvent::Close);
        }
        let mut viewports = egui::ViewportIdMap::default();
        viewports.insert(id, info);
        let input = egui::RawInput {
            viewport_id: id,
            viewports,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, rect.size())),
            events,
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| (viewport.viewport_ui_cb)(ctx));
        SCREEN.with(|s| {
            let mut s = s.borrow_mut();
            let commands = output.viewport_output.get(&id).map(|o| o.commands.clone()).unwrap_or_default();
            for command in commands {
                if let egui::ViewportCommand::InnerSize(size) = command {
                    let min = s.places[&id].min;
                    s.places.insert(id, egui::Rect::from_min_size(min, size));
                }
            }
            let builder = &viewport.builder;
            let asked = builder.position.zip(builder.inner_size).map(|(p, size)| egui::Rect::from_min_size(p, size));
            s.frames.push(NativeFrame { id, title: builder.title.clone(), asked, output });
        });
    });
    gui.harness.ctx.set_embed_viewports(false);
}

/// The native window titled `title`, if one was shown.
fn window_of(title: &str) -> Option<egui::ViewportId> {
    SCREEN.with(|s| s.borrow().frames.iter().rev().find(|f| f.title.as_deref() == Some(title)).map(|f| f.id))
}

/// The text painted in the last frame of native window `id`, with where.
fn texts(id: egui::ViewportId) -> Vec<(String, egui::Rect)> {
    fn collect(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => out.push((t.galley.text().to_owned(), t.visual_bounding_rect())),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    SCREEN.with(|s| {
        let s = s.borrow();
        let mut out = Vec::new();
        if let Some(frame) = s.frames.iter().rev().find(|f| f.id == id) {
            frame.output.shapes.iter().for_each(|c| collect(&c.shape, &mut out));
        }
        out
    })
}

/// Where native window `id` is on the screen.
fn place(id: egui::ViewportId) -> egui::Rect {
    SCREEN.with(|s| s.borrow().places[&id])
}

/// Give native window `id` an input event in its next frame.
fn send(id: egui::ViewportId, event: egui::Event) {
    SCREEN.with(|s| s.borrow_mut().events.push((id, event)));
}

/// The first (topmost) painted place of `text` in native window `id`.
fn text_at(id: egui::ViewportId, text: &str) -> egui::Rect {
    texts(id).into_iter().find(|(t, _)| t == text).map(|(_, r)| r).unwrap_or_else(|| panic!("“{text}” is painted"))
}

/// A dialog opens in a native window of its own, titled with its name and
/// centred over the app's window; nothing of it is drawn in the app's
/// window. It sizes itself to its contents.
#[test]
fn a_dialog_opens_in_a_window_of_its_own_and_fits_its_contents() {
    let mut gui = Gui::with_sample("Longley");
    use_native_windows(&mut gui);
    gui.menu(&["Model", "Linear model…"]);
    let id = window_of("Linear model").expect("the dialog has a window of its own");
    assert!(texts(id).iter().any(|(t, _)| t == "Response (numeric):"), "its contents are in that window");
    assert!(!gui.painted_text().iter().any(|t| t == "Response (numeric):"), "none of it in the app's window");
    assert!(gui.harness.query_by_role_and_label(Role::Window, "Linear model").is_none());
    let asked = SCREEN.with(|s| s.borrow().frames.iter().find(|f| f.id == id).and_then(|f| f.asked));
    let main = gui.harness.ctx.screen_rect();
    let asked = asked.expect("a place asked for");
    assert!((asked.center().x - main.center().x).abs() < 1.0, "opens centred across the app's window: {asked:?}");
    let window = place(id);
    // Fitted: the window is as tall as its contents and their margins.
    let bottom = texts(id).iter().map(|(_, r)| r.bottom()).fold(0.0_f32, f32::max);
    assert!(window.height() >= bottom && window.height() <= bottom + 60.0, "{window:?} for contents to {bottom}");
}

/// Escape in the dialog's window cancels it; so do its close button and
/// ⌘W (Ctrl+W).
#[test]
fn a_dialog_window_closes_with_escape_its_close_button_or_command_w() {
    let mut gui = Gui::with_sample("Longley");
    use_native_windows(&mut gui);
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: if key == egui::Key::W { egui::Modifiers::COMMAND } else { egui::Modifiers::NONE },
    };
    gui.menu(&["Model", "Linear model…"]);
    let id = window_of("Linear model").expect("a window of its own");
    send(id, key(egui::Key::Escape));
    gui.run();
    assert!(gui.app().dialog.is_none(), "Escape cancels");

    gui.menu(&["Model", "Linear model…"]);
    SCREEN.with(|s| s.borrow_mut().close.push(id));
    gui.run();
    assert!(gui.app().dialog.is_none(), "the close button cancels");

    gui.menu(&["Model", "Linear model…"]);
    send(id, key(egui::Key::W));
    gui.run();
    assert!(gui.app().dialog.is_none(), "⌘W cancels");

    // Closed, it reopens where it was left.
    let before = place(id);
    SCREEN.with(|s| s.borrow_mut().places.insert(id, before.translate(egui::vec2(-300.0, 40.0))));
    gui.menu(&["Model", "Linear model…"]);
    gui.run();
    send(id, key(egui::Key::Escape));
    gui.run();
    SCREEN.with(|s| s.borrow_mut().places.remove(&id));
    gui.menu(&["Model", "Linear model…"]);
    let reopened = SCREEN.with(|s| {
        let s = s.borrow();
        s.frames.iter().rev().find(|f| f.id == id).map(|_| s.places[&id])
    });
    assert_eq!(reopened.map(|r| r.min), Some(before.min + egui::vec2(-300.0, 40.0)), "reopens where it was left");
}

/// A column dragged from the sidebar and let go over the dialog's window
/// lands in the list under the pointer there.
#[test]
fn a_column_dragged_from_the_sidebar_drops_into_a_dialog_window() {
    let mut gui = Gui::with_sample("Longley");
    use_native_windows(&mut gui);
    gui.menu(&["Model", "Linear model…"]);
    let id = window_of("Linear model").expect("a window of its own");
    assert!(texts(id).iter().any(|(t, _)| t == "0 chosen"), "no predictors yet");
    // The predictors list's entry for GNP, on the screen.
    let gnp = texts(id).into_iter().rev().find(|(t, _)| t == "GNP").map(|(_, r)| r).expect("GNP in the list");
    let on_screen = place(id).min + gnp.center().to_vec2();
    let ctx = gui.harness.ctx.clone();
    egui::DragAndDrop::set_payload(&ctx, ColumnDrag { name: "GNP".into(), from: None, graph: 0 });
    let input = gui.harness.input_mut();
    input.events.push(egui::Event::PointerMoved(on_screen));
    input.events.push(egui::Event::PointerButton {
        pos: on_screen,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    gui.run();
    assert!(texts(id).iter().any(|(t, _)| t == "1 chosen"), "GNP is chosen: {:?}", texts(id));
    let _ = text_at(id, "GNP");
}

/// Typing in Ask the manual's own window is never interrupted: every letter
/// arrives while the results update. (A pass egui repeats because the layout
/// changed used to draw the window empty, and the box lost the keyboard
/// when the first results appeared.)
#[test]
fn typing_in_ask_the_manual_in_its_own_window_is_never_interrupted() {
    let mut gui = Gui::with_sample("Longley");
    use_native_windows(&mut gui);
    gui.perform(Action::AskManual);
    let id = window_of("Ask the manual").expect("a window of its own");
    let question = "how do i compare two groups";
    let mut typed = String::new();
    for c in question.chars() {
        send(id, egui::Event::Text(c.to_string()));
        gui.harness.step();
        gui.harness.step();
        typed.push(c);
        let query = gui.app().ask_manual.as_ref().map(|a| a.query.clone()).unwrap_or_default();
        assert_eq!(query, typed, "every letter arrives");
    }
}
