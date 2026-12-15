//! Activation tokens: what lets a window come forward on Wayland. A compositor raises a
//! window that asks for itself only with a token made for what the person acted on; without
//! one it may only mark the window as wanting attention. Nimbra is given one by a second
//! launch (its `XDG_ACTIVATION_TOKEN`, handed over by `one_instance`), a click on a
//! notification (`freedesktop::notifications`) or on the tray icon (`tray_linux`). The last
//! one is kept here, for a few seconds, until a window comes forward with it.
//!
//! Only Linux is given any: on a Mac and on Windows a window comes forward as it always did.

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a token waits for a window: it is given just before what it is for.
const FRESH: Duration = Duration::from_secs(10);

/// The longest token taken. Compositors make short ones (a UUID, a few dozen characters).
const LONGEST: usize = 512;

static PENDING: Mutex<Option<(String, Instant)>> = Mutex::new(None);

/// Keeps `token` for the next window to come forward, in place of any kept before. One
/// that could not be a token (empty, too long, not printable ASCII) is left out.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn offer(token: &str) {
    if usable(token) {
        *PENDING.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((token.to_string(), Instant::now()));
    }
}

/// The token kept, if one was given in the last few seconds; it is used once.
pub fn take() -> Option<String> {
    let (token, given) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    (given.elapsed() < FRESH).then_some(token)
}

/// Brings `window` forward: with the token kept, if there is one.
#[cfg(target_os = "linux")]
pub fn bring_forward(window: &gpui::Window) {
    match take() {
        Some(token) => window.activate_window_with_token(token),
        None => window.activate_window(),
    }
}

/// The token this process was launched with: `XDG_ACTIVATION_TOKEN`, or the startup id
/// launchers still give (`DESKTOP_STARTUP_ID`), which GTK takes the same way.
#[cfg(target_os = "linux")]
pub fn from_launch() -> Option<String> {
    ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|token| usable(token))
}

/// Whether `token` can be one: printable ASCII with no spaces (it travels on a line of its
/// own, `one_instance`), and not too long.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn usable(token: &str) -> bool {
    !token.is_empty() && token.len() <= LONGEST && token.bytes().all(|b| b.is_ascii_graphic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_short_printable_word_is_a_token() {
        assert!(usable("4f1c2a8e-9b0d-4c3e-8a7f-1e2d3c4b5a69"));
        assert!(usable("gnome-shell/Nimbra/2345-0-host_TIME123456"));
        assert!(!usable(""));
        assert!(!usable("two words"));
        assert!(!usable("line\nbreak"));
        assert!(!usable("tökén"));
        assert!(!usable(&"x".repeat(LONGEST + 1)));
    }

    #[test]
    fn a_token_is_used_once() {
        offer("first");
        offer("second");
        assert_eq!(take().as_deref(), Some("second"));
        assert_eq!(take(), None);
        offer("not one");
        assert_eq!(take(), None);
    }
}
