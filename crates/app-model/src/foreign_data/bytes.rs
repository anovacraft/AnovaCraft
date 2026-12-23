//! A bounds-checked cursor over a file's bytes, shared by the binary readers.

use super::ForeignError;

/// Byte order of multi-byte numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Order {
    /// Most significant byte first.
    Big,
    /// Least significant byte first.
    Little,
}

/// A position in a byte slice; every read checks that the bytes exist.
pub(crate) struct Cursor<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) pos: usize,
    pub(crate) order: Order,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(bytes: &'a [u8], order: Order) -> Self {
        Self { bytes, pos: 0, order }
    }

    /// The next `n` bytes.
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], ForeignError> {
        let end =
            self.pos.checked_add(n).filter(|&e| e <= self.bytes.len()).ok_or_else(|| {
                ForeignError(format!("the file ends early (wanted {n} bytes at offset {})", self.pos))
            })?;
        let s = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    pub(crate) fn skip(&mut self, n: usize) -> Result<(), ForeignError> {
        self.take(n).map(|_| ())
    }

    pub(crate) fn seek(&mut self, pos: usize) -> Result<(), ForeignError> {
        if pos > self.bytes.len() {
            return Err(ForeignError(format!("offset {pos} is past the end of the file")));
        }
        self.pos = pos;
        Ok(())
    }

    /// Expect the literal `tag` next.
    pub(crate) fn expect(&mut self, tag: &str) -> Result<(), ForeignError> {
        let got = self.take(tag.len())?;
        if got == tag.as_bytes() {
            Ok(())
        } else {
            Err(ForeignError(format!(
                "expected {tag:?} at offset {}, found {:?}",
                self.pos - tag.len(),
                String::from_utf8_lossy(got)
            )))
        }
    }

    pub(crate) fn u8(&mut self) -> Result<u8, ForeignError> {
        Ok(self.take(1)?[0])
    }

    /// An unsigned integer of `n` bytes (1–8) in the cursor's byte order.
    pub(crate) fn uint(&mut self, n: usize) -> Result<u64, ForeignError> {
        let b = self.take(n)?;
        Ok(uint(b, self.order))
    }

    pub(crate) fn u16(&mut self) -> Result<u16, ForeignError> {
        self.uint(2).map(|v| v as u16)
    }

    pub(crate) fn u32(&mut self) -> Result<u32, ForeignError> {
        self.uint(4).map(|v| v as u32)
    }

    pub(crate) fn u64(&mut self) -> Result<u64, ForeignError> {
        self.uint(8)
    }
}

/// An unsigned integer from up to eight bytes in `order`.
pub(crate) fn uint(b: &[u8], order: Order) -> u64 {
    match order {
        Order::Big => b.iter().fold(0u64, |acc, &x| (acc << 8) | u64::from(x)),
        Order::Little => b.iter().rev().fold(0u64, |acc, &x| (acc << 8) | u64::from(x)),
    }
}

/// Text from a fixed-width field: up to the first NUL byte, decoded as UTF-8
/// when `utf8`, else as Windows-1252.
pub(crate) fn fixed_text(b: &[u8], utf8: bool) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    decode(&b[..end], utf8)
}

/// Bytes decoded as UTF-8 (invalid sequences replaced) or Windows-1252.
pub(crate) fn decode(b: &[u8], utf8: bool) -> String {
    if utf8 {
        String::from_utf8_lossy(b).into_owned()
    } else {
        match std::str::from_utf8(b) {
            Ok(s) if b.is_ascii() => s.to_owned(),
            _ => b.iter().map(|&c| crate::files::windows_1252(c)).collect(),
        }
    }
}
