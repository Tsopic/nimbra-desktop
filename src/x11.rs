//! Where the pointer is under X11, which GPUI only says while it is inside one of the app's
//! windows: a menu closes when a button goes down anywhere else (`menus::pressed_outside`,
//! `blur::mouse_pressed_outside`), and the hidden sidebar follows the pointer past the
//! window's edge (`autohide`).
//!
//! Asked on a connection of the app's own (x11rb's, in Rust), opened at the first question:
//! X's answers and errors come back as values, so a window gone between two questions is
//! `None`, never the app's end. Never on Wayland, where no window sees the pointer outside
//! its own and nothing here is asked.

use std::sync::OnceLock;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::connection::Connection as _;
use x11rb::protocol::xproto::{ConnectionExt as _, KeyButMask, Window};
use x11rb::rust_connection::RustConnection;

/// The connection and its screen's root window; `None` on Wayland or without a display.
fn connection() -> Option<&'static (RustConnection, Window)> {
    static CONNECTION: OnceLock<Option<(RustConnection, Window)>> = OnceLock::new();
    CONNECTION
        .get_or_init(|| {
            if crate::session::wayland() {
                return None;
            }
            let (connection, screen) = x11rb::connect(None).ok()?;
            let root = connection.setup().roots.get(screen)?.root;
            Some((connection, root))
        })
        .as_ref()
}

/// GPUI's X11 window for `window`, by its id.
fn id(window: &gpui::Window) -> Option<Window> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Xcb(handle) => Some(handle.window.get()),
        RawWindowHandle::Xlib(handle) => Window::try_from(handle.window).ok(),
        _ => None,
    }
}

/// Where the pointer is on the screen (X11 pixels), and whether a button is held down.
pub fn pointer() -> Option<(i32, i32, bool)> {
    let (connection, root) = connection()?;
    let reply = connection.query_pointer(*root).ok()?.reply().ok()?;
    let buttons = KeyButMask::BUTTON1 | KeyButMask::BUTTON2 | KeyButMask::BUTTON3;
    let down = u16::from(reply.mask) & u16::from(buttons) != 0;
    Some((reply.root_x.into(), reply.root_y.into(), down))
}

/// Where `window` is on the screen and how big: left, top, width, height, in X11 pixels.
pub fn frame(window: &gpui::Window) -> Option<(i32, i32, i32, i32)> {
    let (connection, root) = connection()?;
    let id = id(window)?;
    let geometry = connection.get_geometry(id).ok()?;
    let place = connection.translate_coordinates(id, *root, 0, 0).ok()?;
    let (geometry, place) = (geometry.reply().ok()?, place.reply().ok()?);
    Some((
        place.dst_x.into(),
        place.dst_y.into(),
        geometry.width.into(),
        geometry.height.into(),
    ))
}

/// Where the pointer is, from `window`'s top-left in its points: X11 tells it wherever the
/// pointer is, where GPUI stops at the last place it saw inside the window. Under XWayland
/// a pointer that has left every X window keeps its last place too (`autohide`).
pub fn pointer_in(window: &gpui::Window) -> Option<(f32, f32)> {
    let (connection, _) = connection()?;
    let reply = connection.query_pointer(id(window)?).ok()?.reply().ok()?;
    let scale = window.scale_factor().max(0.01);
    reply.same_screen.then(|| {
        (
            f32::from(reply.win_x) / scale,
            f32::from(reply.win_y) / scale,
        )
    })
}
