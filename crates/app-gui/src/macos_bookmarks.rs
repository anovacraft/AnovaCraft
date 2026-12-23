//! macOS, App Store build: keep access to the folders AI agents may use.
//!
//! In the App Sandbox a folder the person picks in the system's picker is
//! open to the app until it quits. To keep it open in later runs the app
//! saves a security-scoped bookmark of it (the
//! `com.apple.security.files.bookmarks.app-scope` entitlement) in
//! `agent-folder-bookmarks.tsv` beside the settings, and resolves those
//! bookmarks at launch. Outside the sandbox both calls do nothing.
//!
//! # Safety
//! One of the few modules that use `unsafe` (with `macos_open`,
//! `ios_scene` and `ios_documents`): Objective-C messages to `NSString`,
//! `NSURL` and `NSData` through `objc2`, with the argument and return types
//! of their public headers. Every object is a retained local; byte buffers
//! are copied out before the `NSData` that holds them is released.
#![allow(unsafe_code)]

use std::ffi::{CString, c_void};
use std::path::{Path, PathBuf};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};

/// `NSURLBookmarkCreationWithSecurityScope`.
const CREATE_WITH_SECURITY_SCOPE: usize = 1 << 11;
/// `NSURLBookmarkResolutionWithSecurityScope`.
const RESOLVE_WITH_SECURITY_SCOPE: usize = 1 << 10;
/// How many folders keep a bookmark.
const LIMIT: usize = 100;

/// `true` in the App Sandbox.
fn sandboxed() -> bool {
    std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some()
}

fn bookmarks_file() -> Option<PathBuf> {
    Some(app_model::settings::settings_path()?.parent()?.join("agent-folder-bookmarks.tsv"))
}

/// A file URL for `path`.
fn file_url(path: &Path) -> Option<Retained<AnyObject>> {
    let text = CString::new(path.to_str()?).ok()?;
    // SAFETY: `+[NSString stringWithUTF8String:]` reads a NUL-terminated
    // UTF-8 string and returns a new string or nil; `+[NSURL
    // fileURLWithPath:]` takes a non-nil NSString and returns an NSURL.
    unsafe {
        let string: Option<Retained<AnyObject>> = msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()];
        let string = string?;
        msg_send![class!(NSURL), fileURLWithPath: &*string]
    }
}

/// Save a bookmark of `folder`, which the person has just picked, so later
/// runs can open it again.
pub fn remember_folder(folder: &Path) {
    if !sandboxed() {
        return;
    }
    let Some(url) = file_url(folder) else { return };
    // SAFETY: `-[NSURL bookmarkDataWithOptions:includingResourceValuesForKeys:relativeToURL:error:]`
    // takes options (NSUInteger), an array (nil), a URL (nil) and an error
    // out-pointer (null), and returns NSData or nil; `-[NSData length]` and
    // `-[NSData bytes]` give its size and contents, copied before it goes.
    let bytes: Option<Vec<u8>> = unsafe {
        let none: *const AnyObject = std::ptr::null();
        let data: Option<Retained<AnyObject>> = msg_send![
            &*url,
            bookmarkDataWithOptions: CREATE_WITH_SECURITY_SCOPE,
            includingResourceValuesForKeys: none,
            relativeToURL: none,
            error: std::ptr::null_mut::<*mut AnyObject>()
        ];
        data.map(|data| {
            let length: usize = msg_send![&*data, length];
            let bytes: *const c_void = msg_send![&*data, bytes];
            if bytes.is_null() { Vec::new() } else { std::slice::from_raw_parts(bytes.cast::<u8>(), length).to_vec() }
        })
    };
    let (Some(bytes), Some(file)) = (bytes.filter(|b| !b.is_empty()), bookmarks_file()) else { return };
    use crate::app::session;
    let old = std::fs::read_to_string(&file).map(|t| session::parse_bookmarks(&t)).unwrap_or_default();
    let marks = session::with_bookmark(old, folder, bytes, LIMIT);
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = app_model::safe_write::write_file(&file, session::format_bookmarks(&marks));
}

/// Open again, through their bookmarks, those of `folders` saved in earlier
/// runs, for as long as the app runs.
pub fn restore_folders(folders: &[PathBuf]) {
    if !sandboxed() {
        return;
    }
    let Some(file) = bookmarks_file() else { return };
    let marks = std::fs::read_to_string(&file).map(|t| crate::app::session::parse_bookmarks(&t)).unwrap_or_default();
    for (path, bytes) in &marks {
        if !folders.contains(path) {
            continue;
        }
        // SAFETY: `+[NSData dataWithBytes:length:]` copies `length` bytes;
        // `+[NSURL URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:]`
        // takes NSData, options (NSUInteger), a URL (nil), a BOOL
        // out-pointer and an error out-pointer (null), and returns NSURL or
        // nil; `-[NSURL startAccessingSecurityScopedResource]` returns BOOL.
        // The access is kept until the app quits (never stopped).
        unsafe {
            let data: Option<Retained<AnyObject>> =
                msg_send![class!(NSData), dataWithBytes: bytes.as_ptr().cast::<c_void>(), length: bytes.len()];
            let Some(data) = data else { continue };
            let none: *const AnyObject = std::ptr::null();
            let mut stale = Bool::NO;
            let url: Option<Retained<AnyObject>> = msg_send![
                class!(NSURL),
                URLByResolvingBookmarkData: &*data,
                options: RESOLVE_WITH_SECURITY_SCOPE,
                relativeToURL: none,
                bookmarkDataIsStale: &mut stale,
                error: std::ptr::null_mut::<*mut AnyObject>()
            ];
            if let Some(url) = url {
                let _: Bool = msg_send![&*url, startAccessingSecurityScopedResource];
                // Kept open for the rest of the run.
                std::mem::forget(url);
            }
        }
    }
}
