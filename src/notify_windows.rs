//! New-mail notifications on Windows: toasts, as the Mac's banners are.
//!
//! - **Who they are from.** Windows shows a toast under the app it names (its AppUserModelID,
//!   the same id as the Mac app's bundle). An installed app has none of its own, so Nimbra
//!   names itself in the registry (this user's, `HKCU`) at start: its name and icon.
//! - **What a toast shows.** The sender and subject, the sender's picture in a circle where
//!   the app's icon would be, and the buttons picked in Settings, like the Mac's.
//! - **Clicks.** A toast and its buttons open a `nimbra:` link. Windows starts Nimbra with it.
//!   A second Nimbra hands it to the one running through a message-only window
//!   (`forward`), and the running one acts on it (`integration::Event::Notification`). The
//!   link carries a key kept in the app's folder, so a web page that opens a `nimbra:` link
//!   can do nothing with it.
//! - **Sound.** Windows plays an unpackaged app's toast only with its own sounds, so the
//!   toast is silent and Nimbra plays its chime itself, unless Windows says not to disturb.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{
    NotificationSetting, ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegSetKeyValueW};
use windows::Win32::UI::Shell::{
    QUNS_ACCEPTS_NOTIFICATIONS, SHQueryUserNotificationState,
    SetCurrentProcessExplicitAppUserModelID,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowExW,
    GetMessageW, GetWindowThreadProcessId, HWND_MESSAGE, MSG, RegisterClassW, SMTO_ABORTIFHUNG,
    SendMessageTimeoutW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COPYDATA, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::{ALERTS, Sender, TestStatus, about, action_of, buttons};

/// The id Windows knows Nimbra's toasts and taskbar button by: the Mac app's bundle id.
/// The installer's Start menu shortcut carries the same one (`windows/installer.iss`).
const APP_ID: &str = "com.riangle.nimbra";

/// The links a toast opens: `nimbra:notification?...`.
const SCHEME: &str = "nimbra";

/// The message-only window a second Nimbra hands its link to.
const LISTENER: PCWSTR = w!("Nimbra.Notifications");

/// Marks a `WM_COPYDATA` as a Nimbra link ("NIMB").
const LINK_MESSAGE: usize = 0x4e49_4d42;

/// The longest link taken: a key, an action and two ids.
const LINK_MAX: usize = 4096;

const MAIL_SOUND: &[u8] = include_bytes!("../assets/sounds/mail.wav");
const WELCOME_SOUND: &[u8] = include_bytes!("../assets/sounds/welcome.wav");
const ICON: &[u8] = include_bytes!("../assets/app-icon.png");

/// Sets Windows up for Nimbra's toasts, once: its name in the registry, the link that brings
/// a click back, and the window that takes one from a second Nimbra. A link Nimbra was
/// started with is acted on too.
pub fn show_while_active() {
    static SET: std::sync::Once = std::sync::Once::new();
    SET.call_once(|| {
        // SAFETY: sets this process's own id, before any window shows.
        if let Err(error) =
            unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_ID)) }
        {
            eprintln!("nimbra: app id not set ({error})");
        }
        register();
        listen();
        clear_old_pictures();
        if let Some(link) = launch_link() {
            take(&link);
        }
        read_settings(false);
    });
}

/// Windows asks nothing before an app's first toast: it is allowed until turned off in
/// Settings › System › Notifications.
pub fn request_permission() {}

/// Reads whether Windows lets Nimbra show toasts (Settings › System › Notifications).
pub fn read_settings(log: bool) {
    let allowed = notifier().as_ref().and_then(permission);
    if log {
        eprintln!("nimbra: notifications allowed={allowed:?}");
    }
}

fn permission(notifier: &ToastNotifier) -> Option<bool> {
    let setting = notifier
        .Setting()
        .map_err(|error| {
            eprintln!(
                "nimbra: cannot check notification permission ({:?})",
                error.code()
            );
        })
        .ok()?;
    let allowed = setting == NotificationSetting::Enabled;
    if ALERTS.swap(allowed, Ordering::Relaxed) != allowed {
        crate::integration::post(crate::integration::Event::BadgeSetting);
    }
    Some(allowed)
}

fn chime(sound: bool, permission: Option<bool>, accepts: impl FnOnce() -> bool) -> bool {
    sound && permission == Some(true) && accepts()
}

pub fn preview_sound() {
    play(MAIL_SOUND);
}

pub fn welcome_sound() {
    play(WELCOME_SOUND);
}

/// Plays a WAV from the app itself, cutting off the one playing.
fn play(sound: &'static [u8]) {
    // SAFETY: the bytes are a whole WAV, static, so they outlive the asynchronous play.
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(sound.as_ptr().cast()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

/// Shows a toast for `id` (see the module above `notify`). A toast already shown for the
/// same thread is replaced, not stacked.
pub fn show_from(id: &str, title: &str, body: &str, sound: bool, sender: Option<Sender<'_>>) {
    submit(id, title, body, sound, sender);
}

pub(super) fn submit(
    id: &str,
    title: &str,
    body: &str,
    sound: bool,
    sender: Option<Sender<'_>>,
) -> TestStatus {
    let Some(notifier) = notifier() else {
        return TestStatus::Failed;
    };
    let allowed = permission(&notifier);
    if allowed == Some(false) {
        return TestStatus::Blocked;
    }
    if allowed.is_none() && id == "test" {
        return TestStatus::Failed;
    }
    let about = about(id);
    let picture = sender
        .as_ref()
        .and_then(|sender| sender.picture)
        .and_then(picture_file);
    let xml = toast_xml(
        id,
        title,
        body,
        about.as_ref().is_some_and(|a| a.thread != "more"),
        picture.as_deref(),
    );
    let shown = (|| -> windows::core::Result<()> {
        let document = XmlDocument::new()?;
        document.LoadXml(&HSTRING::from(xml))?;
        let toast = ToastNotification::CreateToastNotification(&document)?;
        if let Some(about) = &about {
            toast.SetTag(&HSTRING::from(short_id(&about.thread)))?;
            toast.SetGroup(&HSTRING::from(group_of(about.account.as_deref())))?;
        }
        if id == "test" {
            toast.SetTag(&HSTRING::from("test"))?;
            toast.SetGroup(&HSTRING::from("nimbra-test"))?;
        }
        notifier.Show(&toast)
    })();
    match shown {
        Ok(()) => {
            if chime(sound, allowed, accepts_notifications) {
                play(MAIL_SOUND);
            }
            TestStatus::Accepted
        }
        Err(error) => {
            eprintln!("nimbra: notification not shown ({:?})", error.code());
            TestStatus::Failed
        }
    }
}

/// Takes a thread's toast out of the notification center (read, archived or deleted here).
pub fn withdraw(account: &str, thread: &str) {
    let removed = ToastNotificationManager::History().and_then(|history| {
        history.RemoveGroupedTagWithId(
            &HSTRING::from(short_id(thread)),
            &HSTRING::from(group_of(Some(account))),
            &HSTRING::from(APP_ID),
        )
    });
    // Nothing to take away is not worth a line.
    let _ = removed;
}

fn notifier() -> Option<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))
        .map_err(|error| eprintln!("nimbra: cannot create toast notifier ({:?})", error.code()))
        .ok()
}

/// Whether Windows is taking notifications now: not in a presentation, a full-screen game
/// or Do not disturb. The chime keeps quiet otherwise, and so do Nimbra's notices
/// (`popup::held_back`).
pub fn accepts_notifications() -> bool {
    // SAFETY: a plain query.
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| state == QUNS_ACCEPTS_NOTIFICATIONS)
}

/// The toast: sender and subject, the sender's picture, and on a thread's its buttons,
/// each a `nimbra:` link (see the module). Silent: the chime is played by `show_from`.
fn toast_xml(id: &str, title: &str, body: &str, actions: bool, picture: Option<&str>) -> String {
    let link = |action: &str| escape(&link(action, id));
    let mut xml = format!(
        "<toast launch=\"{}\" activationType=\"protocol\"><visual><binding template=\"ToastGeneric\">\
         <text hint-maxLines=\"1\">{}</text><text>{}</text>",
        link("open"),
        escape(title),
        escape(body),
    );
    if let Some(picture) = picture {
        xml.push_str(&format!(
            "<image placement=\"appLogoOverride\" hint-crop=\"circle\" src=\"{}\"/>",
            escape(picture)
        ));
    }
    xml.push_str("</binding></visual>");
    let buttons = if actions { buttons() } else { Vec::new() };
    if !buttons.is_empty() {
        xml.push_str("<actions>");
        for (action, label) in buttons {
            xml.push_str(&format!(
                "<action content=\"{}\" activationType=\"protocol\" arguments=\"{}\"/>",
                escape(&label),
                link(action),
            ));
        }
        xml.push_str("</actions>");
    }
    xml.push_str("<audio silent=\"true\"/></toast>");
    xml
}

/// Text made safe inside an XML element or a quoted attribute.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Control characters are not allowed in XML 1.0, but tabs and line breaks are.
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

/// The link for `action` on the toast `id`, with this user's key.
fn link(action: &str, id: &str) -> String {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("action", action)
        .append_pair("id", id)
        .append_pair("key", &key().unwrap_or_default())
        .finish();
    format!("{SCHEME}:notification?{query}")
}

/// A toast's tag or group: Windows takes at most 64 characters, so a longer id goes by a
/// hash of it (FNV-1a, stable from one version to the next).
fn short_id(id: &str) -> String {
    if id.chars().count() <= 64 {
        return id.to_string();
    }
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("h{hash:016x}")
}

fn group_of(account: Option<&str>) -> String {
    short_id(&format!("acct:{}", account.unwrap_or_default()))
}

/// The key a link must carry to be acted on: random, made once, kept in the app's folder
/// (which only this user can read), never shown.
fn key() -> Option<String> {
    static KEY: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    KEY.get_or_init(|| {
        let path = crate::folders::data_file("notification-key")?;
        if let Ok(kept) = std::fs::read_to_string(&path) {
            let kept = kept.trim();
            if kept.len() == 32 && kept.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Some(kept.to_string());
            }
        }
        let mut bytes = [0u8; 16];
        getrandom::getrandom(&mut bytes).ok()?;
        let made: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, &made).ok()?;
        Some(made)
    })
    .clone()
}

/// The `nimbra:` link this Nimbra was started with, if it was (a click on a toast while
/// Nimbra was not running, or the one a second Nimbra was started with).
pub fn launch_link() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|arg| arg.len() <= LINK_MAX && is_link(arg))
}

fn is_link(text: &str) -> bool {
    text.split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case(SCHEME))
}

/// Acts on a link: what it asks, if its key is this user's. Without the key, it only
/// brings Nimbra forward.
fn take(link: &str) {
    let event = parse(link, key().as_deref());
    crate::integration::post(event.unwrap_or(crate::integration::Event::OpenUrls(Vec::new())));
}

/// The event a link asks for, when it is well formed and carries `key`.
fn parse(link: &str, key: Option<&str>) -> Option<crate::integration::Event> {
    let url = url::Url::parse(link).ok()?;
    if !url.scheme().eq_ignore_ascii_case(SCHEME) || url.path() != "notification" {
        return None;
    }
    let (mut action, mut id, mut given) = (None, None, None);
    for (name, value) in url.query_pairs() {
        match name.as_ref() {
            "action" => action = Some(value.into_owned()),
            "id" => id = Some(value.into_owned()),
            "key" => given = Some(value.into_owned()),
            _ => {}
        }
    }
    let key = key.filter(|key| !key.is_empty())?;
    if !same(given?.as_bytes(), key.as_bytes()) {
        return None;
    }
    let about = about(&id?)?;
    Some(crate::integration::Event::Notification {
        account: about.account,
        thread: about.thread,
        action: action_of(action.as_deref().unwrap_or_default()),
    })
}

/// Compares in the same time whatever the bytes, so the key cannot be guessed piece by piece.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

/// Hands `link` to the Nimbra already running, letting it come to the front. False when
/// there is none to take it.
pub fn forward(link: &str) -> bool {
    let text: Vec<u16> = link.encode_utf16().collect();
    // SAFETY: plain Win32 calls; the data is valid for the length given until SendMessage
    // returns, which is when the receiver has copied it.
    unsafe {
        let Ok(listener) = FindWindowExW(Some(HWND_MESSAGE), None, LISTENER, PCWSTR::null()) else {
            return false;
        };
        let mut process = 0u32;
        GetWindowThreadProcessId(listener, Some(&mut process));
        if process != 0 {
            let _ = AllowSetForegroundWindow(process);
        }
        let data = COPYDATASTRUCT {
            dwData: LINK_MESSAGE,
            cbData: (text.len() * 2) as u32,
            lpData: text.as_ptr() as *mut _,
        };
        let mut answer = 0usize;
        let sent = SendMessageTimeoutW(
            listener,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const COPYDATASTRUCT as isize),
            SMTO_ABORTIFHUNG,
            5000,
            Some(&mut answer),
        );
        sent.0 != 0 && answer == 1
    }
}

/// The message-only window, on a thread of its own, that takes links from a second Nimbra.
fn listen() {
    std::thread::spawn(|| {
        // SAFETY: a window class and a message-only window of this thread's own, and its
        // message loop, for as long as the app runs.
        unsafe {
            let Ok(module) = GetModuleHandleW(None) else {
                return;
            };
            let class = WNDCLASSW {
                lpfnWndProc: Some(listener_proc),
                hInstance: module.into(),
                lpszClassName: LISTENER,
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return;
            }
            if CreateWindowExW(
                WINDOW_EX_STYLE(0),
                LISTENER,
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(module.into()),
                None,
            )
            .is_err()
            {
                return;
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                DispatchMessageW(&message);
            }
        }
    });
}

unsafe extern "system" fn listener_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_COPYDATA {
        // SAFETY: Windows passes a COPYDATASTRUCT valid until this returns; its bytes are
        // copied out first, and only a link's worth.
        let link = unsafe {
            let data = lparam.0 as *const COPYDATASTRUCT;
            if data.is_null() || (*data).dwData != LINK_MESSAGE || (*data).lpData.is_null() {
                return LRESULT(0);
            }
            let units = (*data).cbData as usize / 2;
            if units > LINK_MAX {
                return LRESULT(0);
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(
                (*data).lpData as *const u16,
                units,
            ))
        };
        if !is_link(&link) {
            return LRESULT(0);
        }
        take(&link);
        return LRESULT(1);
    }
    // SAFETY: every other message goes to Windows' own handling.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Names Nimbra to Windows for this user: its toasts' name and icon, and the `nimbra:` link
/// that brings a click back to this copy of Nimbra.
fn register() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe = exe.to_string_lossy();
    let app = format!("Software\\Classes\\AppUserModelId\\{APP_ID}");
    set(&app, "DisplayName", "Nimbra");
    if let Some(icon) = icon_file() {
        set(&app, "IconUri", &icon.to_string_lossy());
    }
    let scheme = format!("Software\\Classes\\{SCHEME}");
    set(&scheme, "", "URL:Nimbra");
    set(&scheme, "URL Protocol", "");
    set(
        &format!("{scheme}\\DefaultIcon"),
        "",
        &format!("\"{exe}\",0"),
    );
    set(
        &format!("{scheme}\\shell\\open\\command"),
        "",
        &format!("\"{exe}\" \"%1\""),
    );
}

/// Writes one text value under `HKEY_CURRENT_USER` (the key made if needed); `""` is the
/// key's default value.
fn set(key: &str, name: &str, value: &str) {
    let data: Vec<u16> = value.encode_utf16().chain(Some(0)).collect();
    let name = (!name.is_empty()).then(|| HSTRING::from(name));
    // SAFETY: the strings and the data live through the call; the size is in bytes.
    let written = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            name.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr())),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    };
    if written.is_err() {
        eprintln!("nimbra: could not register notifications ({})", written.0);
    }
}

/// The app's icon as a file, for the toasts' header (written again when it changes).
fn icon_file() -> Option<PathBuf> {
    let path = crate::folders::cache()?.join("nimbra-icon.png");
    if std::fs::read(&path).ok().as_deref() != Some(ICON) {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, ICON).ok()?;
    }
    Some(path)
}

/// Where senders' pictures wait for their toasts: Windows reads a toast's image from a file.
fn pictures_folder() -> Option<PathBuf> {
    crate::folders::cache().map(|cache| cache.join("notification-pictures"))
}

/// The picture as a file (named after its contents, so the same one is written once), as
/// the link a toast takes. None when it is not a PNG, JPEG or GIF or cannot be written.
fn picture_file(picture: &[u8]) -> Option<String> {
    use sha2::Digest;
    let extension = match picture {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xff, 0xd8, ..] => "jpg",
        [b'G', b'I', b'F', ..] => "gif",
        _ => return None,
    };
    let digest = sha2::Sha256::digest(picture);
    let name: String = digest.iter().take(12).map(|b| format!("{b:02x}")).collect();
    let folder = pictures_folder()?;
    let path = folder.join(format!("{name}.{extension}"));
    if !path.exists() {
        std::fs::create_dir_all(&folder).ok()?;
        std::fs::write(&path, picture).ok()?;
    }
    url::Url::from_file_path(&path).ok().map(String::from)
}

/// Pictures of toasts more than two days old: Windows has let those toasts go by then.
fn clear_old_pictures() {
    let Some(entries) = pictures_folder().and_then(|folder| std::fs::read_dir(folder).ok()) else {
        return;
    };
    let old = std::time::Duration::from_secs(2 * 24 * 60 * 60);
    for entry in entries.flatten() {
        let stale = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > old);
        if stale {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integration::{Event, NoteAction};

    #[test]
    fn a_chime_requires_current_permission_and_an_available_desktop() {
        for permission in [None, Some(false)] {
            assert!(!chime(true, permission, || panic!("already blocked")));
        }
        assert!(!chime(false, Some(true), || true));
        assert!(!chime(true, Some(true), || false));
        assert!(chime(true, Some(true), || true));
    }

    #[test]
    fn a_test_click_cannot_act_on_a_message() {
        assert!(
            parse(
                "nimbra:notification?action=archive&id=test&key=k1",
                Some("k1")
            )
            .is_none()
        );
    }

    #[test]
    fn a_link_with_the_key_names_the_thread_and_the_action() {
        let link = format!(
            "nimbra:notification?{}",
            url::form_urlencoded::Serializer::new(String::new())
                .append_pair("action", "archive")
                .append_pair("id", "acct:me@example.com:18c2f")
                .append_pair("key", "k1")
                .finish()
        );
        let Some(Event::Notification {
            account,
            thread,
            action,
        }) = parse(&link, Some("k1"))
        else {
            panic!("the link was not taken");
        };
        assert_eq!(account.as_deref(), Some("me@example.com"));
        assert_eq!(thread, "18c2f");
        assert_eq!(action, NoteAction::Archive);
    }

    #[test]
    fn a_link_without_the_right_key_does_nothing() {
        let link = "nimbra:notification?action=archive&id=acct%3Aa%3At&key=wrong";
        assert!(parse(link, Some("k1")).is_none());
        assert!(
            parse(
                "nimbra:notification?action=archive&id=acct%3Aa%3At",
                Some("k1")
            )
            .is_none()
        );
        assert!(parse("nimbra:notification?action=open&id=t&key=", None).is_none());
        assert!(parse("https://example.com/notification?key=k1", Some("k1")).is_none());
    }

    #[test]
    fn the_toast_escapes_what_the_mail_says() {
        let xml = toast_xml("acct:a:t", "Ann <ann@x>", "Q&A \"today\"", true, None);
        assert!(xml.contains("Ann &lt;ann@x&gt;"));
        assert!(xml.contains("Q&amp;A &quot;today&quot;"));
        assert!(xml.contains("content=\"Archive\""));
        assert!(!toast_xml("acct:a:more", "Nimbra", "2 more", false, None).contains("<actions>"));
    }

    #[test]
    fn long_ids_fit_a_toast_tag() {
        assert_eq!(short_id("18c2f"), "18c2f");
        let long = "x".repeat(80);
        assert_eq!(short_id(&long).len(), 17);
        assert_eq!(short_id(&long), short_id(&long));
    }
}
