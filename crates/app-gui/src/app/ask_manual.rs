//! Help ▸ Ask the manual: type a question in everyday words and read the
//! sections of the two manuals that answer it, without leaving the app.
//!
//! The search itself is `app_model::manual_search` (BM25 over heading-sized
//! passages with an everyday-word table; no language model). This window
//! lists the best five passages with the sentence that matches best, shows
//! the chosen passage in full (links between pages followed in place), and
//! offers a button for each menu item the passage names, which runs that
//! item as if it were picked from the menu bar.

use app_model::manual_search::{self, Book, ManualIndex, MenuItemPath, Passage, SearchResults};
use eframe::egui::{self, RichText, text::LayoutJob};

use super::{Action, StatsApp, manuals};
use crate::menu_ui::{MenuEntry, MenuNode};

/// How many passages a search lists.
const RESULTS: usize = 5;
/// How often the menus are read again while the window is open, so a
/// button follows whether its item can be used now.
const MENUS_EVERY: f64 = 1.0;
/// Questions offered before anything is typed.
const EXAMPLES: [&str; 6] = [
    "How do I compare two groups?",
    "bell curve",
    "line of best fit",
    "save a graph as a picture",
    "missing values",
    "how many samples do I need",
];

/// The Ask the manual window's state.
pub(super) struct AskManual {
    /// The question typed.
    pub(super) query: String,
    /// The results for `searched`.
    results: SearchResults,
    /// The question `results` answer.
    searched: Option<String>,
    /// The passage shown in full.
    pub(super) shown: Option<usize>,
    /// Passages shown before, for Back.
    history: Vec<usize>,
    /// Put the cursor in the question box next frame.
    focus: bool,
    /// The app's menu items, and whether each can be used now.
    menus: Vec<(MenuItemPath, bool)>,
    /// When the menus were read (egui's clock, in seconds; it also runs in
    /// the web viewer, where `std::time::Instant` does not).
    menus_read_at: Option<f64>,
}

/// What the window asks the app to do.
enum Outcome {
    /// Run the menu item with this id.
    RunMenu(String),
    /// Open a manual's PDF.
    OpenPdf(Book),
}

impl AskManual {
    /// A new window with an empty question, or with `query`.
    pub(super) fn new(query: &str) -> Self {
        Self {
            query: query.to_owned(),
            results: SearchResults::default(),
            searched: None,
            shown: None,
            history: Vec::new(),
            focus: true,
            menus: Vec::new(),
            menus_read_at: None,
        }
    }

    /// Search again when the question changed; show the best passage.
    fn refresh(&mut self, index: &ManualIndex) {
        if self.searched.as_deref() == Some(self.query.as_str()) {
            return;
        }
        self.results =
            if self.query.trim().is_empty() { SearchResults::default() } else { index.search(&self.query, RESULTS) };
        self.searched = Some(self.query.clone());
        self.shown = self.results.hits.first().map(|h| h.passage);
        self.history.clear();
    }

    /// Remember the menus' items from a read of the menu bar.
    fn set_menus(&mut self, tree: &[MenuNode], now: f64) {
        fn walk(node: &MenuNode, path: &mut Vec<String>, out: &mut Vec<(MenuItemPath, bool)>) {
            path.push(node.text.clone());
            match &node.entry {
                MenuEntry::Item { .. } => {
                    out.push((MenuItemPath { id: node.id.clone(), path: path.clone() }, node.enabled))
                }
                MenuEntry::Submenu(children) if node.enabled => {
                    for child in children {
                        walk(child, path, out);
                    }
                }
                _ => {}
            }
            path.pop();
        }
        self.menus.clear();
        for top in tree {
            walk(top, &mut Vec::new(), &mut self.menus);
        }
        self.menus_read_at = Some(now);
    }

    fn menus_due(&self, now: f64) -> bool {
        self.menus_read_at.is_none_or(|t| now - t >= MENUS_EVERY)
    }

    /// The menu items passage `p` names: (id, "Model ▸ Linear models ▸ Linear model…", usable now).
    fn menu_buttons(&self, p: &Passage) -> Vec<(String, String, bool)> {
        let items: Vec<MenuItemPath> = self.menus.iter().map(|(m, _)| m.clone()).collect();
        manual_search::resolve_menu(&p.menus, &items)
            .into_iter()
            .take(3)
            .map(|i| {
                let (item, enabled) = &self.menus[i];
                (item.id.clone(), item.path.join(" ▸ "), *enabled)
            })
            .collect()
    }

    /// Draw the window's contents.
    fn ui(&mut self, ui: &mut egui::Ui, index: &ManualIndex) -> Option<Outcome> {
        let mut outcome = None;
        let field = egui::TextEdit::singleline(&mut self.query)
            .hint_text("Ask a question in your own words, such as “how do I compare two groups?”")
            .desired_width(f32::INFINITY);
        let response = ui.add(field);
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        }
        self.refresh(index);
        let results = self.results.clone();
        if !results.corrections.is_empty() {
            let fixed: Vec<String> =
                results.corrections.iter().map(|(typed, used)| format!("{used} (for {typed})")).collect();
            ui.label(RichText::new(format!("Searched for {}", fixed.join(", "))).weak().small());
        }
        if !results.also.is_empty() && !results.hits.is_empty() {
            ui.label(RichText::new(format!("Also searched for: {}", results.also.join(", "))).weak().small());
        }
        ui.add_space(4.0);
        if self.query.trim().is_empty() {
            ui.label("Type a question, or try one of these:");
            ui.add_space(2.0);
            for example in EXAMPLES {
                if ui.link(example).clicked() {
                    self.query = example.to_owned();
                }
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Answers are the manuals' own sections, found by matching your words (and everyday \
                     words for the same thing) against both books. Everything stays on this computer.",
                )
                .weak()
                .small(),
            );
            return None;
        }
        if results.hits.is_empty() {
            ui.label(format!("Nothing in the manuals matches “{}”. Try other words.", self.query.trim()));
            return None;
        }
        let height = ui.available_height().max(240.0);
        let narrow = ui.available_width() < 640.0;
        let list_width = if narrow { ui.available_width() } else { 290.0_f32.min(ui.available_width() * 0.4) };
        let list = |ui: &mut egui::Ui, this: &mut Self| {
            egui::ScrollArea::vertical().id_salt("ask_manual_results").auto_shrink([false, false]).show(ui, |ui| {
                for hit in &results.hits {
                    let p = &index.passages[hit.passage];
                    let selected = this.shown == Some(hit.passage);
                    let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 6)).corner_radius(6.0).fill(
                        if selected {
                            ui.visuals().selection.bg_fill.gamma_multiply(0.35)
                        } else {
                            egui::Color32::TRANSPARENT
                        },
                    );
                    let inner = frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(&p.heading).strong());
                        ui.label(RichText::new(where_from(p)).weak().small());
                        ui.label(snippet_job(ui, &hit.snippet));
                    });
                    let response =
                        ui.interact(inner.response.rect, ui.id().with(("ask_hit", hit.passage)), egui::Sense::click());
                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Result: {}", p.heading))
                    });
                    if response.clicked() {
                        this.shown = Some(hit.passage);
                        this.history.clear();
                    }
                }
                ui.add_space(8.0);
                crate::dialog_kit::overflow_cues(ui);
            });
        };
        if narrow {
            ui.allocate_ui(egui::vec2(list_width, height * 0.4), |ui| list(ui, self));
            ui.separator();
            self.reader(ui, index, &results, &mut outcome);
        } else {
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(list_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_min_height(height);
                        list(ui, self);
                    },
                );
                ui.separator();
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| self.reader(ui, index, &results, &mut outcome),
                );
            });
        }
        outcome
    }

    /// The passage shown in full, with its menu buttons.
    fn reader(
        &mut self,
        ui: &mut egui::Ui,
        index: &ManualIndex,
        results: &SearchResults,
        outcome: &mut Option<Outcome>,
    ) {
        let Some(shown) = self.shown else { return };
        let Some(p) = index.passages.get(shown) else { return };
        ui.horizontal(|ui| {
            if !self.history.is_empty() && ui.button("‹ Back").clicked() {
                self.shown = self.history.pop();
            }
            ui.label(RichText::new(where_from(p)).weak().small());
        });
        ui.label(RichText::new(&p.heading).heading());
        ui.horizontal_wrapped(|ui| {
            for (id, label, enabled) in self.menu_buttons(p) {
                let button = ui
                    .add_enabled(enabled, egui::Button::new(format!("Open {label}")))
                    .on_hover_text("Run this menu item now")
                    .on_disabled_hover_text("Not available right now: it may need an open table or a report");
                if button.clicked() {
                    *outcome = Some(Outcome::RunMenu(id));
                }
            }
            let pdf = format!("Open the {} (PDF)", p.book.title());
            if ui.button(pdf).on_hover_text("The whole book in your PDF viewer").clicked() {
                *outcome = Some(Outcome::OpenPdf(p.book));
            }
        });
        ui.separator();
        let mut follow = None;
        egui::ScrollArea::vertical().id_salt(("ask_manual_reader", shown)).auto_shrink([false, false]).show(ui, |ui| {
            follow = markdown_ui(ui, &p.markdown, &results.stems);
            ui.add_space(8.0);
            crate::dialog_kit::overflow_cues(ui);
        });
        if let Some(href) = follow {
            if href.contains("://") {
                ui.ctx().open_url(egui::OpenUrl::new_tab(href));
            } else if let Some(next) = index.follow_link(shown, &href) {
                self.history.push(shown);
                self.shown = Some(next);
            }
        }
    }
}

/// "Quick Guide · Model" (with the page title when the section has its own heading).
fn where_from(p: &Passage) -> String {
    if p.heading == p.page { p.book.title().to_owned() } else { format!("{} · {}", p.book.title(), p.page) }
}

/// A snippet with its matched words marked.
fn snippet_job(ui: &egui::Ui, snippet: &manual_search::Snippet) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = egui::TextStyle::Small.resolve(ui.style());
    let color = ui.visuals().text_color();
    let mark = ui.visuals().selection.bg_fill.gamma_multiply(0.45);
    let mut at = 0;
    for range in &snippet.highlights {
        if range.start < at {
            continue;
        }
        job.append(&snippet.text[at..range.start], 0.0, egui::TextFormat::simple(font.clone(), color));
        let format = egui::TextFormat { background: mark, ..egui::TextFormat::simple(font.clone(), color) };
        job.append(&snippet.text[range.clone()], 0.0, format);
        at = range.end;
    }
    job.append(&snippet.text[at..], 0.0, egui::TextFormat::simple(font, color));
    job.wrap.max_width = ui.available_width();
    job
}

/// A piece of a line of Markdown.
#[derive(Debug, PartialEq)]
enum Span {
    Text(String),
    Strong(String),
    Emphasis(String),
    Code(String),
    Link(String, String),
}

/// A line of Markdown as spans: `**strong**`, `*emphasis*`, `` `code` ``,
/// `[links](target)`; pictures and HTML tags dropped.
fn spans(line: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut text = String::new();
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let flush = |text: &mut String, out: &mut Vec<Span>| {
        if !text.is_empty() {
            out.push(Span::Text(std::mem::take(text)));
        }
    };
    let find =
        |from: usize, pat: &[char]| -> Option<usize> { (from..chars.len()).find(|&k| chars[k..].starts_with(pat)) };
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && chars.get(i + 1).is_some_and(char::is_ascii_punctuation) {
            text.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if chars[i..].starts_with(&['*', '*']) {
            if let Some(end) = find(i + 2, &['*', '*']) {
                flush(&mut text, &mut out);
                out.push(Span::Strong(manual_search::plain_inline(&chars[i + 2..end].iter().collect::<String>())));
                i = end + 2;
                continue;
            }
        }
        if c == '*' && chars.get(i + 1).is_some_and(|n| !n.is_whitespace()) {
            if let Some(end) = find(i + 1, &['*']) {
                flush(&mut text, &mut out);
                out.push(Span::Emphasis(manual_search::plain_inline(&chars[i + 1..end].iter().collect::<String>())));
                i = end + 1;
                continue;
            }
        }
        if c == '`' {
            if let Some(end) = find(i + 1, &['`']) {
                flush(&mut text, &mut out);
                out.push(Span::Code(chars[i + 1..end].iter().collect()));
                i = end + 1;
                continue;
            }
        }
        let picture = c == '!' && chars.get(i + 1) == Some(&'[');
        if c == '[' || picture {
            let open = if picture { i + 1 } else { i };
            if let Some(close) = find(open, &[']']) {
                if chars.get(close + 1) == Some(&'(') {
                    if let Some(end) = find(close + 1, &[')']) {
                        if !picture {
                            flush(&mut text, &mut out);
                            let label = manual_search::plain_inline(&chars[open + 1..close].iter().collect::<String>());
                            out.push(Span::Link(label, chars[close + 2..end].iter().collect()));
                        }
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        if c == '<' {
            if let Some(close) = find(i, &['>']) {
                let tag: String = chars[i + 1..close].iter().collect();
                if tag.starts_with('/') || tag.starts_with('!') || tag.chars().next().is_some_and(char::is_alphabetic) {
                    i = close + 1;
                    continue;
                }
            }
        }
        text.push(c);
        i += 1;
    }
    flush(&mut text, &mut out);
    out
}

/// One line of inline Markdown, wrapping, with matched words marked.
/// Returns the target of a link clicked.
fn inline_ui(ui: &mut egui::Ui, line: &str, stems: &[(String, f64)]) -> Option<String> {
    let mut clicked = None;
    let mark = ui.visuals().selection.bg_fill.gamma_multiply(0.45);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for span in spans(line) {
            let (text, style): (String, fn(RichText) -> RichText) = match span {
                Span::Text(t) => (t, |r| r),
                Span::Strong(t) => (t, RichText::strong),
                Span::Emphasis(t) => (t, RichText::italics),
                Span::Code(t) => (t, RichText::code),
                Span::Link(label, href) => {
                    if ui.link(label).on_hover_text(&href).clicked() {
                        clicked = Some(href);
                    }
                    continue;
                }
            };
            let mut at = 0;
            for range in manual_search::highlight(&text, stems) {
                if range.start > at {
                    ui.label(style(RichText::new(&text[at..range.start])));
                }
                ui.label(style(RichText::new(&text[range.clone()])).background_color(mark));
                at = range.end;
            }
            if at < text.len() {
                ui.label(style(RichText::new(&text[at..])));
            }
        }
    });
    clicked
}

/// A section's Markdown drawn as text: paragraphs, headings, lists, tables
/// and code; pictures are named by their caption. Returns the target of a
/// link clicked.
fn markdown_ui(ui: &mut egui::Ui, markdown: &str, stems: &[(String, f64)]) -> Option<String> {
    let mut clicked = None;
    let mut paragraph = String::new();
    let mut code: Option<Vec<&str>> = None;
    let mut table: Vec<Vec<String>> = Vec::new();
    let flush_paragraph = |ui: &mut egui::Ui, paragraph: &mut String, clicked: &mut Option<String>| {
        if !paragraph.trim().is_empty() {
            if let Some(href) = inline_ui(ui, paragraph.trim(), stems) {
                *clicked = Some(href);
            }
            ui.add_space(6.0);
        }
        paragraph.clear();
    };
    let flush_table = |ui: &mut egui::Ui, table: &mut Vec<Vec<String>>, clicked: &mut Option<String>| {
        if table.is_empty() {
            return;
        }
        egui::Grid::new(ui.next_auto_id()).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
            for (r, row) in table.iter().enumerate() {
                for cell in row {
                    if r == 0 {
                        ui.label(RichText::new(manual_search::plain_inline(cell)).strong());
                    } else if let Some(href) = inline_ui(ui, cell, stems) {
                        *clicked = Some(href);
                    }
                }
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        table.clear();
    };
    for line in markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            flush_paragraph(ui, &mut paragraph, &mut clicked);
            match code.take() {
                Some(lines) => {
                    egui::Frame::new().fill(ui.visuals().faint_bg_color).inner_margin(6).corner_radius(4.0).show(
                        ui,
                        |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(lines.join("\n")).monospace());
                        },
                    );
                    ui.add_space(6.0);
                }
                None => code = Some(Vec::new()),
            }
            continue;
        }
        if let Some(lines) = &mut code {
            lines.push(line);
            continue;
        }
        if trimmed.starts_with('|') {
            flush_paragraph(ui, &mut paragraph, &mut clicked);
            if !trimmed.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) {
                table.push(trimmed.trim_matches('|').split('|').map(|c| c.trim().to_owned()).collect());
            }
            continue;
        }
        flush_table(ui, &mut table, &mut clicked);
        if trimmed.is_empty() || trimmed.starts_with("{{#") {
            flush_paragraph(ui, &mut paragraph, &mut clicked);
            continue;
        }
        if let Some(caption) = trimmed.strip_prefix("![") {
            flush_paragraph(ui, &mut paragraph, &mut clicked);
            let caption = caption.split("](").next().unwrap_or("");
            ui.label(RichText::new(format!("Picture: {caption} (in the PDF manual)")).weak().italics().small());
            ui.add_space(4.0);
            continue;
        }
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if hashes > 0 && trimmed.as_bytes().get(hashes) == Some(&b' ') {
            flush_paragraph(ui, &mut paragraph, &mut clicked);
            ui.add_space(4.0);
            ui.label(RichText::new(manual_search::plain_inline(&trimmed[hashes + 1..])).strong());
            continue;
        }
        let item = ["- ", "* ", "+ "].iter().find_map(|m| trimmed.strip_prefix(m)).or_else(|| {
            let digits = trimmed.bytes().take_while(u8::is_ascii_digit).count();
            (digits > 0).then(|| trimmed[digits..].strip_prefix(". ")).flatten()
        });
        if let Some(rest) = item {
            // A list item is a paragraph of its own, its lines that follow
            // (indented) included.
            flush_paragraph(ui, &mut paragraph, &mut clicked);
            paragraph.push_str("•  ");
            paragraph.push_str(rest);
            continue;
        }
        let text = trimmed.trim_start_matches('>').trim_start();
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(text);
    }
    if let Some(lines) = code {
        ui.label(RichText::new(lines.join("\n")).monospace());
    }
    flush_table(ui, &mut table, &mut clicked);
    flush_paragraph(ui, &mut paragraph, &mut clicked);
    clicked
}

impl StatsApp {
    /// Open Ask the manual (or bring it forward), with the cursor in its box.
    pub(super) fn open_ask_manual(&mut self) {
        match &mut self.ask_manual {
            Some(window) => window.focus = true,
            None => self.ask_manual = Some(AskManual::new("")),
        }
    }

    /// The Ask the manual window, when open.
    pub(super) fn ask_manual_window(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let Some(mut state) = self.ask_manual.take() else { return };
        let now = ctx.input(|i| i.time);
        if state.menus_due(now) {
            let (tree, _) = self.read_menus(ctx, None, &mut Vec::new());
            state.set_menus(&tree, now);
        }
        ctx.request_repaint_after_secs(MENUS_EVERY as f32);
        let index = manual_search::manual_index();
        let mut open = true;
        let mut outcome = None;
        crate::dialog_window::DialogWindow::new("Ask the manual")
            .open(&mut open)
            .collapsible(false)
            .default_size([860.0, 600.0])
            .show(ctx, |ui| outcome = state.ui(ui, index));
        match outcome {
            Some(Outcome::RunMenu(id)) => {
                let (_, fired) = self.read_menus(ctx, Some(id.clone()), actions);
                if !fired {
                    self.info(format!("{} is not available right now", id.replace('/', " ▸ ")));
                }
            }
            Some(Outcome::OpenPdf(book)) => actions.push(Action::OpenManual(match book {
                Book::QuickGuide | Book::PhoneGuide => manuals::Manual::QuickGuide,
                Book::Reference | Book::PhoneReference => manuals::Manual::Reference,
            })),
            None => {}
        }
        if open {
            self.ask_manual = Some(state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_lines_split_into_spans() {
        assert_eq!(
            spans("A **bold** and *it* `x` [link](a.md#b) ![pic](p.png) <kbd>K</kbd>"),
            [
                Span::Text("A ".into()),
                Span::Strong("bold".into()),
                Span::Text(" and ".into()),
                Span::Emphasis("it".into()),
                Span::Text(" ".into()),
                Span::Code("x".into()),
                Span::Text(" ".into()),
                Span::Link("link".into(), "a.md#b".into()),
                Span::Text("  K".into()),
            ]
        );
        assert_eq!(spans("2 * 3"), [Span::Text("2 * 3".into())]);
    }
}
