//! The window's own frame on Wayland, where the desktop may draw none. Nimbra asks for the
//! desktop's title bar (server-side decorations, GPUI's default); KDE, Hyprland and sway
//! give it, but GNOME has none to give, and GPUI then leaves the frame to the app
//! (`Decorations::Client`). There, each window:
//!
//! - moves when its top bar is dragged (`title_press`, from the bars' `drag_or_zoom`), once
//!   the pointer has gone a few points: Wayland's move starts at once and takes the
//!   pointer, so a click on a button in the bar would have been lost to it. A double click
//!   maximizes or restores it, and a right click opens the desktop's window menu;
//! - resizes from a thin band along its edges, unless maximized or tiled to that edge;
//! - has a close button at the right end of its top bar (`frame`), with the window menu's
//!   own name for it.
//!
//! On X11 and macOS, and on Wayland with the desktop's title bar, none of this is drawn.
//! `frame` also counts the presses in the app's windows (`presses`): on Wayland a pop-up can
//! see no pointer but its own, so it learns of a click in the window under it this way.

use std::cell::Cell;

use gpui::{
    AnyElement, AnyWindowHandle, CursorStyle, Decorations, Hitbox, HitboxBehavior,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, ResizeEdge, StatefulInteractiveElement, Styled, Window, canvas,
    div, point, px,
};

use crate::theme::Theme;
use crate::ui::{dp, icon};

/// How far in from the window's edge a press resizes it (points); twice that at a corner.
const EDGE: f32 = 6.;

/// How far the pointer goes, held down on the top bar, before the window moves (points).
const DRAG: f32 = 4.;

/// The close button: its size and its distance from the window's right edge (design points).
const BUTTON: f32 = 28.;
const BUTTON_RIGHT: f32 = 10.;

thread_local! {
    /// Presses in the app's windows, counted (`presses`).
    static PRESSES: Cell<u64> = const { Cell::new(0) };
    /// The top bar held down: in which window and where, until it moves far enough.
    static HELD: Cell<Option<(AnyWindowHandle, Point<Pixels>)>> = const { Cell::new(None) };
    /// The app draws its windows' frames (the desktop gives none): the same for all of them.
    static DRAWN: Cell<bool> = const { Cell::new(false) };
}

/// Whether `window`'s frame is the app's to draw.
fn drawn_here(window: &Window) -> bool {
    crate::session::wayland() && matches!(window.window_decorations(), Decorations::Client { .. })
}

/// The width the top bar keeps clear at its right end for the close button (design
/// points): none where the desktop draws the frame.
pub fn reserve() -> f32 {
    if DRAWN.get() {
        BUTTON + BUTTON_RIGHT
    } else {
        0.
    }
}

/// How many presses the app's windows have had (Wayland; 0 elsewhere).
pub fn presses() -> u64 {
    PRESSES.get()
}

/// A press on a window's top bar. True when the app's frame took it: a double click
/// maximizes or restores the window, one press waits to see if it becomes a drag.
pub fn title_press(event: &MouseDownEvent, window: &mut Window) -> bool {
    if !drawn_here(window) {
        return false;
    }
    if event.click_count == 2 {
        HELD.set(None);
        window.zoom_window();
    } else {
        HELD.set(Some((window.window_handle(), event.position)));
    }
    true
}

/// A right click on a window's top bar: the desktop's window menu, where the app draws the
/// frame.
pub fn title_menu(event: &MouseDownEvent, window: &mut Window) {
    if drawn_here(window) {
        window.show_window_menu(event.position);
    }
}

/// What a window draws over everything else on Wayland: the edges to resize it by and its
/// close button where the frame is the app's, and the count of its presses in any case.
/// Nothing elsewhere. Its last child, so the edges are above the rest. `close` is what its
/// close button does; with `band`, a press along the window's top (as tall as the main
/// window's top bar) is taken as one on a title bar, for a window with no bar of its own
/// that calls `title_press` (Settings, the shortcuts).
pub fn frame(
    window: &Window,
    t: &Theme,
    band: bool,
    close: impl Fn(&mut Window, &mut gpui::App) + 'static,
) -> Option<AnyElement> {
    if !crate::session::wayland() {
        return None;
    }
    let drawn = drawn_here(window);
    DRAWN.set(drawn);
    let edges = canvas(
        move |bounds, window, _| {
            if !drawn {
                return Vec::new();
            }
            let Decorations::Client { tiling } = window.window_decorations() else {
                return Vec::new();
            };
            if window.is_maximized() || window.is_fullscreen() {
                return Vec::new();
            }
            let (e, c) = (px(EDGE), px(2. * EDGE));
            let (left, top) = (bounds.origin.x, bounds.origin.y);
            let (right, bottom) = (bounds.right(), bounds.bottom());
            let rect = |x0: Pixels, y0: Pixels, x1: Pixels, y1: Pixels| {
                gpui::Bounds::from_corners(point(x0, y0), point(x1, y1))
            };
            let mut parts = Vec::new();
            let mut add = |edge: ResizeEdge, open: bool, area: gpui::Bounds<Pixels>| {
                if open {
                    parts.push((edge, window.insert_hitbox(area, HitboxBehavior::Normal)));
                }
            };
            add(
                ResizeEdge::Top,
                !tiling.top,
                rect(left + c, top, right - c, top + e),
            );
            add(
                ResizeEdge::Bottom,
                !tiling.bottom,
                rect(left + c, bottom - e, right - c, bottom),
            );
            add(
                ResizeEdge::Left,
                !tiling.left,
                rect(left, top + c, left + e, bottom - c),
            );
            add(
                ResizeEdge::Right,
                !tiling.right,
                rect(right - e, top + c, right, bottom - c),
            );
            add(
                ResizeEdge::TopLeft,
                !tiling.top && !tiling.left,
                rect(left, top, left + c, top + c),
            );
            add(
                ResizeEdge::TopRight,
                !tiling.top && !tiling.right,
                rect(right - c, top, right, top + c),
            );
            add(
                ResizeEdge::BottomLeft,
                !tiling.bottom && !tiling.left,
                rect(left, bottom - c, left + c, bottom),
            );
            add(
                ResizeEdge::BottomRight,
                !tiling.bottom && !tiling.right,
                rect(right - c, bottom - c, right, bottom),
            );
            parts
        },
        move |_, parts: Vec<(ResizeEdge, Hitbox)>, window, _| {
            for (edge, hitbox) in &parts {
                window.set_cursor_style(cursor(*edge), hitbox);
            }
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.capture() {
                    return;
                }
                PRESSES.set(PRESSES.get() + 1);
                if event.button != MouseButton::Left {
                    return;
                }
                if let Some((edge, _)) = parts.iter().find(|(_, hitbox)| hitbox.is_hovered(window))
                {
                    HELD.set(None);
                    window.start_window_resize(*edge);
                    cx.stop_propagation();
                }
            });
            if drawn && band {
                window.on_mouse_event(|event: &MouseDownEvent, phase, window, _| {
                    let bar = crate::ui::to_screen(crate::ui::top_bar());
                    if phase.bubble() && event.button == MouseButton::Left && event.position.y < bar
                    {
                        title_press(event, window);
                    }
                });
            }
            window.on_mouse_event(|event: &MouseMoveEvent, phase, window, _| {
                if !phase.bubble() {
                    return;
                }
                let Some((held_in, from)) = HELD.get() else {
                    return;
                };
                if held_in != window.window_handle()
                    || event.pressed_button != Some(MouseButton::Left)
                {
                    HELD.set(None);
                    return;
                }
                let moved = event.position - from;
                if f32::from(moved.x).hypot(f32::from(moved.y)) >= DRAG {
                    HELD.set(None);
                    window.start_window_move();
                }
            });
            window.on_mouse_event(|_: &MouseUpEvent, _, _, _| HELD.set(None));
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    let hover = t.hover;
    let button = drawn.then(|| {
        div()
            .id("window-close")
            .absolute()
            .top(dp((crate::ui::top_bar() - BUTTON) / 2.))
            .right(dp(BUTTON_RIGHT))
            .flex()
            .items_center()
            .justify_center()
            .size(dp(BUTTON))
            .rounded_full()
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .tooltip(crate::ui::tip(t.dark, t!("menu-window-close-window"), ""))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| close(window, cx))
            .child(icon("x", 15., t.text2))
    });
    Some(
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(edges)
            .children(button)
            .into_any_element(),
    )
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}
