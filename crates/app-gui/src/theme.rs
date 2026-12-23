//! The application's own color tokens. Chosen independently; colors are never
//! the only cue (markers, labels and text carry the same information).

use eframe::egui::{self, Color32, RichText};
use egui_plot::MarkerShape;
use stat_data::MeasurementLevel;

/// Selected rows: points, brush outline.
pub const SELECTED: Color32 = Color32::from_rgb(232, 118, 20);
/// Side-by-side divider at rest.
pub const DIVIDER: Color32 = Color32::from_rgb(112, 128, 156);
/// Side-by-side divider while hovered or dragged.
pub const DIVIDER_ACTIVE: Color32 = Color32::from_rgb(52, 120, 190);
/// Error text.
pub const ERROR: Color32 = Color32::from_rgb(200, 50, 50);

/// "Source changed" marks and banner: amber text and a pale amber fill for
/// the light appearance, or their counterparts for the dark one. Always
/// shown with the ⚠ sign and words, never by colour alone.
pub fn stale_colors(dark: bool) -> (Color32, Color32) {
    if dark {
        (Color32::from_rgb(240, 190, 90), Color32::from_rgb(66, 52, 22))
    } else {
        (Color32::from_rgb(150, 92, 0), Color32::from_rgb(253, 244, 218))
    }
}

/// Accent of the start page's icons, links and highlighted cards, for the
/// light or dark appearance (always beside text).
pub fn start_accent(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(100, 166, 230) } else { DIVIDER_ACTIVE }
}

/// Colors of plots, for the light or the dark appearance. Every plot reads
/// its colors from here, so plots follow the application's mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotPalette {
    /// The appearance these colors are for.
    pub dark: bool,
    /// Plot canvas: a soft tint a step away from the report page, with
    /// rounded corners ([`PLOT_RADIUS`]).
    pub plot_bg: Color32,
    /// One-point frame around the canvas.
    pub container_border: Color32,
    /// Horizontal rules at major ticks of the vertical axis.
    pub grid_major: Color32,
    /// Vertical rules (only when turned on in the axis settings).
    pub grid_vertical: Color32,
    /// Axis baselines and tick marks.
    pub axis_spine: Color32,
    /// Tick labels.
    pub tick_text: Color32,
    /// Axis titles.
    pub axis_label: Color32,
    /// Data points.
    pub point: Color32,
    /// Soft halo behind points in the dark appearance (transparent in light).
    pub point_glow: Color32,
    /// Fitted lines.
    pub fit_line: Color32,
    /// Confidence band outline.
    pub band: Color32,
    /// Zero line of residual plots.
    pub zero_baseline: Color32,
    /// Selected rows (rings, brush outline).
    pub selected: Color32,
    /// A factor's setting in a Response Explorer and the current setting on
    /// the 3-D profiler: a neutral ink of its own, apart from points, fits,
    /// intervals and selection ([`stat_viz::palette::SETTING`]).
    pub setting: Color32,
    /// Translucent fill of the selection box.
    pub brush_fill: Color32,
    /// Fill of the selected part of a bar.
    pub selected_fill: Color32,
    /// Excluded rows.
    pub excluded: Color32,
    /// Pane dividers and headings.
    pub divider: Color32,
    /// Control chart center line.
    pub center_line: Color32,
    /// Control limits.
    pub limit: Color32,
    /// Run-rule violations.
    pub violation: Color32,
    /// 1σ / 2σ zone lines.
    pub zone: Color32,
    /// Lines joining points in order, contours, structural line work.
    pub chart_trace: Color32,
    /// Histogram bars and boxes.
    pub bar_fill: Color32,
    /// Shading behind every other phase of a control chart.
    pub phase_shade: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// `rgba(r, g, b, a)` as CSS composites it: premultiplied in gamma space
/// (egui's `from_rgba_unmultiplied` premultiplies in linear space, which makes
/// faint light colors much stronger than intended).
fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color32 {
    let m = |c: u8| (f32::from(c) * a).round() as u8;
    Color32::from_rgba_premultiplied(m(r), m(g), m(b), (a * 255.0).round() as u8)
}

impl PlotPalette {
    /// The light appearance.
    #[must_use]
    pub fn light() -> Self {
        Self {
            dark: false,
            plot_bg: rgb(0xF7_F7FA),
            container_border: rgb(0xE2_E8F0),
            grid_major: rgba(15, 23, 42, 0.06),
            grid_vertical: rgba(15, 23, 42, 0.03),
            axis_spine: rgb(0xCB_D5E1),
            tick_text: rgb(0x64_748B),
            axis_label: rgb(0x1E_293B),
            point: rgb(0x02_84C7),
            point_glow: Color32::TRANSPARENT,
            fit_line: rgb(0xE1_1D48),
            band: rgba(225, 29, 72, 0.45),
            zero_baseline: rgba(100, 116, 139, 0.5),
            selected: rgb(0xEA_580C),
            setting: rgb(0x33_4155),
            brush_fill: rgba(234, 88, 12, 0.10),
            selected_fill: rgba(234, 88, 12, 0.70),
            excluded: rgb(0x94_A3B8),
            divider: rgb(0x64_748B),
            center_line: rgb(0x05_9669),
            limit: rgb(0xE1_1D48),
            violation: rgb(0xB9_1C1C),
            zone: rgb(0x94_A3B8),
            chart_trace: rgb(0x94_A3B8),
            bar_fill: rgba(2, 132, 199, 0.22),
            phase_shade: rgba(100, 116, 139, 0.08),
        }
    }

    /// The dark appearance.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            dark: true,
            plot_bg: rgb(0x2A_2B30),
            container_border: rgb(0x2B_2D33),
            grid_major: rgba(255, 255, 255, 0.05),
            grid_vertical: rgba(255, 255, 255, 0.03),
            axis_spine: rgb(0x2B_2D33),
            tick_text: rgb(0x9C_A3AF),
            axis_label: rgb(0xE5_E7EB),
            point: rgb(0x38_BDF8),
            point_glow: rgba(56, 189, 248, 0.25),
            fit_line: rgb(0xFF_4566),
            band: rgba(255, 69, 102, 0.5),
            zero_baseline: rgba(156, 163, 175, 0.55),
            selected: rgb(0xFB_923C),
            setting: rgb(0xCB_D5E1),
            brush_fill: rgba(251, 146, 60, 0.12),
            selected_fill: rgba(251, 146, 60, 0.70),
            excluded: rgb(0x6B_7280),
            divider: rgb(0x9C_A3AF),
            center_line: rgb(0x34_D399),
            limit: rgb(0xFF_4566),
            violation: rgb(0xF8_7171),
            zone: rgb(0x4B_5563),
            chart_trace: rgb(0x6B_7280),
            bar_fill: rgba(56, 189, 248, 0.25),
            phase_shade: rgba(156, 163, 175, 0.07),
        }
    }
}

/// The plot colors for the appearance `ui` is drawn in.
#[must_use]
pub fn plot_palette(ui: &egui::Ui) -> PlotPalette {
    if ui.visuals().dark_mode { PlotPalette::dark() } else { PlotPalette::light() }
}

impl PlotPalette {
    /// The diverging ramp of heat maps at `t ∈ [−1, 1]`: blue below zero,
    /// orange above, fading to a neutral that suits the appearance at zero
    /// ([`stat_viz::palette::diverging`]).
    #[must_use]
    pub fn diverging(&self, t: f64) -> Color32 {
        let ends = if self.dark { stat_viz::palette::DIVERGING_DARK } else { stat_viz::palette::DIVERGING_LIGHT };
        let [r, g, b, _] = stat_viz::palette::diverging(t, ends).0;
        Color32::from_rgb(r, g, b)
    }

    /// Text colour that stays legible on `fill`: dark ink on light fills,
    /// white on dark ones.
    #[must_use]
    pub fn ink_on(&self, fill: Color32) -> Color32 {
        let lum = (0.2126 * f32::from(fill.r()) + 0.7152 * f32::from(fill.g()) + 0.0722 * f32::from(fill.b())) / 255.0;
        if lum > 0.5 { rgb(0x1E_293B) } else { Color32::WHITE }
    }
}

/// Colors of the script editor, for the light or the dark appearance.
/// Highlighting only eases reading: every token is also plain text, and the
/// line of an error is marked in the gutter with a glyph as well as a color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptPalette {
    /// Reserved words.
    pub keyword: Color32,
    /// String literals.
    pub string: Color32,
    /// Numbers.
    pub number: Color32,
    /// Comments.
    pub comment: Color32,
    /// Function names.
    pub function: Color32,
    /// Line numbers in the gutter.
    pub gutter: Color32,
    /// Background of the line an error points at.
    pub error_line: Color32,
    /// Error text in the output log, and the gutter mark.
    pub error: Color32,
    /// Notes from the application (not the script) in the output log.
    pub note: Color32,
    /// Background of a bracket and its partner beside the cursor (also
    /// drawn underlined, so colour is not the only cue).
    pub bracket: Color32,
    /// Background of find matches.
    pub found: Color32,
}

impl ScriptPalette {
    /// The light appearance.
    #[must_use]
    pub fn light() -> Self {
        Self {
            keyword: rgb(0x7C_3AED),
            string: rgb(0x04_7857),
            number: rgb(0xB4_5309),
            comment: rgb(0x64_748B),
            function: rgb(0x02_69A1),
            gutter: rgb(0x94_A3B8),
            error_line: rgba(225, 29, 72, 0.12),
            error: rgb(0xB9_1C1C),
            note: rgb(0x47_5569),
            bracket: rgba(2, 105, 161, 0.18),
            found: rgba(234, 179, 8, 0.30),
        }
    }

    /// The dark appearance.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            keyword: rgb(0xC4_B5FD),
            string: rgb(0x6E_E7B7),
            number: rgb(0xFC_D34D),
            comment: rgb(0x8B_93A1),
            function: rgb(0x7D_D3FC),
            gutter: rgb(0x6B_7280),
            error_line: rgba(255, 69, 102, 0.18),
            error: rgb(0xF8_7171),
            note: rgb(0x9C_A3AF),
            bracket: rgba(125, 211, 252, 0.25),
            found: rgba(250, 204, 21, 0.28),
        }
    }

    /// The script colors for the appearance `ui` is drawn in.
    #[must_use]
    pub fn of(ui: &egui::Ui) -> Self {
        if ui.visuals().dark_mode { Self::dark() } else { Self::light() }
    }
}

/// Size of tick labels at the standard text size, in points.
pub const TICK_LABEL_SIZE: f32 = 10.0;
/// Size of axis titles at the standard text size, in points.
pub const AXIS_TITLE_SIZE: f32 = 11.5;

/// Style a plot draws with: a transparent canvas (the canvas and grid are
/// painted behind the plot by `plot_axes::PlotChrome`), the frame color, and
/// tabular (monospaced) tick labels at text scale `scale`. Returns the style
/// to restore afterwards (`ui.set_style(saved)`).
#[must_use]
pub fn begin_plot(ui: &mut egui::Ui, pal: &PlotPalette, scale: f32) -> std::sync::Arc<egui::Style> {
    let saved = ui.style().clone();
    let style = ui.style_mut();
    style.visuals.extreme_bg_color = Color32::TRANSPARENT;
    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, pal.container_border);
    style.visuals.override_text_color = Some(pal.tick_text);
    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::monospace(TICK_LABEL_SIZE * scale));
    saved
}

/// An axis title in the plot style at text scale `scale` in `family`
/// (egui_plot draws titles in the body style, which [`begin_plot`] sets to
/// the tick-label face, so the title carries its own font and color).
#[must_use]
pub fn axis_title(
    text: impl Into<String>,
    scale: f32,
    family: &egui::FontFamily,
    pal: &PlotPalette,
) -> egui::RichText {
    egui::RichText::new(text).font(egui::FontId::new(AXIS_TITLE_SIZE * scale, family.clone())).color(pal.axis_label)
}

/// Font family of serif plot titles (Liberation Serif, see
/// [`install_fonts`]).
#[must_use]
pub fn plot_serif() -> egui::FontFamily {
    egui::FontFamily::Name(PLOT_SERIF.into())
}

/// Name of the [`plot_serif`] family.
const PLOT_SERIF: &str = "plot-serif";

/// An axis title in math markup: plain text exactly as [`axis_title`],
/// anything else set with scripts and fractions in the same font and color.
pub fn axis_title_math(
    ctx: &egui::Context,
    text: &stat_viz::MathText,
    scale: f32,
    family: &egui::FontFamily,
    pal: &PlotPalette,
) -> egui::WidgetText {
    let font = egui::FontId::new(AXIS_TITLE_SIZE * scale, family.clone());
    stat_viz::math_text::egui_text::widget_text(ctx, text, |t| axis_title(t, scale, family, pal), &font, pal.axis_label)
}

/// Colour of a measurement level's outlined icon on the light or dark
/// background (the icon's shape and its tooltip carry the level too).
pub fn level_glyph_color(level: MeasurementLevel, dark: bool) -> Color32 {
    if !dark {
        return level_color(level);
    }
    match level {
        MeasurementLevel::Continuous => Color32::from_rgb(86, 196, 182),
        MeasurementLevel::Nominal => Color32::from_rgb(190, 150, 222),
        MeasurementLevel::Ordinal => Color32::from_rgb(230, 180, 80),
    }
}

/// Badge colour of a measurement level (its icon carries the level too).
pub fn level_color(level: MeasurementLevel) -> Color32 {
    match level {
        MeasurementLevel::Continuous => Color32::from_rgb(38, 140, 128),
        MeasurementLevel::Nominal => Color32::from_rgb(138, 92, 170),
        MeasurementLevel::Ordinal => Color32::from_rgb(196, 138, 28),
    }
}

/// Group colors, from the Okabe–Ito color-blind-safe palette (Okabe & Ito 2008,
/// "Color Universal Design"), ordered for contrast on light and dark backgrounds.
/// Orange is left out because it marks selection.
const GROUP_COLORS: [Color32; 6] = [
    Color32::from_rgb(0, 114, 178),   // blue
    Color32::from_rgb(0, 158, 115),   // bluish green
    Color32::from_rgb(204, 121, 167), // reddish purple
    Color32::from_rgb(86, 180, 233),  // sky blue
    Color32::from_rgb(213, 94, 0),    // vermillion
    Color32::from_rgb(120, 120, 120), // gray
];

/// Marker shapes paired with the group colors, so groups stay distinguishable
/// without color.
const GROUP_SHAPES: [MarkerShape; 6] = [
    MarkerShape::Circle,
    MarkerShape::Square,
    MarkerShape::Diamond,
    MarkerShape::Up,
    MarkerShape::Down,
    MarkerShape::Asterisk,
];

/// The group colors on the dark canvas: the first (blue) and last (gray) are
/// lightened, which otherwise sit too close to the canvas; the rest keep
/// their light-appearance values.
const GROUP_COLORS_DARK: [Color32; 6] = [
    Color32::from_rgb(64, 140, 230),  // blue, lightened
    Color32::from_rgb(0, 158, 115),   // bluish green
    Color32::from_rgb(204, 121, 167), // reddish purple
    Color32::from_rgb(86, 180, 233),  // sky blue
    Color32::from_rgb(213, 94, 0),    // vermillion
    Color32::from_rgb(160, 160, 160), // gray, lightened
];

/// A row's own colour as plots draw it: the stored sRGB colour, with the
/// palette's dark counterpart on a dark canvas.
#[must_use]
pub fn row_color(c: stat_data::RowColor, dark: bool) -> Color32 {
    let rgba = stat_viz::row_styles::rgba(c);
    let [r, g, b, _] = if dark { stat_viz::palette::for_dark(rgba).0 } else { rgba.0 };
    Color32::from_rgb(r, g, b)
}

/// The plot marker of a row marker.
#[must_use]
pub fn row_marker(m: stat_data::RowMarker) -> MarkerShape {
    use stat_data::RowMarker as M;
    match m {
        M::Circle => MarkerShape::Circle,
        M::Square => MarkerShape::Square,
        M::Diamond => MarkerShape::Diamond,
        M::Up => MarkerShape::Up,
        M::Down => MarkerShape::Down,
        M::Plus => MarkerShape::Plus,
        M::Cross => MarkerShape::Cross,
        M::Asterisk => MarkerShape::Asterisk,
    }
}

impl PlotPalette {
    /// Color and marker shape for group `index` (cycling after six groups, with
    /// the shape sequence offset so color/shape pairs stay distinct for 36
    /// groups).
    #[must_use]
    pub fn group_style(&self, index: usize) -> (Color32, MarkerShape) {
        let colors = if self.dark { &GROUP_COLORS_DARK } else { &GROUP_COLORS };
        let n = colors.len();
        (colors[index % n], GROUP_SHAPES[(index + index / n) % n])
    }
}

/// Interface typeface: Inter (Rasmus Andersson; SIL Open Font License 1.1),
/// designed for legibility on screens at small sizes.
const INTER: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.otf");
/// Inter SemiBold (same family and licence), for titles, section headings and
/// the main button of a dialog: weight, not only size, sets them apart.
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
/// Typeface for numbers in tables and code-like text: JetBrains Mono (SIL
/// Open Font License 1.1), with distinct 0/O and 1/l/I.
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
/// Symbol fallback: DejaVu Sans (Bitstream Vera licence), for mathematical
/// and geometric symbols the two text fonts lack (∈, ⋯, ▸, ▾, ◌, ᵀ, ↺ …).
const DEJAVU_SANS: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");
/// Combining macron and circumflex placed over the preceding capital without
/// mark positioning, so X̄ and λ̂ draw with their bar and hat, and a chevron
/// for egui's submenu arrow (U+23F5), so submenus end in › as desktop menus
/// do (built from Inter's glyphs by `assets/fonts/build_marks.py`; SIL Open
/// Font License 1.1).
const MARKS: &[u8] = include_bytes!("../assets/fonts/AnovaCraftMarks.ttf");

/// Use Inter for interface and report text and JetBrains Mono for monospaced
/// text, with DejaVu Sans and then egui's built-in fonts behind them for
/// symbols those fonts lack (so no character is drawn as an empty box), and
/// Liberation Serif for plots whose plot font is serif ([`plot_serif`]).
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("inter".to_owned(), std::sync::Arc::new(egui::FontData::from_static(INTER)));
    fonts
        .font_data
        .insert("jetbrains-mono".to_owned(), std::sync::Arc::new(egui::FontData::from_static(JETBRAINS_MONO)));
    fonts.font_data.insert("dejavu-sans".to_owned(), std::sync::Arc::new(egui::FontData::from_static(DEJAVU_SANS)));
    fonts.font_data.insert("marks".to_owned(), std::sync::Arc::new(egui::FontData::from_static(MARKS)));
    fonts
        .font_data
        .insert("inter-semibold".to_owned(), std::sync::Arc::new(egui::FontData::from_static(INTER_SEMIBOLD)));
    fonts.families.insert(
        semibold(),
        vec!["marks".to_owned(), "inter-semibold".to_owned(), "inter".to_owned(), "dejavu-sans".to_owned()],
    );
    // The marks font has only combining marks and the submenu chevron, so it
    // goes first and every other character falls through to the text fonts.
    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        list.splice(0..0, ["marks".to_owned(), "inter".to_owned(), "dejavu-sans".to_owned()]);
    }
    if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
        // Symbols missing from the monospace font come from Inter, then DejaVu.
        list.splice(
            0..0,
            ["marks".to_owned(), "jetbrains-mono".to_owned(), "inter".to_owned(), "dejavu-sans".to_owned()],
        );
    }
    // Serif plot titles (the plot font), with the interface fonts behind it.
    fonts.font_data.insert(
        "liberation-serif".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(stat_viz::raster::LIBERATION_SERIF)),
    );
    let mut serif = vec!["marks".to_owned(), "liberation-serif".to_owned(), "dejavu-sans".to_owned()];
    serif.extend(fonts.families.get(&egui::FontFamily::Proportional).into_iter().flatten().cloned());
    fonts.families.insert(plot_serif(), serif);
    ctx.set_fonts(fonts);
}

/// The semibold interface family (Inter SemiBold, falling back to the
/// regular fonts for symbols it lacks).
pub fn semibold() -> egui::FontFamily {
    egui::FontFamily::Name("semibold".into())
}

/// Semibold text of `size` points, or the regular face where the fonts were
/// not installed (a bare context in unit tests).
pub fn strong_font(ui: &egui::Ui, size: f32) -> egui::FontId {
    let family = semibold();
    let installed = ui.fonts(|f| f.families().contains(&family));
    egui::FontId::new(size, if installed { family } else { egui::FontFamily::Proportional })
}

/// Colours of the window's own chrome (sidebar, panels, controls and the
/// accent), for the light or dark appearance. Chosen for this application;
/// the accent always sits beside text or a shape, never alone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chrome {
    /// Main buttons, the chosen segment's ring, links and switches that are on.
    pub accent: Color32,
    /// Text and icons on an accent fill.
    pub on_accent: Color32,
    /// Selection highlight behind sidebar entries and selected text.
    pub accent_tint: Color32,
    /// Text on the selection highlight.
    pub accent_ink: Color32,
    /// The sidebar's background, a step away from the content.
    pub sidebar: Color32,
    /// The data grid, reports and dialogs.
    pub content: Color32,
    /// Hairlines between rows, panels and sections.
    pub separator: Color32,
    /// Secondary text: subtitles, column headings, units.
    pub secondary: Color32,
    /// Small headings in the sidebar and menus.
    pub tertiary: Color32,
    /// Track behind a segmented control and search fields.
    pub track: Color32,
    /// Track of a switch that is off: darker than `track`, so an off
    /// switch stays visible on a white menu.
    pub switch_off: Color32,
    /// The chosen segment of a segmented control.
    pub segment: Color32,
    /// Ordinary (secondary) buttons: fill and edge.
    pub control: Color32,
    /// Edge of ordinary buttons and fields.
    pub control_edge: Color32,
    /// Ordinary buttons under the pointer.
    pub control_hover: Color32,
    /// Ordinary buttons while pressed.
    pub control_pressed: Color32,
    /// Body text.
    pub text: Color32,
    /// The drawn title bar's Close button under the pointer (Windows), behind
    /// a white cross.
    pub close_hover: Color32,
    /// Menus and drop-down lists: a panel raised above the page.
    pub menu: Color32,
    /// A menu item that destroys something (Remove report): its text, and
    /// under the pointer (with `close_hover`'s red behind white text).
    pub destructive: Color32,
}

impl Chrome {
    /// The light appearance.
    #[must_use]
    pub fn light() -> Self {
        Self {
            accent: rgb(0x1F_6FEB),
            on_accent: Color32::WHITE,
            accent_tint: rgb(0xD8_E6FD),
            accent_ink: rgb(0x0B_4FC4),
            sidebar: rgb(0xEC_ECF0),
            content: Color32::WHITE,
            separator: rgb(0xE3_E3E8),
            secondary: rgb(0x6B_6B73),
            tertiary: rgb(0x8A_8A92),
            track: rgb(0xEC_ECF0),
            switch_off: rgb(0xD6_D6DC),
            segment: Color32::WHITE,
            control: Color32::WHITE,
            control_edge: rgb(0xD2_D2D8),
            control_hover: rgb(0xF4_F4F7),
            control_pressed: rgb(0xE6_E6EB),
            text: rgb(0x1D_1D1F),
            close_hover: rgb(0xC9_3B2F),
            menu: rgb(0xFC_FCFD),
            destructive: rgb(0xC9_3B2F),
        }
    }

    /// The dark appearance.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            accent: rgb(0x2F_7BF0),
            on_accent: Color32::WHITE,
            accent_tint: rgb(0x1E_3A6B),
            accent_ink: rgb(0xA9_CBFF),
            sidebar: rgb(0x1A_1A1D),
            content: rgb(0x21_2125),
            separator: rgb(0x34_343A),
            secondary: rgb(0xA0_A0A8),
            tertiary: rgb(0x80_8088),
            track: rgb(0x2C_2C31),
            switch_off: rgb(0x40_4047),
            segment: rgb(0x48_484F),
            control: rgb(0x2E_2E33),
            control_edge: rgb(0x40_4047),
            control_hover: rgb(0x38_383E),
            control_pressed: rgb(0x43_434A),
            text: rgb(0xE8_E8EC),
            close_hover: rgb(0xC9_3B2F),
            menu: rgb(0x2C_2C31),
            destructive: rgb(0xFF_6F64),
        }
    }

    /// The chrome colours for the appearance `ui` is drawn in.
    #[must_use]
    pub fn of(ui: &egui::Ui) -> Self {
        if ui.visuals().dark_mode { Self::dark() } else { Self::light() }
    }

    /// The chrome colours for the appearance `ctx` currently draws in.
    #[must_use]
    pub fn of_ctx(ctx: &egui::Context) -> Self {
        if ctx.style().visuals.dark_mode { Self::dark() } else { Self::light() }
    }
}

/// A chevron centred in `rect`: pointing right when closed (`openness` 0),
/// turning to point down as it opens (1). Used for every fold control.
pub fn paint_chevron(painter: &egui::Painter, rect: egui::Rect, openness: f32, color: Color32) {
    let size = rect.height().min(rect.width()) * 0.32;
    let center = rect.center();
    let rot = egui::emath::Rot2::from_angle(openness * std::f32::consts::FRAC_PI_2);
    let points = [egui::vec2(-0.5, -1.0), egui::vec2(0.5, 0.0), egui::vec2(-0.5, 1.0)].map(|v| center + rot * (v * size));
    painter.add(egui::Shape::line(points.to_vec(), egui::Stroke::new(1.6_f32, color)));
}

/// Corner radius of buttons, fields and segmented controls.
pub const CONTROL_RADIUS: u8 = 5;

/// Corner radius of plot canvases and of cards such as the Effect Pareto.
pub const PLOT_RADIUS: f32 = 8.0;

/// Restyle egui's widgets with the [`Chrome`] colours: white buttons with a
/// thin edge, rounder corners, a tinted selection, accent links, and roomier
/// buttons and menus, in both the light and dark styles.
fn apply_design_style(ctx: &egui::Context) {
    for (theme, c) in [(egui::Theme::Light, Chrome::light()), (egui::Theme::Dark, Chrome::dark())] {
        ctx.style_mut_of(theme, |s| {
            let v = &mut s.visuals;
            let radius = egui::CornerRadius::same(CONTROL_RADIUS);
            v.panel_fill = c.content;
            v.window_fill = c.content;
            v.faint_bg_color = if theme == egui::Theme::Dark { rgb(0x26_262A) } else { rgb(0xF7_F7F9) };
            v.hyperlink_color = c.accent;
            v.selection.bg_fill = c.accent_tint;
            v.selection.stroke = egui::Stroke::new(1.0_f32, c.accent_ink);
            v.window_corner_radius = egui::CornerRadius::same(10);
            v.menu_corner_radius = egui::CornerRadius::same(8);
            v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, c.separator);
            v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, c.text);
            v.widgets.noninteractive.corner_radius = radius;
            for (w, fill) in [
                (&mut v.widgets.inactive, c.control),
                (&mut v.widgets.hovered, c.control_hover),
                (&mut v.widgets.active, c.control_pressed),
                (&mut v.widgets.open, c.control_pressed),
            ] {
                w.weak_bg_fill = fill;
                w.corner_radius = radius;
                w.expansion = 0.0;
            }
            v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, c.control_edge);
            v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, c.text);
            v.widgets.inactive.bg_fill = c.control;
            // Under the pointer a control's edge firms up: darker on the light
            // page, lighter on the dark one. (Scaling the colour up, as this
            // once did, saturated the light edge to white: hovered buttons
            // lost their outline.)
            let firmer = if theme == egui::Theme::Dark { Color32::WHITE } else { Color32::BLACK };
            v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, hovered_edge(c.control_edge, firmer));
            v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, c.text);
            v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, c.accent);
            v.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, c.control_edge);
            s.spacing.button_padding = egui::vec2(6.0, 2.0);
            s.spacing.menu_margin = egui::Margin::same(5);
        });
    }
}

/// A control's edge under the pointer: `edge` a step towards `firmer`
/// (black on the light page, white on the dark one).
fn hovered_edge(edge: Color32, firmer: Color32) -> Color32 {
    edge.lerp_to_gamma(firmer, 0.18)
}

/// Height of a row in a menu, in points.
pub const MENU_ROW: f32 = 24.0;

/// Corner radius of a menu's panel; its rows' highlights are rounded by
/// this less the panel's margin, so the corners run parallel.
pub const MENU_RADIUS: u8 = 10;

/// Inner margin of a menu's panel.
pub const MENU_MARGIN: i8 = 5;

/// The look of menus, context menus and drop-down lists, after the menus of
/// desktop systems today: a panel a step lighter than the page (darker in the
/// dark appearance) with large rounded corners, a hairline edge and a soft,
/// wide shadow; rows 24 points tall; the row under the pointer filled in the
/// accent colour with white text, its corners rounded to match the panel's.
/// `style` is the style the menus are opened from.
#[must_use]
pub fn menu_style(style: &egui::Style) -> egui::Style {
    let mut s = style.clone();
    let dark = s.visuals.dark_mode;
    let c = if dark { Chrome::dark() } else { Chrome::light() };
    let v = &mut s.visuals;
    v.window_fill = c.menu;
    v.window_stroke = egui::Stroke::new(
        1.0_f32,
        if dark { Color32::from_white_alpha(30) } else { Color32::from_black_alpha(30) },
    );
    v.menu_corner_radius = egui::CornerRadius::same(MENU_RADIUS);
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 30,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 130 } else { 46 }),
    };
    let row = egui::CornerRadius::same(MENU_RADIUS - MENU_MARGIN as u8);
    // A row being pressed turns a light tint with the plain text colour.
    // egui draws "strong" text (headings in menus and pop-ups) in the
    // pressed look's ink, so that ink cannot be the white of the
    // highlighted rows: strong text would vanish on the menu.
    for (w, fill, ink) in [
        (&mut v.widgets.hovered, c.accent, c.on_accent),
        (&mut v.widgets.active, c.accent_tint, c.text),
        (&mut v.widgets.open, c.accent, c.on_accent),
    ] {
        w.weak_bg_fill = fill;
        w.bg_fill = fill;
        w.bg_stroke = egui::Stroke::NONE;
        w.fg_stroke = egui::Stroke::new(1.0_f32, ink);
        w.corner_radius = row;
        w.expansion = 0.0;
    }
    v.widgets.inactive.corner_radius = row;
    s.spacing.menu_margin = egui::Margin::same(MENU_MARGIN);
    s.spacing.menu_width = 200.0;
    // Rows grow with the controls: taller in the touch layout.
    s.spacing.interact_size.y = MENU_ROW.max(style.spacing.interact_size.y + 4.0);
    s.spacing.item_spacing.y = 1.0;
    s
}

/// The look of a dialog's (or other floating window's) frame and title bar,
/// from `style`, the page's style: no tinted band behind the title, which
/// is semibold at 14 points (times the text-size setting) and centred; a
/// small grey close cross that darkens under the pointer, on a round fill;
/// a faint hairline for the window's edge and the rule under the title; a
/// little more room at the sides and foot than egui gives. Only the frame and
/// title bar are drawn in it: the window's contents keep the page's style
/// (`dialog_kit::WindowExt::show_dialog`).
#[must_use]
pub fn window_chrome_style(style: &egui::Style) -> egui::Style {
    let mut s = style.clone();
    let dark = s.visuals.dark_mode;
    let c = if dark { Chrome::dark() } else { Chrome::light() };
    let scale = s.text_styles.get(&egui::TextStyle::Body).map_or(1.0, |f| f.size / BODY_SIZE);
    s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::new(14.0 * scale, semibold()));
    let v = &mut s.visuals;
    v.window_highlight_topmost = false;
    v.window_stroke =
        egui::Stroke::new(1.0_f32, if dark { Color32::from_white_alpha(34) } else { Color32::from_black_alpha(34) });
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.5_f32, c.secondary);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, c.text);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.5_f32, c.text);
    s.spacing.icon_width = 12.0 * scale;
    s.spacing.window_margin = egui::Margin { left: 12, right: 12, top: 6, bottom: 10 };
    s
}

/// The main action of a dialog or report (Run, Create, Update): an accent
/// button with white semibold text. Ordinary buttons stay white with a thin
/// edge, so the main action is the one the eye finds first.
pub fn primary_button(ui: &egui::Ui, text: impl Into<String>) -> egui::Button<'static> {
    let c = Chrome::of(ui);
    let size = ui.style().text_styles.get(&egui::TextStyle::Button).map_or(13.0, |f| f.size);
    egui::Button::new(RichText::new(text).color(c.on_accent).font(strong_font(ui, size)))
        .fill(c.accent)
        .stroke(egui::Stroke::NONE)
}

/// Report and page titles: semibold, [`TITLE_SIZE`] points at the standard
/// text size.
pub fn title_text(ui: &egui::Ui, text: impl Into<String>) -> RichText {
    RichText::new(text).font(strong_font(ui, TITLE_SIZE * text_scale(ui)))
}

/// Section headings in reports: semibold, [`SECTION_SIZE`] points at the
/// standard size.
pub fn section_text(ui: &egui::Ui, text: impl Into<String>) -> RichText {
    RichText::new(text).font(strong_font(ui, SECTION_SIZE * text_scale(ui)))
}

/// Small headings above groups (sidebar, menus, the kind of a report):
/// semibold, 11 points, in the tertiary colour.
pub fn kicker_text(ui: &egui::Ui, text: impl Into<String>) -> RichText {
    RichText::new(text).font(strong_font(ui, kicker_size(ui))).color(Chrome::of(ui).tertiary)
}

/// The size of small group headings ([`kicker_text`], report kinds): never
/// below [`TOUCH_SMALL_SIZE`] (at the user's text size) in the touch layout.
pub fn kicker_size(ui: &egui::Ui) -> f32 {
    let size = KICKER_SIZE * text_scale(ui);
    if is_touch(ui.ctx()) { size.max(TOUCH_SMALL_SIZE * text_scale(ui) / TOUCH_TEXT_SCALE) } else { size }
}

/// Body text at the standard text size, in points (13, as on desktop
/// platforms' own interfaces).
pub const BODY_SIZE: f32 = 13.0;
/// Titles of reports and pages, in points at the standard text size.
pub const TITLE_SIZE: f32 = 19.0;
/// Section headings, in points at the standard text size.
pub const SECTION_SIZE: f32 = 15.0;
/// Small group headings, in points at the standard text size.
pub const KICKER_SIZE: f32 = 11.0;

/// Windows (dialogs, Settings) stand out from the reports and grid behind
/// them: in the light theme the default window has the panels' own fill and a
/// faint shadow, so it gets a white fill, a darker edge and a deeper shadow;
/// the dark theme gets a slightly lighter edge.
///
/// Scroll bars are always drawn where content overflows (egui's default
/// hides them until the pointer is over the area), so a list, report or
/// grid with more to see says so before anyone hovers it.
pub fn apply_window_style(ctx: &egui::Context) {
    window_style(ctx, cfg!(target_os = "ios"));
}

/// [`apply_window_style`], with the touch layout on top when `touch`.
fn window_style(ctx: &egui::Context, touch: bool) {
    apply_design_style(ctx);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |s| {
            s.spacing.scroll = egui::style::ScrollStyle {
                bar_width: 8.0,
                dormant_background_opacity: 0.5,
                dormant_handle_opacity: 0.7,
                active_background_opacity: 0.6,
                active_handle_opacity: 0.85,
                ..egui::style::ScrollStyle::solid()
            };
        });
    }
    ctx.style_mut_of(egui::Theme::Light, |s| {
        s.visuals.window_fill = Color32::WHITE;
        s.visuals.window_stroke = egui::Stroke::new(1.0_f32, Color32::from_gray(190));
        s.visuals.window_shadow =
            egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 2, color: Color32::from_black_alpha(70) };
    });
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.visuals.window_stroke = egui::Stroke::new(1.0_f32, Color32::from_gray(80));
    });    // The iPad: sized for fingers. Last, so its wider scroll bars are not
    // replaced by the desktop's above.
    if touch {
        apply_touch_style(ctx);
    }
}

/// Text in the touch layout is this much larger than the desktop's at the
/// same text-size setting: 13-point body text becomes 13½ points at Standard,
/// and Large (16¼ points) comes near the 17 points of the iPad's own body text.
pub const TOUCH_TEXT_SCALE: f32 = 1.04;

/// Height of buttons, check boxes, fields and list rows in the touch layout,
/// in points (the desktop's are 18): close to the 44-point targets the iPad's
/// own controls give a fingertip, with the spacing between them.
pub const TOUCH_CONTROL_HEIGHT: f32 = 38.0;

/// Small print, hints and group headings in the touch layout, in points at
/// the standard text size (14.4 at Large): scaled from the desktop's 10.5
/// they would be about 11, too small on an iPad held at arm's length.
pub const TOUCH_SMALL_SIZE: f32 = 12.0;

/// The narrowest a dialog sheet is in the touch layout, in points (never
/// more than nine tenths of the window).
pub const TOUCH_SHEET_MIN_WIDTH: f32 = 600.0;

fn touch_id() -> egui::Id {
    egui::Id::new("anovacraft_touch_layout")
}

/// Whether `ctx` uses the touch layout ([`apply_touch_style`]).
pub fn is_touch(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(touch_id())).unwrap_or(false)
}

/// The touch layout, which the iPad version uses: larger text
/// ([`TOUCH_TEXT_SCALE`], applied by [`apply_text_scale`], so the sizes that
/// grow with the text grow too), controls [`TOUCH_CONTROL_HEIGHT`] points
/// tall with more room around them, larger check boxes and radio buttons,
/// rounder corners, menu rows to match, wider scroll bars that are always
/// shown, and wider grips on window edges. Colours, fonts and icons stay as
/// on the desktop. Call after [`apply_window_style`] (the iPad does so from
/// it) and before [`apply_text_scale`].
pub fn apply_touch_style(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(touch_id(), true));
    ctx.all_styles_mut(|s| {
        let sp = &mut s.spacing;
        sp.interact_size = egui::vec2(48.0, TOUCH_CONTROL_HEIGHT);
        sp.button_padding = egui::vec2(12.0, 6.0);
        sp.item_spacing = egui::vec2(10.0, 8.0);
        sp.icon_width = 22.0;
        sp.icon_width_inner = 12.0;
        sp.icon_spacing = 8.0;
        sp.indent = 24.0;
        sp.slider_width = 180.0;
        sp.text_edit_width = 260.0;
        sp.combo_height = 360.0;
        sp.menu_margin = egui::Margin::same(8);
        sp.window_margin = egui::Margin::same(18);
        sp.scroll.bar_width = 12.0;
        sp.scroll.floating = false;
        let v = &mut s.visuals;
        let radius = egui::CornerRadius::same(10);
        v.window_corner_radius = egui::CornerRadius::same(16);
        v.menu_corner_radius = egui::CornerRadius::same(14);
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = radius;
        }
        s.interaction.resize_grab_radius_side = 12.0;
        s.interaction.resize_grab_radius_corner = 20.0;
    });
}

/// Colour laid over the workspace behind the dialog in front, so the eye goes
/// to the dialog (drawn only: clicks and drops still reach the workspace).
pub fn dialog_scrim(dark: bool) -> Color32 {
    if dark { Color32::from_black_alpha(70) } else { Color32::from_black_alpha(26) }
}

/// Body text size before the user's text-size setting.
fn standard_body_size() -> f32 {
    BODY_SIZE
}

/// The application's type scale at the standard text size: 13-point body
/// and buttons, 12.5-point numbers, 10.5-point small print (never smaller,
/// so notes stay readable) and semibold 17-point headings.
fn standard_text_styles() -> std::collections::BTreeMap<egui::TextStyle, egui::FontId> {
    use egui::{FontFamily, FontId, TextStyle};
    [
        (TextStyle::Small, FontId::new(10.5, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(BODY_SIZE, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
        (TextStyle::Heading, FontId::new(17.0, semibold())),
    ]
    .into_iter()
    .collect()
}

/// Set every text style to its standard size times `scale` (the user's text-size
/// setting), in both the light and dark styles; in the touch layout, times
/// [`TOUCH_TEXT_SCALE`] as well.
pub fn apply_text_scale(ctx: &egui::Context, scale: f32) {
    let touch = is_touch(ctx);
    let user = scale;
    let scale = if touch { scale * TOUCH_TEXT_SCALE } else { scale };
    let styles: std::collections::BTreeMap<_, _> = standard_text_styles()
        .into_iter()
        .map(|(style, mut font)| {
            font.size =
                if touch && style == egui::TextStyle::Small { TOUCH_SMALL_SIZE * user } else { font.size * scale };
            (style, font)
        })
        .collect();
    ctx.all_styles_mut(|s| s.text_styles = styles.clone());
}

/// Wait `seconds` of stillness before showing a control's tooltip, in both
/// the light and dark styles. Tooltips still appear only while the pointer
/// is still, and a click hides them (egui's own behaviour). Moving on to
/// another control waits the full delay again: egui's grace time, which shows
/// the next tooltip at once after one was open, is turned off.
pub fn apply_tooltip_delay(ctx: &egui::Context, seconds: f32) {
    ctx.all_styles_mut(|s| {
        s.interaction.tooltip_delay = seconds;
        s.interaction.tooltip_grace_time = 0.0;
        s.interaction.show_tooltips_only_when_still = true;
    });
}

/// How much larger than standard the text currently is (1 at the standard
/// size), for sizes and spacings that must grow with the text.
pub fn text_scale(ui: &egui::Ui) -> f32 {
    ui.style().text_styles.get(&egui::TextStyle::Body).map_or(1.0, |f| f.size / standard_body_size())
}

/// A small window glyph (an outlined window with a title bar, after the
/// open-licensed Lucide `app-window` icon), drawn with shapes at the text
/// size, in `color`. Marks a view shown in a window of its own; callers add
/// a tooltip or label saying which view, so the mark never relies on colour.
pub fn window_glyph(ui: &mut egui::Ui, color: Color32) -> egui::Response {
    let size = 13.0 * text_scale(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_window_glyph(ui.painter(), rect, color);
    }
    response
}

/// Paint the window glyph of [`window_glyph`] centred in `rect` (a square).
pub fn paint_window_glyph(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    // After Lucide's `app-window` (ISC licence): a rounded window outline
    // with its title bar ruled off, drawn on a 24-unit grid.
    let size = rect.width().min(rect.height());
    let k = size / 24.0;
    let origin = rect.center() - egui::vec2(12.0, 12.0) * k;
    let at = |x: f32, y: f32| origin + egui::vec2(x, y) * k;
    let stroke = egui::Stroke::new((1.9 * k).max(1.1), color);
    let frame = egui::Rect::from_min_max(at(2.0, 4.0), at(22.0, 20.0));
    painter.rect_stroke(frame, 2.5 * k, stroke, egui::StrokeKind::Middle);
    painter.line_segment([at(2.0, 9.0), at(22.0, 9.0)], stroke);
}

/// A small dashboard glyph (an outlined square split into a wide top panel
/// and two panels below, after the open-licensed Lucide `layout-dashboard`
/// idea, drawn with shapes), at the text size, in `color`. Marks dashboards
/// in the sidebar, their tabs and toolbars, always beside the dashboard's
/// name, so it never carries meaning alone.
pub fn dashboard_glyph(ui: &mut egui::Ui, color: Color32) -> egui::Response {
    let size = 13.0 * text_scale(ui);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        paint_dashboard_glyph(ui.painter(), rect, color);
    }
    response
}

/// Paint the glyph of [`dashboard_glyph`] centred in `rect` (a square).
pub fn paint_dashboard_glyph(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let size = rect.width().min(rect.height()) * 0.86;
    let r = egui::Rect::from_center_size(rect.center(), egui::vec2(size, size));
    let stroke = egui::Stroke::new(1.2_f32, color);
    let gap = (size * 0.14).max(1.5);
    let top = egui::Rect::from_min_max(r.min, egui::pos2(r.right(), r.top() + size * 0.38));
    let left = egui::Rect::from_min_max(
        egui::pos2(r.left(), top.bottom() + gap),
        egui::pos2(r.center().x - gap / 2.0, r.bottom()),
    );
    let right = egui::Rect::from_min_max(egui::pos2(r.center().x + gap / 2.0, top.bottom() + gap), r.max);
    for panel in [top, left, right] {
        painter.rect_stroke(panel, 1.5, stroke, egui::StrokeKind::Inside);
    }
}

/// Font size of example text for `scale`, independent of the current setting.
pub fn example_text_size(scale: f32) -> f32 {
    standard_body_size() * scale
}

#[cfg(test)]
mod font_tests {
    use super::*;

    /// The iPad's window style keeps the touch layout's wider scroll bars.
    #[test]
    fn touch_window_style_keeps_wide_scroll_bars() {
        let ctx = egui::Context::default();
        window_style(&ctx, true);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            assert_eq!(ctx.style_of(theme).spacing.scroll.bar_width, 12.0);
        }
        window_style(&ctx, false);
        assert_eq!(ctx.style_of(egui::Theme::Light).spacing.scroll.bar_width, 8.0);
    }

    /// Every character in the interface's text appears in one of the fonts.
    #[test]
    fn fonts_load_and_cover_interface_symbols() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts(|f| {
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                    let id = egui::FontId::new(13.0, family.clone());
                    for c in "X̄ λ̂ σ χ² R² ≤ ≥ ± × − … √ ∞ ∈ ⋯ ▸ ▾ ◌ ᵀ ↺ λ μ θ ₁₀ ⁻¹ → ✔ ■".chars()
                    {
                        assert!(f.has_glyph(&id, c), "{family:?} lacks {c:?}");
                    }
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plot_palettes_carry_the_design_tokens() {
        let (l, d) = (PlotPalette::light(), PlotPalette::dark());
        assert!(!l.dark && d.dark);
        assert_eq!((l.plot_bg, d.plot_bg), (rgb(0xF7_F7FA), rgb(0x2A_2B30)));
        assert_eq!((l.point, d.point), (rgb(0x02_84C7), rgb(0x38_BDF8)));
        assert_eq!((l.fit_line, d.fit_line), (rgb(0xE1_1D48), rgb(0xFF_4566)));
        assert_eq!((l.axis_label, d.axis_label), (rgb(0x1E_293B), rgb(0xE5_E7EB)));
        // Faint colors are premultiplied as CSS composites them.
        assert_eq!(d.grid_major.to_array(), [13, 13, 13, 13]);
        assert_eq!(l.grid_major.a(), 15);
        assert!(d.grid_vertical.a() < d.grid_major.a());
        assert_eq!(l.point_glow, Color32::TRANSPARENT);
        assert_eq!(d.point_glow.a(), 64);
    }

    #[test]
    fn strong_text_reads_in_menus() {
        for (dark, c) in [(false, Chrome::light()), (true, Chrome::dark())] {
            let visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
            let page = egui::Style { visuals, ..Default::default() };
            let menu = menu_style(&page);
            assert_eq!(menu.visuals.strong_text_color(), c.text, "dark: {dark}");
            assert_eq!(menu.visuals.widgets.hovered.fg_stroke.color, c.on_accent, "highlighted rows keep white text");
        }
    }

    #[test]
    fn hovered_controls_keep_a_visible_edge() {
        let ctx = egui::Context::default();
        apply_design_style(&ctx);
        for (theme, c) in [(egui::Theme::Light, Chrome::light()), (egui::Theme::Dark, Chrome::dark())] {
            let hovered = ctx.style_of(theme).visuals.widgets.hovered.bg_stroke.color;
            assert_ne!(hovered, c.control, "{theme:?}: the edge differs from the control's fill");
            assert_ne!(hovered, c.content, "{theme:?}: and from the page");
            assert_ne!(hovered, c.control_edge, "{theme:?}: and firms up from the resting edge");
        }
        let light = ctx.style_of(egui::Theme::Light).visuals.widgets.hovered.bg_stroke.color;
        assert!(light.r() < Chrome::light().control_edge.r(), "darker on the light page");
    }
}
