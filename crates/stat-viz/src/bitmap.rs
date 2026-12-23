//! Bitmaps inside figures: an image plot's picture is a grid of coloured
//! cells, placed in a page rectangle and drawn cell for cell (no smoothing).
//! The figure writers embed it in their own way — PNG data in SVG, an image
//! XObject in PDF, an inline `image` in EPS — so these are the encodings they
//! share: PNG files, Base64 (SVG data URIs, figure drawings), ASCII85 (PDF and
//! PostScript streams) and zlib-compressed bytes (PDF `FlateDecode`).

/// A picture of `width` × `height` cells as straight (not premultiplied)
/// RGBA bytes, row by row from the top.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bitmap {
    /// Cells across.
    pub width: u32,
    /// Cells down.
    pub height: u32,
    /// `4 × width × height` bytes: red, green, blue, alpha of each cell.
    pub rgba: Vec<u8>,
}

impl Bitmap {
    /// Whether the bitmap has cells and as many bytes as they need.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.width > 0 && self.height > 0 && self.rgba.len() == 4 * self.width as usize * self.height as usize
    }

    /// Whether any cell is not fully opaque.
    #[must_use]
    pub fn has_alpha(&self) -> bool {
        self.rgba.chunks_exact(4).any(|p| p[3] != 255)
    }

    /// The bitmap shrunk, if need be, so that neither side exceeds
    /// `max_side` cells (a graphics card's largest texture side, say): each
    /// new cell is the average of the block of cells it covers, the colours
    /// weighted by their opacity so that transparent cells do not darken
    /// their neighbours. A bitmap that already fits is returned unchanged,
    /// as is any bitmap when `max_side` is 0.
    #[must_use]
    pub fn fit_within(self, max_side: u32) -> Self {
        if max_side == 0 || !self.is_valid() || (self.width <= max_side && self.height <= max_side) {
            return self;
        }
        let (w, h) = (self.width.min(max_side), self.height.min(max_side));
        let (sw, sh) = (self.width as usize, self.height as usize);
        // Source cells [edge(i), edge(i + 1)) fall into new cell i.
        let edge = |i: u32, new: u32, old: usize| (i as usize * old) / new as usize;
        let mut rgba = Vec::with_capacity(4 * w as usize * h as usize);
        for y in 0..h {
            let (y0, y1) = (edge(y, h, sh), edge(y + 1, h, sh).max(edge(y, h, sh) + 1));
            for x in 0..w {
                let (x0, x1) = (edge(x, w, sw), edge(x + 1, w, sw).max(edge(x, w, sw) + 1));
                let (mut sum, mut alpha) = ([0_u64; 3], 0_u64);
                for yy in y0..y1 {
                    for cell in self.rgba[4 * (yy * sw + x0)..4 * (yy * sw + x1)].chunks_exact(4) {
                        let a = u64::from(cell[3]);
                        for (s, c) in sum.iter_mut().zip(cell) {
                            *s += a * u64::from(*c);
                        }
                        alpha += a;
                    }
                }
                let cells = ((y1 - y0) * (x1 - x0)) as u64;
                for s in sum {
                    rgba.push((s + alpha / 2).checked_div(alpha).unwrap_or(0) as u8);
                }
                rgba.push(((alpha + cells / 2) / cells) as u8);
            }
        }
        Self { width: w, height: h, rgba }
    }

    /// The bitmap as a PNG file (8-bit RGBA).
    #[must_use]
    pub fn to_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("PNG header into memory");
            writer.write_image_data(&self.rgba).expect("PNG data into memory");
        }
        out
    }
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `bytes` in Base64 (RFC 4648, with `=` padding, no line breaks).
#[must_use]
pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], chunk.get(1).copied().unwrap_or(0), chunk.get(2).copied().unwrap_or(0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for k in 0..4 {
            if k <= chunk.len() {
                out.push(BASE64[((n >> (18 - 6 * k)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The bytes of Base64 text written by [`base64_encode`]; `None` when the
/// text is not Base64.
#[must_use]
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=');
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = BASE64.iter().position(|&b| b == c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// `bytes` in ASCII85 (the PostScript and PDF `ASCII85Decode` form): groups
/// of four bytes as five characters `!`–`u`, an all-zero group as `z`, lines
/// of at most 75 characters, ending with `~>`.
#[must_use]
pub fn ascii85_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 5 / 4 + bytes.len() / 60 + 4);
    let mut line = 0;
    let mut push = |out: &mut String, c: char| {
        out.push(c);
        line += 1;
        if line == 75 {
            out.push('\n');
            line = 0;
        }
    };
    for chunk in bytes.chunks(4) {
        let mut b = [0u8; 4];
        b[..chunk.len()].copy_from_slice(chunk);
        let mut n = u32::from_be_bytes(b);
        if chunk.len() == 4 && n == 0 {
            push(&mut out, 'z');
            continue;
        }
        let mut digits = [0u8; 5];
        for d in digits.iter_mut().rev() {
            *d = (n % 85) as u8;
            n /= 85;
        }
        for &d in &digits[..chunk.len() + 1] {
            push(&mut out, char::from(b'!' + d));
        }
    }
    out.push_str("~>");
    out
}

/// `bytes` compressed in the zlib format (what PDF's `FlateDecode` reads).
#[must_use]
pub fn zlib_compress(bytes: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(bytes, 6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid taller than a texture may be is averaged down to fit: sizes,
    /// block averages, and transparent cells that do not darken the colour.
    #[test]
    fn fit_within_averages_blocks() {
        // 2 × 6: the rows are grey levels 0, 20, …, 100, opaque.
        let rgba: Vec<u8> = (0..6_u8).flat_map(|r| [[20 * r, 20 * r, 20 * r, 255]; 2]).flatten().collect();
        let b = Bitmap { width: 2, height: 6, rgba };
        assert_eq!(b.clone().fit_within(6), b);
        assert_eq!(b.clone().fit_within(0), b);
        let small = b.fit_within(3);
        assert_eq!((small.width, small.height), (2, 3));
        assert!(small.is_valid());
        assert_eq!(small.rgba.chunks_exact(4).map(|c| c[0]).collect::<Vec<_>>(), [10, 10, 50, 50, 90, 90]);
        assert!(!small.has_alpha());
        // A selected cell beside three clear ones keeps its colour at a quarter of the opacity.
        let mut rgba = vec![0_u8; 16];
        rgba[..4].copy_from_slice(&[200, 100, 50, 140]);
        let sel = Bitmap { width: 1, height: 4, rgba }.fit_within(1);
        assert_eq!(sel.rgba, [200, 100, 50, 35]);
        // A tall table: 72 × 9,987 cells within a 2,048 limit.
        let tall = Bitmap { width: 72, height: 9987, rgba: vec![255; 4 * 72 * 9987] }.fit_within(2048);
        assert_eq!((tall.width, tall.height), (72, 2048));
        assert!(tall.rgba.iter().all(|&v| v == 255));
    }

    #[test]
    fn base64_round_trips_and_matches_the_rfc_examples() {
        // RFC 4648 §10 test vectors.
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(plain.as_bytes()), coded);
            assert_eq!(base64_decode(coded).unwrap(), plain.as_bytes());
        }
        let bytes: Vec<u8> = (0..=255).collect();
        assert_eq!(base64_decode(&base64_encode(&bytes)).unwrap(), bytes);
        assert!(base64_decode("ab$d").is_none());
    }

    /// Decode ASCII85 as a PostScript interpreter would.
    fn ascii85_decode(text: &str) -> Vec<u8> {
        let body = text.trim_end_matches("~>");
        let mut out = Vec::new();
        let mut group: Vec<u32> = Vec::new();
        for c in body.chars().filter(|c| !c.is_whitespace()) {
            if c == 'z' {
                out.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            group.push(c as u32 - 33);
            if group.len() == 5 {
                let n = group.iter().fold(0u32, |a, &d| a * 85 + d);
                out.extend_from_slice(&n.to_be_bytes());
                group.clear();
            }
        }
        if !group.is_empty() {
            let k = group.len();
            group.resize(5, 84);
            let n = group.iter().fold(0u32, |a, &d| a * 85 + d);
            out.extend_from_slice(&n.to_be_bytes()[..k - 1]);
        }
        out
    }

    #[test]
    fn ascii85_round_trips_with_zero_groups_and_short_ends() {
        // The classic example from the PostScript Language Reference.
        assert_eq!(ascii85_encode(b"Man "), "9jqo^~>");
        for n in [0usize, 1, 2, 3, 4, 5, 7, 8, 200] {
            let bytes: Vec<u8> = (0..n).map(|i| if i % 9 < 4 { 0 } else { (i * 37) as u8 }).collect();
            let coded = ascii85_encode(&bytes);
            assert!(coded.lines().all(|l| l.len() <= 75), "{coded}");
            assert_eq!(ascii85_decode(&coded), bytes, "{n} bytes");
        }
    }

    #[test]
    fn zlib_output_inflates_back() {
        let bytes: Vec<u8> = (0..5000).map(|i| (i % 251) as u8).collect();
        let packed = zlib_compress(&bytes);
        assert_eq!(packed[0], 0x78, "zlib header");
        assert_eq!(miniz_oxide::inflate::decompress_to_vec_zlib(&packed).unwrap(), bytes);
    }

    #[test]
    fn bitmaps_know_their_size_and_alpha() {
        let b = Bitmap { width: 2, height: 1, rgba: vec![1, 2, 3, 255, 4, 5, 6, 255] };
        assert!(b.is_valid() && !b.has_alpha());
        let png = b.to_png();
        assert_eq!(&png[1..4], b"PNG");
        let clear = Bitmap { rgba: vec![1, 2, 3, 0, 4, 5, 6, 255], ..b.clone() };
        assert!(clear.has_alpha());
        assert!(!Bitmap { width: 3, ..b }.is_valid());
    }
}
