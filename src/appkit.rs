//! The AppKit pieces the app reaches for directly, in one place: a GPUI window's NSWindow
//! and content view, and the geometry types AppKit messages take and return. Every raw
//! AppKit call elsewhere starts from these.

#![allow(unexpected_cfgs)] // emitted by the objc crate's macros

use objc::runtime::Object;
use objc::{Encode, Encoding, msg_send, sel, sel_impl};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// `NSPoint` (`CGPoint`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}

/// `NSSize` (`CGSize`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSSize {
    pub width: f64,
    pub height: f64,
}

/// `NSRect` (`CGRect`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSRect {
    pub origin: NSPoint,
    pub size: NSSize,
}

impl NSRect {
    #[cfg_attr(test, allow(dead_code))] // only the Mac web view uses it
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: NSPoint { x, y },
            size: NSSize { width, height },
        }
    }
}

// SAFETY: the encodings of these structs on 64-bit macOS, whose layouts the `repr(C)`
// structs above match.
unsafe impl Encode for NSPoint {
    fn encode() -> Encoding {
        unsafe { Encoding::from_str("{CGPoint=dd}") }
    }
}
unsafe impl Encode for NSSize {
    fn encode() -> Encoding {
        unsafe { Encoding::from_str("{CGSize=dd}") }
    }
}
unsafe impl Encode for NSRect {
    fn encode() -> Encoding {
        unsafe { Encoding::from_str("{CGRect={CGPoint=dd}{CGSize=dd}}") }
    }
}

/// The window's content view (GPUI's view), if it has one.
pub fn ns_view(window: &gpui::Window) -> Option<*mut Object> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    Some(handle.ns_view.as_ptr() as *mut Object)
}

/// The window's NSWindow, if it has one. Only valid while `window` is (GPUI hands out a
/// `&Window` on the main thread only).
pub fn ns_window(window: &gpui::Window) -> Option<*mut Object> {
    let view = ns_view(window)?;
    // SAFETY: the live content view of this window, on the main thread.
    let found: *mut Object = unsafe { msg_send![view, window] };
    (!found.is_null()).then_some(found)
}
