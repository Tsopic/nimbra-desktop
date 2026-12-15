//! Windows: Nimbra's icon in the notification area (`Shell_NotifyIconW`), on a hidden window
//! of its own on the main thread, whose messages GPUI's loop delivers. A click on the icon
//! opens Nimbra; a right-click shows its menu (Open Nimbra, Check for Mail, Quit Nimbra).
//! When Explorer restarts, the icon is added again (`TaskbarCreated`).

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION, NOTIFYICON_VERSION_4,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, GetSystemMetrics, HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, MF_SEPARATOR,
    MF_STRING, PostMessageW, RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON,
    SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CONTEXTMENU, WM_LBUTTONUP, WM_NULL, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::Clicked;
use crate::integration::{Event, post};

/// The window class of the icon's hidden window.
const CLASS: PCWSTR = w!("Nimbra.Tray");
/// What the icon sends its window.
const CALLBACK: u32 = WM_APP + 1;
/// The icon's id, Nimbra's only one.
const ICON_ID: u32 = 1;
/// Enter or Space on the icon (`WM_USER + 1`).
const NIN_KEYSELECT: u32 = 0x0401;
/// The menu's items.
const OPEN: usize = 1;
const CHECK: usize = 2;
const QUIT: usize = 3;

/// The menu's labels, in the app's language.
pub struct Labels {
    pub open: String,
    pub check: String,
    pub quit: String,
}

thread_local! {
    /// The hidden window the icon belongs to, while it shows.
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static LABELS: RefCell<Option<Labels>> = const { RefCell::new(None) };
    /// The message Explorer broadcasts when the taskbar is made again.
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// Shows the icon. False when Windows would not take it.
pub fn install(labels: Labels) -> bool {
    LABELS.with(|l| *l.borrow_mut() = Some(labels));
    // SAFETY: plain Win32 calls on the main thread; the class and window are this process's.
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return false;
        };
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: module.into(),
            lpszClassName: CLASS,
            ..Default::default()
        };
        // Registered once; again it fails, and the class is already there.
        RegisterClassW(&class);
        TASKBAR_CREATED.with(|t| t.set(RegisterWindowMessageW(w!("TaskbarCreated"))));
        // A top-level window, never shown: a message-only one would not hear of a new
        // taskbar.
        let Ok(window) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            CLASS,
            PCWSTR::null(),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        ) else {
            return false;
        };
        WINDOW.with(|w| w.set(window.0 as isize));
        if add_icon(window) {
            true
        } else {
            let _ = DestroyWindow(window);
            WINDOW.with(|w| w.set(0));
            false
        }
    }
}

/// Takes the icon away, with its window.
pub fn remove() {
    let window = HWND(WINDOW.with(|w| w.replace(0)) as *mut _);
    if window.is_invalid() {
        return;
    }
    // SAFETY: plain Win32 calls on the main thread, with this process's window.
    unsafe {
        let data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: ICON_ID,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        let _ = DestroyWindow(window);
    }
}

/// Every Windows has a notification area.
pub fn available() -> bool {
    true
}

/// Puts the icon in the notification area, with Nimbra's name as its tip.
unsafe fn add_icon(window: HWND) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        // SAFETY: the caller's; a small icon from nimbra.exe's own (build.rs).
        hIcon: unsafe { app_icon() },
        ..Default::default()
    };
    for (to, from) in data.szTip.iter_mut().zip("Nimbra".encode_utf16()) {
        *to = from;
    }
    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    // SAFETY: the caller's.
    unsafe {
        if !Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
            return false;
        }
        // Version 4: the icon's window hears of clicks as WM_CONTEXTMENU and the like.
        let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
    }
    true
}

/// nimbra.exe's icon at the small icon size, as the taskbar shows it (resource 1, set by
/// build.rs). None when the exe has none (a build without the SDK's tools).
unsafe fn app_icon() -> HICON {
    // SAFETY: the caller's; plain Win32 calls.
    unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            return HICON::default();
        };
        LoadImageW(
            Some(module.into()),
            PCWSTR(1 as *const u16),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        )
        .map(|handle| HICON(handle.0))
        .unwrap_or_default()
    }
}

/// The menu at the pointer; what was picked.
unsafe fn show_menu(window: HWND, anchor: WPARAM) {
    let picked = LABELS.with(|labels| {
        let labels = labels.borrow();
        let labels = labels.as_ref()?;
        // SAFETY: plain Win32 calls on the main thread, with this process's window.
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            let _ = AppendMenuW(menu, MF_STRING, OPEN, &HSTRING::from(labels.open.as_str()));
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                CHECK,
                &HSTRING::from(labels.check.as_str()),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(menu, MF_STRING, QUIT, &HSTRING::from(labels.quit.as_str()));
            // Version 4 gives where the menu belongs (by the icon, for the keyboard too) in
            // wparam's two words; the pointer when it gives none.
            let mut at = POINT {
                x: (anchor.0 & 0xffff) as u16 as i16 as i32,
                y: ((anchor.0 >> 16) & 0xffff) as u16 as i16 as i32,
            };
            if anchor.0 == 0 {
                let _ = GetCursorPos(&mut at);
            }
            // The menu closes on a click elsewhere only while its window is in front.
            let _ = SetForegroundWindow(window);
            let picked = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                at.x,
                at.y,
                None,
                window,
                None,
            );
            let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(menu);
            Some(picked.0 as usize)
        }
    });
    let clicked = match picked {
        Some(OPEN) => Clicked::Open,
        Some(CHECK) => Clicked::Check,
        Some(QUIT) => Clicked::Quit,
        _ => return,
    };
    post(Event::Tray(clicked));
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == CALLBACK {
        // Version 4: the event is in the low word.
        match (lparam.0 & 0xffff) as u32 {
            // A click, or Enter or Space on the icon from the keyboard.
            WM_LBUTTONUP | NIN_KEYSELECT => post(Event::Tray(Clicked::Open)),
            // SAFETY: on the main thread, with this window.
            WM_CONTEXTMENU => unsafe { show_menu(window, wparam) },
            _ => {}
        }
        return LRESULT(0);
    }
    if message != 0 && message == TASKBAR_CREATED.with(Cell::get) {
        // SAFETY: on the main thread, with this window.
        unsafe { add_icon(window) };
        return LRESULT(0);
    }
    // SAFETY: the window's own messages, passed on.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
