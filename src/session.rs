//! Which display server Nimbra's windows are on. On Linux GPUI connects to the session's
//! own: Wayland in a Wayland session (`WAYLAND_DISPLAY`), X11 in an X11 one (`DISPLAY`).
//! `NIMBRA_X11=1` holds it to X11, through XWayland in a Wayland session: to compare the two,
//! or for what still needs X11. Only GPUI is told; the programs Nimbra opens (a browser, an
//! attachment's app) keep the session's Wayland display. Never Wayland off Linux.

use std::sync::atomic::{AtomicBool, Ordering};

static WAYLAND: AtomicBool = AtomicBool::new(false);

/// `app` connecting to the session's display server, or to its X11 one with `NIMBRA_X11`
/// set (to anything but empty or 0). Before the app runs.
#[cfg(target_os = "linux")]
pub fn choose(app: gpui::Application) -> gpui::Application {
    if !forced_x11(std::env::var_os("NIMBRA_X11").as_deref()) {
        return app;
    }
    let mut environment = gpui::GraphicalEnvironment::detect();
    environment.wayland_display = None;
    app.with_windowing(gpui::WindowingRequest::Windowed(environment))
}

#[cfg(target_os = "linux")]
fn forced_x11(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| !value.is_empty() && value != "0")
}

/// Notes the display server GPUI connected to: once, first thing when the app has launched.
pub fn note(cx: &gpui::App) {
    let name = cx.compositor_name();
    WAYLAND.store(name == "Wayland", Ordering::Relaxed);
    if cfg!(target_os = "linux") {
        eprintln!("nimbra: windows on {name}");
    }
}

/// Whether the app's windows are Wayland ones: placed by the compositor (a window can't put
/// itself anywhere on the screen, or learn where it is), with no view of the pointer outside
/// them, and drawn with their own title bar where the desktop draws none (GNOME).
pub fn wayland() -> bool {
    WAYLAND.load(Ordering::Relaxed)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::forced_x11;
    use std::ffi::OsStr;

    #[test]
    fn x11_is_forced_by_any_value_but_empty_or_0() {
        assert!(!forced_x11(None));
        assert!(!forced_x11(Some(OsStr::new(""))));
        assert!(!forced_x11(Some(OsStr::new("0"))));
        assert!(forced_x11(Some(OsStr::new("1"))));
        assert!(forced_x11(Some(OsStr::new("yes"))));
    }
}
