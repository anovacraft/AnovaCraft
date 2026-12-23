//! iPadOS: the UIScene life cycle.
//!
//! Apps built with the iOS 27 SDK must declare scenes, or UIKit stops them
//! at launch ("UIScene life cycle is required for apps built with this
//! SDK"). The window library (winit 0.30) predates that rule: it creates a
//! plain `UIWindow` for the screen and never attaches it to a scene, and a
//! window without a scene is never shown in a scene-based app.
//!
//! The app's Info.plist (`ios/AnovaCraft/Info.plist`) therefore declares one
//! window scene whose delegate is the class defined here,
//! `AnovaCraftSceneDelegate`. When UIKit connects the scene, the delegate
//! keeps it; when the app has been created (`StatsApp::new`), the window
//! winit made is found from its view and kept. Whichever of the two comes
//! second attaches the window to the scene (`setWindowScene:`) and shows it.
//! winit still learns of launching, becoming active, entering the background
//! and so on from the `UIApplication` notifications, which UIKit posts in a
//! scene-based app too.
//!
//! The scene also brings the window's place among other apps: files the
//! system hands over (Open in AnovaCraft from the Files app, at launch or
//! later) go to [`crate::ios_documents`] to open; the scene asks not to be
//! made smaller than [`MINIMUM_SIZE`] in Stage Manager; and [`safe_area`]
//! gives the margins the status bar, home indicator and rounded corners
//! cover, which the app keeps clear.
//!
//! # Safety
//! The `unsafe` here is Objective-C messaging through `objc2`: the class
//! declaration (whose methods have the protocol's argument types, all
//! objects) and messages with the argument and return types UIKit declares,
//! named beside each call (structs passed by value, `CGSize` and
//! `UIEdgeInsets`, have UIKit's layout). Every object is retained for as long as
//! it is kept, and all of it runs on the main thread, where UIKit calls the
//! delegate and eframe creates the app.
#![allow(unsafe_code)]

use std::cell::RefCell;

use objc2::encode::{Encode, Encoding};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability};
use objc2_foundation::{CGSize, NSURL};
use objc2_ui_kit::UISceneDelegate;

/// The smallest window the app is laid out for, in points: narrower than
/// the desktop's minimum, so it fits beside another app (the layout turns
/// compact below [`crate::app::COMPACT_WIDTH`]).
const MINIMUM_SIZE: CGSize = CGSize { width: 500.0, height: 420.0 };

/// `UIEdgeInsets`: the margins of the window that the status bar, the home
/// indicator and the rounded corners cover.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct EdgeInsets {
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
}

// SAFETY: the layout and encoding of UIKit's `UIEdgeInsets` (four CGFloats,
// which are doubles on every 64-bit Apple platform).
unsafe impl Encode for EdgeInsets {
    const ENCODING: Encoding = Encoding::Struct("UIEdgeInsets", &[f64::ENCODING; 4]);
}

thread_local! {
    /// The window scene UIKit connected, until the window is attached.
    static SCENE: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// winit's window, until it is attached to the scene.
    static WINDOW: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// The app's window once it is shown (for presenting pickers over it).
    static SHOWN: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// The app's egui context, to wake it when the system hands over files.
    static CONTEXT: RefCell<Option<eframe::egui::Context>> = const { RefCell::new(None) };
}

/// The app's window, once it is attached to its scene and shown.
pub fn window() -> Option<Retained<AnyObject>> {
    SHOWN.with(|s| s.borrow().clone())
}

declare_class!(
    /// The scene delegate the Info.plist names.
    struct SceneDelegate;

    // SAFETY: NSObject has no subclassing requirements; UIKit creates and
    // calls scene delegates on the main thread only; there is no Drop.
    unsafe impl ClassType for SceneDelegate {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "AnovaCraftSceneDelegate";
    }

    impl DeclaredClass for SceneDelegate {}

    unsafe impl NSObjectProtocol for SceneDelegate {}

    // SAFETY: the method's arguments are objects, as the protocol declares.
    unsafe impl UISceneDelegate for SceneDelegate {
        #[method(scene:willConnectToSession:options:)]
        fn will_connect(&self, scene: &AnyObject, _session: &AnyObject, options: &AnyObject) {
            set_minimum_size(scene);
            SCENE.with(|s| *s.borrow_mut() = Some(retained(scene)));
            attach();
            // Files the app was launched to open (from the Files app).
            // SAFETY: `-[UISceneConnectionOptions URLContexts]` returns an
            // NSSet of UIOpenURLContext.
            let contexts: Option<Retained<AnyObject>> = unsafe { msg_send_id![options, URLContexts] };
            if let Some(contexts) = contexts {
                open_url_contexts(&contexts);
            }
        }

        #[method(scene:openURLContexts:)]
        fn open_urls(&self, _scene: &AnyObject, contexts: &AnyObject) {
            open_url_contexts(contexts);
        }
    }
);

/// Ask UIKit not to make the scene smaller than [`MINIMUM_SIZE`] (Stage
/// Manager and windowed apps; full screen and Split View sizes are fixed).
fn set_minimum_size(scene: &AnyObject) {
    // SAFETY: `-[UIWindowScene sizeRestrictions]` returns the scene's
    // UISceneSizeRestrictions, or nil where it has none;
    // `-[UISceneSizeRestrictions setMinimumSize:]` takes a CGSize.
    unsafe {
        let restrictions: Option<Retained<AnyObject>> = msg_send_id![scene, sizeRestrictions];
        if let Some(restrictions) = restrictions {
            let _: () = msg_send![&restrictions, setMinimumSize: MINIMUM_SIZE];
        }
    }
}

/// Open the files of an NSSet of UIOpenURLContext, and wake the app to
/// show them.
fn open_url_contexts(contexts: &AnyObject) {
    // SAFETY: `-[NSSet allObjects]` returns an NSArray of the set's
    // objects; `-[UIOpenURLContext URL]` returns the NSURL to open, so
    // viewing it as NSURL is sound.
    let urls: Vec<Retained<NSURL>> = unsafe {
        let all: Retained<AnyObject> = msg_send_id![contexts, allObjects];
        let count: usize = msg_send![&all, count];
        (0..count)
            .filter_map(|i| {
                let context: Retained<AnyObject> = msg_send_id![&all, objectAtIndex: i];
                let url: Option<Retained<AnyObject>> = msg_send_id![&context, URL];
                url.map(|u| Retained::cast::<NSURL>(u))
            })
            .collect()
    };
    crate::ios_documents::open_from_system(&urls);
    CONTEXT.with(|c| {
        if let Some(ctx) = &*c.borrow() {
            ctx.request_repaint();
        }
    });
}

/// The margins (top, left, bottom, right, in points) the status bar, home
/// indicator and rounded corners cover, which the app keeps clear.
pub fn safe_area() -> [f32; 4] {
    let Some(window) = window() else { return [0.0; 4] };
    // SAFETY: `-[UIView safeAreaInsets]` returns a UIEdgeInsets.
    let insets: EdgeInsets = unsafe { msg_send![&window, safeAreaInsets] };
    [insets.top, insets.left, insets.bottom, insets.right].map(|v| v as f32)
}

impl std::fmt::Debug for SceneDelegate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SceneDelegate")
    }
}

/// A retained reference to `object`.
fn retained(object: &AnyObject) -> Retained<AnyObject> {
    // SAFETY: `object` is a valid object for the duration of the call, so
    // retaining it is sound and never yields null.
    unsafe { Retained::retain(object as *const AnyObject as *mut AnyObject) }.expect("a valid object is not null")
}

/// Register the delegate class with the Objective-C runtime, so UIKit finds
/// it by the name in the Info.plist. Call before eframe starts UIKit.
pub fn register() {
    let _ = SceneDelegate::class();
}

/// Keep the window winit made for the app (`cc`'s view's window) and attach
/// it to the scene if UIKit has connected one.
pub fn adopt_window(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = cc.window_handle() else { return };
    let RawWindowHandle::UiKit(handle) = handle.as_raw() else { return };
    let view = handle.ui_view.as_ptr().cast::<AnyObject>();
    // SAFETY: winit's view is alive while the app is (eframe owns the
    // window), and `-[UIView window]` returns the window it is in, or nil.
    let window: Option<Retained<AnyObject>> = unsafe { msg_send_id![&*view, window] };
    let Some(window) = window else { return };
    // SAFETY: as above, `view` is winit's live view.
    crate::ios_scroll::install(unsafe { &*view }, &cc.egui_ctx);
    CONTEXT.with(|c| *c.borrow_mut() = Some(cc.egui_ctx.clone()));
    WINDOW.with(|w| *w.borrow_mut() = Some(window));
    attach();
}

/// Attach the kept window to the kept scene and show it, once both exist.
fn attach() {
    let scene = SCENE.with(|s| s.borrow().clone());
    let window = WINDOW.with(|w| w.borrow().clone());
    let (Some(scene), Some(window)) = (scene, window) else { return };
    // SAFETY: both are live UIKit objects (retained above): a UIWindow and
    // the UIWindowScene UIKit connected, on the main thread.
    unsafe {
        let _: () = msg_send![&window, setWindowScene: &*scene];
        let _: () = msg_send![&window, makeKeyAndVisible];
    }
    SCENE.with(|s| *s.borrow_mut() = None);
    WINDOW.with(|w| *w.borrow_mut() = None);
    SHOWN.with(|s| *s.borrow_mut() = Some(window));
}
