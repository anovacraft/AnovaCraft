//! iPadOS: the system's document picker and PDF preview.
//!
//! * **Open** (File ▸ Open and the import items) shows the document picker
//!   (`UIDocumentPickerViewController`), which reaches On My iPad, iCloud
//!   Drive and other apps' storage. Files are opened where they are: the app
//!   asks for access to each one (`startAccessingSecurityScopedResource`) and
//!   keeps it until it quits, so Save writes back to the same file. The
//!   picker answers after the menu command has returned, so the picked files
//!   wait here until the app's next frame takes them ([`frame`]), with the
//!   project they were to be added to, if any.
//! * **One file for a command** (Open script, a template, a graph pipeline,
//!   a database file): the picker is shown under the command's title and
//!   its answer is kept under that title ([`pick_one`]); the command, or the
//!   button that asked, runs again when [`answer_waiting`] says so and then
//!   takes the answer ([`take_answer`]).
//! * **Export** (data, reports, plots and other files saved under a
//!   suggested name): the file is written to the app's own folder (On My
//!   iPad ▸ AnovaCraft, see [`crate::ios_shims`]) and then the picker's
//!   export form offers to put a copy anywhere else; cancelling keeps just
//!   the one in the app's folder.
//! * **Manuals:** shown in the system's document preview
//!   (`UIDocumentInteractionController`), with search and sharing.
//!
//! # Safety
//! The `unsafe` here is Objective-C messaging through `objc2` with the
//! argument and return types UIKit and Foundation declare for each message
//! (named beside each call). Every object kept is retained, delegates are
//! kept alive here because UIKit holds them weakly, and all of it runs on the
//! main thread, where the app's frames run and UIKit calls delegates.
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{ClassType, DeclaredClass, class, declare_class, msg_send, msg_send_id, mutability};
use objc2_foundation::{MainThreadMarker, NSArray, NSString, NSURL};
use objc2_ui_kit::UIViewController;

thread_local! {
    /// Files picked to open, waiting for the next frame.
    static PICKED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    /// The project the picked files are to be added to (File ▸ Add to this
    /// project ▸ Data file…), else `None` for a project of their own.
    static INTO: RefCell<Option<u64>> = const { RefCell::new(None) };
    /// The title of the command waiting for one file, while its picker shows.
    static ASKING: RefCell<Option<String>> = const { RefCell::new(None) };
    /// The file picked for each command that asked for one.
    static ANSWERS: RefCell<Vec<(String, PathBuf)>> = const { RefCell::new(Vec::new()) };
    /// Files just written whose export form should be shown, in order.
    static EXPORTS: RefCell<Vec<(PathBuf, std::time::Instant)>> = const { RefCell::new(Vec::new()) };
    /// The picker on screen is an export form: UIKit reports where the copy
    /// went through the same delegate method as a pick, which must not
    /// open it.
    static EXPORTING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The delegate of the picker and preview on screen (UIKit keeps
    /// delegates weakly), and the preview controller itself.
    static DELEGATE: RefCell<Option<Retained<Delegate>>> = const { RefCell::new(None) };
    static PREVIEW: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// Files opened outside the app's folder, whose access is kept.
    static ACCESSED: RefCell<Vec<Retained<NSURL>>> = const { RefCell::new(Vec::new()) };
}

declare_class!(
    /// Receives the document picker's answer and supplies the preview's
    /// presenting view controller.
    struct Delegate;

    // SAFETY: NSObject has no subclassing requirements; UIKit calls these
    // delegates on the main thread only; there is no Drop.
    unsafe impl ClassType for Delegate {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "AnovaCraftDocumentsDelegate";
    }

    impl DeclaredClass for Delegate {}

    // SAFETY: each method has the argument and return types of the
    // UIDocumentPickerDelegate / UIDocumentInteractionControllerDelegate
    // method of that name (objects, an array of URLs, a view controller).
    unsafe impl Delegate {
        #[method(documentPicker:didPickDocumentsAtURLs:)]
        fn did_pick(&self, _picker: &AnyObject, urls: &NSArray<NSURL>) {
            if EXPORTING.with(|e| e.replace(false)) {
                return;
            }
            let picked: Vec<PathBuf> = urls.iter().filter_map(accessed_path).collect();
            match ASKING.with(|a| a.borrow_mut().take()) {
                Some(title) => {
                    if let Some(first) = picked.into_iter().next() {
                        ANSWERS.with(|a| a.borrow_mut().push((title, first)));
                    }
                }
                None => PICKED.with(|p| p.borrow_mut().extend(picked)),
            }
        }

        #[method(documentPickerWasCancelled:)]
        fn cancelled(&self, _picker: &AnyObject) {
            ASKING.with(|a| *a.borrow_mut() = None);
            // A cancelled "add to this project" pick leaves no project for
            // the next file opened from the Files app.
            INTO.with(|i| *i.borrow_mut() = None);
            EXPORTING.with(|e| e.set(false));
        }

        #[method_id(documentInteractionControllerViewControllerForPreview:)]
        fn preview_parent(&self, _controller: &AnyObject) -> Option<Retained<UIViewController>> {
            top_view_controller()
        }
    }
);

impl std::fmt::Debug for Delegate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Delegate")
    }
}

/// A new delegate, kept alive until the next one replaces it.
fn delegate() -> Retained<Delegate> {
    let mtm = MainThreadMarker::new().expect("the app's frames run on the main thread");
    // SAFETY: `-[NSObject init]` on a freshly allocated instance.
    let delegate: Retained<Delegate> = unsafe { msg_send_id![mtm.alloc::<Delegate>(), init] };
    DELEGATE.with(|d| *d.borrow_mut() = Some(delegate.clone()));
    delegate
}

/// The view controller to present from: the window's root controller, or
/// whatever it is already presenting.
fn top_view_controller() -> Option<Retained<UIViewController>> {
    let window = crate::ios_scene::window()?;
    // SAFETY: `-[UIWindow rootViewController]` returns a UIViewController or nil.
    let root: Option<Retained<UIViewController>> = unsafe { msg_send_id![&window, rootViewController] };
    let mut top = root?;
    // SAFETY: `-[UIViewController presentedViewController]` likewise.
    while let Some(next) = unsafe { top.presentedViewController() } {
        top = next;
    }
    Some(top)
}

/// Present `controller` (a UIViewController) over the app.
fn present(controller: &AnyObject) -> bool {
    let Some(top) = top_view_controller() else { return false };
    // SAFETY: `controller` is a UIViewController (a picker), so viewing it as
    // one is sound; presenting with no completion block is allowed.
    unsafe {
        let controller = &*(controller as *const AnyObject).cast::<UIViewController>();
        top.presentViewController_animated_completion(controller, true, None);
    }
    true
}

/// A file URL for `path`.
fn file_url(path: &Path) -> Retained<NSURL> {
    // SAFETY: `+[NSURL fileURLWithPath:]` takes a string and returns a URL.
    unsafe { NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy())) }
}

/// Show the document picker for files to open, to be added to project
/// `into` (or a project of their own); they arrive through [`frame`]. False
/// when there is no window to show it over.
pub fn pick_files_to_open(into: Option<u64>) -> bool {
    INTO.with(|i| *i.borrow_mut() = into);
    ASKING.with(|a| *a.borrow_mut() = None);
    show_open_picker(true)
}

/// Show the document picker for one file for the command titled `title`;
/// the answer is kept for [`take_answer`].
pub fn pick_one(title: &str) -> bool {
    ASKING.with(|a| *a.borrow_mut() = Some(title.to_owned()));
    show_open_picker(false)
}

/// Whether a file picked for the command titled `title` is waiting.
pub fn answer_waiting(title: &str) -> bool {
    ANSWERS.with(|a| a.borrow().iter().any(|(t, _)| t == title))
}

/// The file picked for the command titled `title`, if one is waiting.
pub fn take_answer(title: &str) -> Option<PathBuf> {
    ANSWERS.with(|a| {
        let mut answers = a.borrow_mut();
        let i = answers.iter().position(|(t, _)| t == title)?;
        Some(answers.remove(i).1)
    })
}

/// Show the picker in its opening form, for one file or several.
fn show_open_picker(several: bool) -> bool {
    let Some(types) = item_types() else { return false };
    let delegate = delegate();
    // SAFETY: `-[UIDocumentPickerViewController initForOpeningContentTypes:asCopy:]`
    // takes an array of UTTypes and a BOOL; the setters take a BOOL and an
    // object.
    let picker: Retained<AnyObject> = unsafe {
        let alloc: Allocated<AnyObject> = msg_send_id![class!(UIDocumentPickerViewController), alloc];
        msg_send_id![alloc, initForOpeningContentTypes: &*types, asCopy: false]
    };
    unsafe {
        let _: () = msg_send![&picker, setAllowsMultipleSelection: several];
        let _: () = msg_send![&picker, setDelegate: &*delegate];
    }
    present(&picker)
}

/// Every kind of file (`UTTypeItem`), as the picker's one content type.
fn item_types() -> Option<Retained<NSArray<AnyObject>>> {
    let class = AnyClass::get("UTType")?;
    // SAFETY: `+[UTType typeWithIdentifier:]` takes a string and returns a
    // UTType, or nil for an unknown identifier.
    let item: Option<Retained<AnyObject>> =
        unsafe { msg_send_id![class, typeWithIdentifier: &*NSString::from_str("public.item")] };
    Some(NSArray::from_vec(vec![item?]))
}

/// How long a queued export waits for its file to be written.
const EXPORT_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// Show the export form for `path` on a later frame (it is written once the
/// save command that chose it has run).
pub fn queue_export(path: PathBuf) {
    EXPORTS.with(|e| e.borrow_mut().push((path, std::time::Instant::now())));
}

/// Show the picker's export form, offering a copy of `path` elsewhere.
fn present_export(path: &Path) -> bool {
    let urls = NSArray::from_vec(vec![file_url(path)]);
    let delegate = delegate();
    // SAFETY: `-[UIDocumentPickerViewController initForExportingURLs:asCopy:]`
    // takes an array of file URLs and a BOOL; `setDelegate:` an object.
    let picker: Retained<AnyObject> = unsafe {
        let alloc: Allocated<AnyObject> = msg_send_id![class!(UIDocumentPickerViewController), alloc];
        msg_send_id![alloc, initForExportingURLs: &*urls, asCopy: true]
    };
    unsafe {
        let _: () = msg_send![&picker, setDelegate: &*delegate];
    }
    EXPORTING.with(|e| e.set(true));
    let shown = present(&picker);
    if !shown {
        EXPORTING.with(|e| e.set(false));
    }
    shown
}

/// Whether the app is showing something over its window (a picker or a
/// preview), so another must wait.
fn presenting() -> bool {
    let Some(window) = crate::ios_scene::window() else { return true };
    // SAFETY: as in `top_view_controller`.
    let root: Option<Retained<UIViewController>> = unsafe { msg_send_id![&window, rootViewController] };
    root.is_some_and(|r| unsafe { r.presentedViewController() }.is_some())
}

/// Each frame: show the next queued export form once its file exists and
/// nothing else is shown, and return the files picked to open since the
/// last frame with the project they go into.
pub fn frame() -> (Vec<PathBuf>, Option<u64>) {
    let next = EXPORTS.with(|e| e.borrow().first().cloned());
    if let Some((path, queued)) = next {
        if path.exists() {
            if !presenting() {
                EXPORTS.with(|e| e.borrow_mut().remove(0));
                present_export(&path);
            }
        } else if queued.elapsed() > EXPORT_WAIT {
            // The save never wrote its file (it failed and said so): don't
            // let it hold up every later export.
            EXPORTS.with(|e| e.borrow_mut().remove(0));
        }
    }
    let picked = PICKED.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let into = if picked.is_empty() { None } else { INTO.with(|i| i.borrow_mut().take()) };
    (picked, into)
}

/// The local path of file URL `url`, keeping access to it for as long as
/// the app runs: files opened in place (from the picker, or handed over by
/// the Files app) may be outside the app's folders, and Save writes back to
/// them.
fn accessed_path(url: &NSURL) -> Option<PathBuf> {
    // SAFETY: `-[NSURL path]` returns the file URL's path, or nil.
    let path = unsafe { url.path() }?;
    // SAFETY: `-[NSURL startAccessingSecurityScopedResource]` takes no
    // arguments and returns BOOL.
    let scoped: bool = unsafe { msg_send![url, startAccessingSecurityScopedResource] };
    let path = PathBuf::from(path.to_string());
    if scoped {
        ACCESSED.with(|a| a.borrow_mut().push(url.retain()));
        remember_bookmark(url, &path);
    }
    Some(path)
}

/// How many files outside the app's folder keep a bookmark.
const BOOKMARK_LIMIT: usize = 200;

/// Keep the system's bookmark for `url` (a file outside the app's folder),
/// so a later run can open `path` again ([`restore_access`]).
fn remember_bookmark(url: &NSURL, path: &Path) {
    use crate::app::session;
    // SAFETY: `-[NSURL bookmarkDataWithOptions:includingResourceValuesForKeys:relativeToURL:error:]`
    // takes options (NSUInteger), an array (nil), a URL (nil) and an error
    // out-pointer (null), and returns NSData or nil; `-[NSData length]` and
    // `-[NSData bytes]` give its size and contents, read before it can go.
    let bytes: Option<Vec<u8>> = unsafe {
        let none: *const AnyObject = std::ptr::null();
        let data: Option<Retained<AnyObject>> = msg_send_id![
            url,
            bookmarkDataWithOptions: 0usize,
            includingResourceValuesForKeys: none,
            relativeToURL: none,
            error: std::ptr::null_mut::<*mut AnyObject>()
        ];
        data.map(|data| {
            let length: usize = msg_send![&data, length];
            let bytes: *const std::ffi::c_void = msg_send![&data, bytes];
            if bytes.is_null() { Vec::new() } else { std::slice::from_raw_parts(bytes.cast::<u8>(), length).to_vec() }
        })
    };
    let (Some(bytes), Some(file)) = (bytes.filter(|b| !b.is_empty()), session::bookmarks_file()) else { return };
    let old = std::fs::read_to_string(&file).map(|t| session::parse_bookmarks(&t)).unwrap_or_default();
    let marks = session::with_bookmark(old, path, bytes, BOOKMARK_LIMIT);
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = app_model::safe_write::write_file(&file, session::format_bookmarks(&marks));
}

/// Regain access, through their bookmarks, to those of `paths` that were
/// opened outside the app's folder in an earlier run (reopened projects,
/// recent files), keeping it until the app quits.
pub fn restore_access(paths: &[PathBuf]) {
    use crate::app::session;
    let blocked: Vec<&PathBuf> = paths.iter().filter(|p| std::fs::File::open(p).is_err()).collect();
    if blocked.is_empty() {
        return;
    }
    let Some(file) = session::bookmarks_file() else { return };
    let marks = std::fs::read_to_string(&file).map(|t| session::parse_bookmarks(&t)).unwrap_or_default();
    for path in blocked {
        let Some((_, bytes)) = marks.iter().find(|(p, _)| p == path) else { continue };
        // SAFETY: `+[NSData dataWithBytes:length:]` copies `length` bytes;
        // `+[NSURL URLByResolvingBookmarkData:options:relativeToURL:bookmarkDataIsStale:error:]`
        // takes NSData, options (NSUInteger), a URL (nil), a BOOL
        // out-pointer and an error out-pointer (null), and returns NSURL or nil.
        let url: Option<Retained<NSURL>> = unsafe {
            let data: Retained<AnyObject> = msg_send_id![class!(NSData), dataWithBytes: bytes.as_ptr().cast::<std::ffi::c_void>(), length: bytes.len()];
            let none: *const AnyObject = std::ptr::null();
            let mut stale = objc2::runtime::Bool::NO;
            msg_send_id![
                class!(NSURL),
                URLByResolvingBookmarkData: &*data,
                options: 0usize,
                relativeToURL: none,
                bookmarkDataIsStale: &mut stale,
                error: std::ptr::null_mut::<*mut AnyObject>()
            ]
        };
        if let Some(url) = url {
            // A moved file comes back under its new path, which the app
            // will not ask for: only the access matters here.
            let _ = accessed_path(&url);
        }
    }
}

/// Files the system handed the app (Open in AnovaCraft from the Files app,
/// a share, a drop on its icon): opened on the next frame, each in a
/// project of its own.
pub fn open_from_system(urls: &[Retained<NSURL>]) {
    let paths: Vec<PathBuf> = urls.iter().filter_map(|u| accessed_path(u)).collect();
    // Each in a project of its own, whatever an earlier picker left.
    INTO.with(|i| *i.borrow_mut() = None);
    PICKED.with(|p| p.borrow_mut().extend(paths));
}

/// Show the PDF (or other document) at `path` in the system preview.
///
/// # Errors
/// There is no window to show it over, or the preview could not open it.
pub fn preview(path: &Path) -> std::io::Result<()> {
    let url = file_url(path);
    let delegate = delegate();
    // SAFETY: `+[UIDocumentInteractionController interactionControllerWithURL:]`
    // takes a file URL and returns the controller; `setDelegate:` takes an
    // object and `presentPreviewAnimated:` a BOOL, returning BOOL.
    let shown: bool = unsafe {
        let controller: Retained<AnyObject> =
            msg_send_id![class!(UIDocumentInteractionController), interactionControllerWithURL: &*url];
        let _: () = msg_send![&controller, setDelegate: &*delegate];
        let shown: bool = msg_send![&controller, presentPreviewAnimated: true];
        PREVIEW.with(|p| *p.borrow_mut() = Some(controller));
        shown
    };
    if shown { Ok(()) } else { Err(std::io::Error::other("the iPad's document preview could not show it")) }
}
