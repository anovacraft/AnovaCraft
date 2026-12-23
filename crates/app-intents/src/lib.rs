//! # app-intents
//!
//! The static library (`libapp_intents.a`) the iPad and Mac App Store app
//! targets link. Their executable is Swift (`apple/AnovaCraftIntents`): its
//! `main.swift` hands over to [`anovacraft_main`], which runs the whole
//! application, and its Shortcuts actions (App Intents, in the same
//! executable) call the C functions of [`app_agent::ffi`] through
//! `AnovaCraftAgent.h`. One executable carries the analysis engine once,
//! where a separate App Intents extension would carry a second copy.
//! Built by `scripts/build-intents-lib.sh` from an Xcode build phase, with
//! the `app` feature.

pub use app_agent::ffi::{
    anovacraft_agent_call, anovacraft_agent_free, anovacraft_agent_open, anovacraft_agent_set_folders,
    anovacraft_phone_call,
};

/// Run AnovaCraft: what the Swift `main` of the Apple app targets calls,
/// once, on the main thread. Reads the program's arguments itself and
/// returns the exit status (on iPadOS it does not return: UIKit ends the
/// process).
#[cfg(feature = "app")]
#[unsafe(no_mangle)]
#[allow(unsafe_code)] // the C entry point the Swift code calls; takes and shares nothing
pub extern "C" fn anovacraft_main() -> i32 {
    match app_gui::run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("AnovaCraft: {e}");
            1
        }
    }
}

/// Bytes the app carries, as [`anovacraft_bundled_document`] returns them:
/// `data` points at `len` bytes that live as long as the program (null and
/// 0 when there is no such document). Never freed.
#[cfg(feature = "app")]
#[repr(C)]
pub struct AnovacraftBytes {
    /// The first byte.
    pub data: *const u8,
    /// How many bytes.
    pub len: usize,
}

/// A document built into the app, for the iPhone app's Help screen: 0 the
/// Quick Guide, 1 the Reference Manual, 2 the Validation Study (PDFs), 3
/// the open-source licence notices (UTF-8 text), 4 the iPhone Quick Guide,
/// 5 the iPhone Reference Manual (PDFs). The bytes are static, so
/// the iPhone app needs no second copy of the books.
#[cfg(feature = "app")]
#[unsafe(no_mangle)]
#[allow(unsafe_code)] // a C entry point; it reads no pointer and hands out static bytes only
pub extern "C" fn anovacraft_bundled_document(which: u32) -> AnovacraftBytes {
    match app_gui::bundled_document(which) {
        Some(bytes) => AnovacraftBytes { data: bytes.as_ptr(), len: bytes.len() },
        None => AnovacraftBytes { data: std::ptr::null(), len: 0 },
    }
}

#[cfg(test)]
mod tests {
    /// The header declares exactly the functions the library exports.
    #[test]
    fn header_matches_the_exports() {
        let header = include_str!("../../../apple/AnovaCraftIntents/AnovaCraftAgent.h");
        for name in [
            "anovacraft_main",
            "anovacraft_agent_call",
            "anovacraft_agent_open",
            "anovacraft_agent_set_folders",
            "anovacraft_agent_free",
            "anovacraft_phone_call",
            "anovacraft_bundled_document",
        ] {
            assert!(header.contains(&format!("{name}(")), "{name} missing from the header");
        }
        // Declarations are the lines that do not start with a comment.
        let declared = header
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && l.contains("anovacraft_") && l.contains('('))
            .count();
        assert_eq!(declared, 7, "the header declares other functions");
    }
}
