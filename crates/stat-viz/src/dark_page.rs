//! A graph drawn for a dark screen: the same figure as the saved one, on a
//! dark page. The page, its ink and its rules swap for dark counterparts and
//! the data's fixed colors map as they do on the desktop's dark canvas
//! ([`crate::palette::for_dark`]). Files keep their white page.

use crate::bitmap::Bitmap;
use crate::export::{BACKING_WHITE, COVER_WHITE, Canvas, FRAME, GRID, GRID_MINOR, HAlign, INK, MUTED};
use crate::layer::Rgba;

/// The dark page.
pub const DARK_PAGE: Rgba = Rgba::rgb(28, 28, 30);

/// `c` as drawn on [`DARK_PAGE`].
fn on_dark(c: Rgba) -> Rgba {
    const PAGE: [(Rgba, Rgba); 7] = [
        (INK, Rgba::rgb(229, 231, 235)),
        (MUTED, Rgba::rgb(156, 163, 175)),
        (FRAME, Rgba::rgb(107, 114, 128)),
        (GRID, Rgba::rgb(58, 58, 64)),
        (GRID_MINOR, Rgba::rgb(44, 44, 49)),
        // White that covers what lies behind it covers it in the page's color.
        (COVER_WHITE, Rgba([28, 28, 30, 254])),
        (BACKING_WHITE, Rgba([28, 28, 30, 235])),
    ];
    PAGE.iter().find(|(light, _)| *light == c).map_or_else(|| crate::palette::for_dark(c), |(_, dark)| *dark)
}

/// A canvas that draws on `inner` in the dark colors.
pub(crate) struct DarkCanvas {
    inner: Box<dyn Canvas>,
}

impl DarkCanvas {
    /// `inner`, a blank page of `width` × `height` points, painted dark.
    pub(crate) fn new(mut inner: Box<dyn Canvas>, width: f64, height: f64) -> Self {
        // Past the edges: a page's last pixels may be parts of a point.
        let (r, b) = (width + 2.0, height + 2.0);
        inner.fill(&[[-2.0, -2.0], [r, -2.0], [r, b], [-2.0, b]], DARK_PAGE);
        Self { inner }
    }
}

impl Canvas for DarkCanvas {
    fn polyline(&mut self, pts: &[[f64; 2]], color: Rgba, width: f64, dash: &[f64], closed: bool) {
        self.inner.polyline(pts, on_dark(color), width, dash, closed);
    }

    fn fill(&mut self, pts: &[[f64; 2]], color: Rgba) {
        self.inner.fill(pts, on_dark(color));
    }

    fn fill_rings(&mut self, rings: &[Vec<[f64; 2]>], color: Rgba) {
        self.inner.fill_rings(rings, on_dark(color));
    }

    fn text(&mut self, at: [f64; 2], text: &str, size: f64, color: Rgba, align: HAlign, bold: bool) {
        self.inner.text(at, text, size, on_dark(color), align, bold);
    }

    fn vertical_text(&mut self, at: [f64; 2], text: &str, size: f64, color: Rgba, align: HAlign) {
        self.inner.vertical_text(at, text, size, on_dark(color), align);
    }

    fn slanted_text(&mut self, at: [f64; 2], text: &str, size: f64, color: Rgba, align: HAlign) {
        self.inner.slanted_text(at, text, size, on_dark(color), align);
    }

    fn clip_begin(&mut self, rect: [f64; 4]) {
        self.inner.clip_begin(rect);
    }

    fn clip_end(&mut self) {
        self.inner.clip_end();
    }

    fn image(&mut self, rect: [f64; 4], bitmap: &Bitmap) {
        self.inner.image(rect, bitmap);
    }

    fn finish(self: Box<Self>, width: f64, height: f64) -> Vec<u8> {
        self.inner.finish(width, height)
    }

    fn measure(&self, text: &str, size: f64) -> f64 {
        self.inner.measure(text, size)
    }

    fn clear_page(&self) -> bool {
        self.inner.clear_page()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette;

    #[test]
    fn page_ink_and_data_colors_have_dark_counterparts() {
        // Contrast ratio by WCAG 2: body text at least 7:1, tick labels 4.5:1.
        let luminance = |c: Rgba| {
            let f = |v: u8| {
                let v = f64::from(v) / 255.0;
                if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * f(c.0[0]) + 0.7152 * f(c.0[1]) + 0.0722 * f(c.0[2])
        };
        let contrast = |c: Rgba| (luminance(on_dark(c)) + 0.05) / (luminance(DARK_PAGE) + 0.05);
        assert!(contrast(INK) >= 7.0);
        assert!(contrast(MUTED) >= 4.5);
        assert!(contrast(palette::LABEL) >= 7.0);
        assert_eq!(on_dark(palette::FIT), palette::for_dark(palette::FIT));
        // A color the user chose is kept.
        assert_eq!(on_dark(Rgba::rgb(12, 200, 90)), Rgba::rgb(12, 200, 90));
    }
}
