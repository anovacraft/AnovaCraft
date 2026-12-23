//! iPadOS: two-finger scrolling on a trackpad (Magic Keyboard, Magic
//! Trackpad) and mouse wheels.
//!
//! The window library (winit 0.30) turns touches into egui touch events, so
//! a finger dragging a list scrolls it, but it never asks UIKit for the
//! scroll gestures of a trackpad or a mouse wheel: those arrive only at a
//! `UIPanGestureRecognizer` whose `allowedScrollTypesMask` admits them. This
//! module adds one to winit's view that takes scrolls only (no touches:
//! `maximumNumberOfTouches` 0, so finger drags still reach winit), and hands
//! each movement to egui as a mouse wheel event at the pointer, in
//! [`StatsApp::raw_input_hook`](crate::app::StatsApp), the way a Mac
//! trackpad's scrolling arrives.
//!
//! # Safety
//! The `unsafe` here is Objective-C messaging through `objc2`: the target
//! class declaration (its action takes the gesture recognizer, an object)
//! and messages with the argument and return types UIKit declares, named
//! beside each call (`CGPoint` is passed by value with UIKit's layout). The
//! recognizer and its target are retained for the life of the app, since a
//! recognizer does not retain its target, and all of it runs on the main
//! thread, where UIKit calls gesture actions and eframe runs the app.
#![cfg_attr(target_os = "ios", allow(unsafe_code))]

use eframe::egui::{Event, Modifiers, MouseWheelUnit, Pos2, Vec2};

/// One scroll movement from the trackpad: where the pointer was and how far
/// the fingers moved, in UIKit points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    /// Pointer position in the view, in UIKit points.
    pub at: [f64; 2],
    /// Finger movement since the last report, in UIKit points (down and
    /// right positive, as content follows the fingers with natural
    /// scrolling).
    pub delta: [f64; 2],
}

/// egui events for `scrolls`: the pointer moved to where each happened, then
/// a mouse wheel of that movement. `points_per_uikit_point` converts UIKit
/// points to egui points (the native scale over egui's pixels per point,
/// which differs when the app's text size zooms).
#[must_use]
pub fn to_events(scrolls: &[Scroll], points_per_uikit_point: f32, modifiers: Modifiers) -> Vec<Event> {
    let k = points_per_uikit_point;
    let mut events = Vec::with_capacity(scrolls.len() * 2);
    for s in scrolls {
        let delta = Vec2::new(s.delta[0] as f32, s.delta[1] as f32) * k;
        if delta == Vec2::ZERO {
            continue;
        }
        events.push(Event::PointerMoved(Pos2::new(s.at[0] as f32, s.at[1] as f32) * k));
        events.push(Event::MouseWheel { unit: MouseWheelUnit::Point, delta, modifiers });
    }
    events
}

#[cfg(target_os = "ios")]
mod uikit {
    use std::cell::RefCell;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
    use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability, sel};
    use objc2_foundation::CGPoint;

    use super::Scroll;

    /// `UIScrollTypeMaskAll`: discrete (mouse wheel) and continuous
    /// (trackpad) scrolls.
    const SCROLL_TYPE_MASK_ALL: isize = 3;
    /// `UIGestureRecognizerStateBegan` … `Ended`: the states carrying movement.
    const BEGAN: isize = 1;
    const ENDED: isize = 3;

    thread_local! {
        /// Movements not yet handed to egui.
        static PENDING: RefCell<Vec<Scroll>> = const { RefCell::new(Vec::new()) };
        /// The recognizer, its target and the view, kept for the app's life.
        static KEPT: RefCell<Option<(Retained<AnyObject>, Retained<Target>)>> = const { RefCell::new(None) };
        /// The app's egui context, to draw a frame for each movement.
        static CONTEXT: RefCell<Option<eframe::egui::Context>> = const { RefCell::new(None) };
    }

    declare_class!(
        /// The gesture recognizer's target.
        struct Target;

        // SAFETY: NSObject has no subclassing requirements; UIKit calls
        // gesture actions on the main thread only; there is no Drop.
        unsafe impl ClassType for Target {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = "AnovaCraftScrollTarget";
        }

        impl DeclaredClass for Target {}

        unsafe impl NSObjectProtocol for Target {}

        unsafe impl Target {
            #[method(scroll:)]
            fn scroll(&self, recognizer: &AnyObject) {
                // SAFETY: `-[UIGestureRecognizer state]` returns an NSInteger
                // and `-[UIGestureRecognizer view]` the view it is attached
                // to; `-[UIPanGestureRecognizer translationInView:]` and
                // `-[UIGestureRecognizer locationInView:]` return CGPoints;
                // `-[UIPanGestureRecognizer setTranslation:inView:]` takes a
                // CGPoint and a view.
                unsafe {
                    let state: isize = msg_send![recognizer, state];
                    if !(BEGAN..=ENDED).contains(&state) {
                        return;
                    }
                    let view: Option<Retained<AnyObject>> = msg_send_id![recognizer, view];
                    let Some(view) = view else { return };
                    let moved: CGPoint = msg_send![recognizer, translationInView: &*view];
                    let at: CGPoint = msg_send![recognizer, locationInView: &*view];
                    let zero = CGPoint { x: 0.0, y: 0.0 };
                    let _: () = msg_send![recognizer, setTranslation: zero, inView: &*view];
                    PENDING.with(|p| p.borrow_mut().push(Scroll { at: [at.x, at.y], delta: [moved.x, moved.y] }));
                }
                CONTEXT.with(|c| {
                    if let Some(ctx) = &*c.borrow() {
                        ctx.request_repaint();
                    }
                });
            }
        }
    );

    impl std::fmt::Debug for Target {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("ScrollTarget")
        }
    }

    /// Add the scroll recognizer to winit's `view`.
    pub fn install(view: &AnyObject, ctx: &eframe::egui::Context) {
        if KEPT.with(|k| k.borrow().is_some()) {
            return;
        }
        // SAFETY: `+[Target new]` makes the declared class's object;
        // `-[UIPanGestureRecognizer initWithTarget:action:]` takes an object
        // and a selector; `setAllowedScrollTypesMask:` an NSInteger mask
        // (iPadOS 13.4 and later; the app needs 16), `setMaximumNumberOfTouches:`
        // an NSUInteger; `-[UIView addGestureRecognizer:]` the recognizer.
        unsafe {
            let target: Retained<Target> = msg_send_id![Target::class(), new];
            let class = objc2::class!(UIPanGestureRecognizer);
            let allocated: objc2::rc::Allocated<AnyObject> = msg_send_id![class, alloc];
            let recognizer: Retained<AnyObject> =
                msg_send_id![allocated, initWithTarget: &*target, action: sel!(scroll:)];
            let _: () = msg_send![&recognizer, setAllowedScrollTypesMask: SCROLL_TYPE_MASK_ALL];
            let _: () = msg_send![&recognizer, setMaximumNumberOfTouches: 0usize];
            let _: () = msg_send![view, addGestureRecognizer: &*recognizer];
            KEPT.with(|k| *k.borrow_mut() = Some((recognizer, target)));
        }
        CONTEXT.with(|c| *c.borrow_mut() = Some(ctx.clone()));
    }

    /// The movements since the last frame.
    pub fn take() -> Vec<Scroll> {
        PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()))
    }
}

#[cfg(target_os = "ios")]
pub use uikit::{install, take};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_become_wheel_events_at_the_pointer() {
        let scrolls = [
            Scroll { at: [100.0, 50.0], delta: [0.0, -12.0] },
            Scroll { at: [100.0, 50.0], delta: [0.0, 0.0] },
            Scroll { at: [110.0, 60.0], delta: [4.0, 6.0] },
        ];
        // Text zoomed 200 %: egui points are half UIKit points.
        let events = to_events(&scrolls, 0.5, Modifiers::NONE);
        assert_eq!(events.len(), 4, "a movement of nothing is left out");
        assert_eq!(events[0], Event::PointerMoved(Pos2::new(50.0, 25.0)));
        assert_eq!(
            events[1],
            Event::MouseWheel { unit: MouseWheelUnit::Point, delta: Vec2::new(0.0, -6.0), modifiers: Modifiers::NONE }
        );
        assert_eq!(events[2], Event::PointerMoved(Pos2::new(55.0, 30.0)));
        assert!(matches!(events[3], Event::MouseWheel { delta, .. } if delta == Vec2::new(2.0, 3.0)));
    }
}
