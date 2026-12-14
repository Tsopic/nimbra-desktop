//! Follow System Settings only after the user opens it from Notifications.
//! Never activate Nimbra over an unrelated app or send a test automatically.
use crate::notify::Access;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Next {
    Wait,
    Check,
    Return,
    Stop,
}

struct Follow {
    seen: bool,
    needs_permission: bool,
}

impl Follow {
    fn new(initial: Access) -> Self {
        Self {
            seen: false,
            needs_permission: initial.needs_setup(),
        }
    }

    fn next(&mut self, state: i32, access: Access, elapsed: Duration) -> Next {
        // GuideState in NotificationPanel.m. Give System Settings time to open.
        match state {
            2 => return Next::Return, // Back to Nimbra
            0 if !self.seen && elapsed < Duration::from_secs(10) => return Next::Wait,
            1 if elapsed < Duration::from_secs(180) => self.seen = true,
            _ => return Next::Stop, // closed, timed out or no longer frontmost
        }
        // A user troubleshooting Focus may already have full authorization.
        // Leave the instructions up until they choose Back in that case.
        self.needs_permission |= access.needs_setup();
        if self.needs_permission && access == Access::Ready {
            Next::Return
        } else {
            Next::Check
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) use native::follow;

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use crate::notify;
    use gpui::{Context, Task, Window};
    use std::ffi::{CString, c_char, c_void};
    use std::ptr::NonNull;
    use std::time::Instant;

    unsafe extern "C" {
        fn NimbraGuideCreate(back: *const c_char, close: *const c_char) -> *mut c_void;
        fn NimbraGuideTrack(
            handle: *mut c_void,
            title: *const c_char,
            detail: *const c_char,
        ) -> i32;
        fn NimbraGuideDestroy(handle: *mut c_void);
    }

    struct Panel(NonNull<c_void>);

    impl Panel {
        fn new() -> Option<Self> {
            let back = CString::new(t!("settings-guide-back").as_bytes()).ok()?;
            let close = CString::new(t!("settings-guide-close").as_bytes()).ok()?;
            // SAFETY: GPUI foreground task. AppKit copies both UTF-8 strings.
            NonNull::new(unsafe { NimbraGuideCreate(back.as_ptr(), close.as_ptr()) }).map(Self)
        }

        fn track(&self, access: Access) -> i32 {
            let title = match access {
                Access::Denied => t!("settings-guide-switch"),
                Access::Quiet => t!("settings-guide-banners"),
                Access::Ready => t!("settings-guide-missing"),
                _ => t!("settings-guide-setup"),
            };
            let detail = t!("settings-guide-location");
            let (Ok(title), Ok(detail)) = (
                CString::new(title.as_bytes()),
                CString::new(detail.as_bytes()),
            ) else {
                return 3;
            };
            // SAFETY: the retained panel and both strings live through the call.
            unsafe { NimbraGuideTrack(self.0.as_ptr(), title.as_ptr(), detail.as_ptr()) }
        }
    }

    impl Drop for Panel {
        fn drop(&mut self) {
            // SAFETY: this is the only owner, confined to the main thread.
            unsafe { NimbraGuideDestroy(self.0.as_ptr()) };
        }
    }

    pub(in super::super) fn follow<T: 'static>(window: &Window, cx: &Context<T>) -> Task<()> {
        let mut follow = Follow::new(notify::access());
        cx.spawn_in(window, async move |_, cx| {
            let Some(panel) = Panel::new() else { return };
            let started = Instant::now();
            let mut next_read = started;
            let mut pending = None;
            loop {
                let access = notify::access();
                match follow.next(panel.track(access), access, started.elapsed()) {
                    Next::Stop => break,
                    Next::Return => {
                        drop(panel);
                        cx.update(|window, cx| {
                            cx.activate(true);
                            window.activate_window();
                        })
                        .ok();
                        break;
                    }
                    Next::Check if Instant::now() >= next_read => {
                        // Only one read in flight. Moving and closing the panel
                        // remain responsive even if Notification Center stalls.
                        let read = pending.get_or_insert_with(|| notify::query_settings(false));
                        if !matches!(read.try_recv(), Ok(None)) {
                            pending = Some(notify::query_settings(false));
                        }
                        next_read = Instant::now() + Duration::from_secs(1);
                    }
                    _ => {}
                }
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_switch_and_banner_style_until_both_are_enabled() {
        let mut f = Follow::new(Access::Denied);
        let tick = Duration::from_secs(1);
        assert_eq!(f.next(0, Access::Denied, tick), Next::Wait);
        assert_eq!(f.next(1, Access::Denied, tick), Next::Check);
        assert_eq!(f.next(1, Access::Quiet, tick), Next::Check);
        assert_eq!(f.next(1, Access::Ready, tick), Next::Return);
    }

    #[test]
    fn already_authorized_does_not_close_the_focus_instructions() {
        let mut f = Follow::new(Access::Ready);
        let tick = Duration::from_secs(1);
        assert_eq!(f.next(1, Access::Ready, tick), Next::Check);
        assert_eq!(f.next(2, Access::Ready, tick), Next::Return);
    }

    #[test]
    fn no_focus_steal_after_dismissal_or_switching_apps() {
        for state in [0, 3, 99] {
            let mut f = Follow::new(Access::Quiet);
            assert_eq!(f.next(1, Access::Quiet, Duration::ZERO), Next::Check);
            assert_eq!(f.next(state, Access::Ready, Duration::ZERO), Next::Stop);
        }
    }

    #[test]
    fn tracking_and_launch_waits_are_bounded() {
        let mut f = Follow::new(Access::Denied);
        assert_eq!(
            f.next(0, Access::Denied, Duration::from_secs(10)),
            Next::Stop
        );
        assert_eq!(
            f.next(1, Access::Denied, Duration::from_secs(180)),
            Next::Stop
        );
    }
}
