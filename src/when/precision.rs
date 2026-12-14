//! Precision for mail timestamps. A reminder or appointment picked to the minute
//! stays at that precision, even when messages show seconds.
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Precision {
    #[default]
    System,
    Minutes,
    Seconds,
}

impl Precision {
    pub const ALL: [Self; 3] = [Self::System, Self::Minutes, Self::Seconds];

    fn seconds(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::Minutes => false,
            Self::Seconds => true,
        }
    }
}

static CHOICE: Mutex<Precision> = Mutex::new(Precision::System);
#[cfg(target_os = "linux")]
static TWELVE_HOUR: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "linux")]
pub(super) fn twelve_hour() -> bool {
    TWELVE_HOUR.load(Relaxed)
}

static SECONDS: AtomicBool = AtomicBool::new(false);

pub fn current() -> Precision {
    *CHOICE.lock().unwrap()
}

pub fn seconds() -> bool {
    SECONDS.load(Relaxed)
}

pub fn refresh() -> bool {
    let choice = current();
    #[cfg(target_os = "linux")]
    let (system, clock_changed) = {
        let (seconds, twelve) = desktop_clock();
        (seconds, TWELVE_HOUR.swap(twelve, Relaxed) != twelve)
    };
    #[cfg(not(target_os = "linux"))]
    let (system, clock_changed) = (choice == Precision::System && system_seconds(), false);
    let value = choice.seconds(system);
    SECONDS.swap(value, Relaxed) != value || clock_changed
}

pub fn set(value: Precision) {
    *CHOICE.lock().unwrap() = value;
    refresh();
}

pub fn restore() {
    let choice = crate::window_frame::kept()
        .then(|| crate::folders::data_file("timestamps.json"))
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    set(choice);
}

/// Read the latest choice under the write lock so rapid changes land in order.
pub fn save() {
    static WRITER: Mutex<()> = Mutex::new(());
    if !crate::window_frame::kept() {
        return;
    }
    let Some(path) = crate::folders::data_file("timestamps.json") else {
        return;
    };
    let _writer = WRITER.lock().unwrap();
    let tmp = path.with_extension("json.partial");
    if path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(&current()).map_err(std::io::Error::other))
        .and_then(|bytes| std::fs::write(&tmp, bytes))
        .and_then(|()| std::fs::rename(tmp, path))
        .is_err()
    {
        eprintln!("nimbra: could not save timestamp precision");
    }
}

#[cfg(target_os = "linux")]
fn desktop_clock() -> (bool, bool) {
    use gtk::gio::{Settings, SettingsSchemaSource, prelude::SettingsExt};
    let Some(schema) = SettingsSchemaSource::default()
        .and_then(|source| source.lookup("org.gnome.desktop.interface", true))
    else {
        return (false, false);
    };
    let prefs = Settings::new_full(&schema, None::<&gtk::gio::SettingsBackend>, None);
    (
        schema.has_key("clock-show-seconds") && prefs.boolean("clock-show-seconds"),
        schema.has_key("clock-format") && prefs.string("clock-format") == "12h",
    )
}

#[cfg(target_os = "windows")]
fn system_seconds() -> bool {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows::core::w;
    let mut value = 0u32;
    let mut size = std::mem::size_of_val(&value) as u32;
    // SAFETY: ask for one DWORD in a buffer of exactly that size.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced"),
            w!("ShowSecondsInSystemClock"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
    };
    result.is_ok() && value != 0
}

#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)]
fn system_seconds() -> bool {
    use objc::{
        class, msg_send,
        runtime::{BOOL, Object, YES},
        sel, sel_impl,
    };
    unsafe fn string(key: &std::ffi::CStr) -> *mut Object {
        unsafe { msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()] }
    }
    // SAFETY: read the Clock domain on the main thread. A missing key falls back
    // to the older menu bar clock pattern, then to the usual minute precision.
    unsafe {
        let defaults: *mut Object = msg_send![class!(NSUserDefaults), standardUserDefaults];
        let domain: *mut Object =
            msg_send![defaults, persistentDomainForName: string(c"com.apple.menuextra.clock")];
        let value: *mut Object = msg_send![domain, objectForKey: string(c"ShowSeconds")];
        if !value.is_null() && {
            let valid: BOOL = msg_send![value, respondsToSelector: sel!(boolValue)];
            valid == YES
        } {
            let yes: BOOL = msg_send![value, boolValue];
            return yes == YES;
        }
        let format: *mut Object = msg_send![domain, objectForKey: string(c"DateFormat")];
        if format.is_null() {
            return false;
        }
        let is_text: BOOL = msg_send![format, isKindOfClass: class!(NSString)];
        if is_text != YES {
            return false;
        }
        let ptr: *const std::ffi::c_char = msg_send![format, UTF8String];
        !ptr.is_null()
            && std::ffi::CStr::from_ptr(ptr)
                .to_bytes()
                .split(|c| *c == b'\'')
                .step_by(2)
                .any(|s| s.contains(&b's'))
    }
}

/// Format with the user's Windows regional preferences, including 12/24 hour
/// time and the placement of the AM/PM marker.
#[cfg(target_os = "windows")]
pub(super) fn windows_time(when: chrono::DateTime<chrono::Local>, seconds: bool) -> Option<String> {
    use chrono::Timelike;
    use windows::Win32::Foundation::SYSTEMTIME;
    use windows::Win32::Globalization::{GetTimeFormatEx, TIME_FORMAT_FLAGS, TIME_NOSECONDS};
    use windows::core::PCWSTR;
    let time = SYSTEMTIME {
        wHour: when.hour() as u16,
        wMinute: when.minute() as u16,
        wSecond: when.second() as u16,
        ..Default::default()
    };
    let mut buffer = [0u16; 128];
    let flags = if seconds {
        TIME_FORMAT_FLAGS(0)
    } else {
        TIME_NOSECONDS
    };
    // SAFETY: null selects the user's locale and format. The input and output
    // are valid for the duration of this call.
    let len = unsafe {
        GetTimeFormatEx(
            PCWSTR::null(),
            flags,
            Some(&time),
            PCWSTR::null(),
            Some(&mut buffer),
        )
    };
    (len > 1).then(|| String::from_utf16_lossy(&buffer[..len as usize - 1]))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overrides_are_independent_of_the_system_clock() {
        for system in [false, true] {
            assert_eq!(Precision::default().seconds(system), system);
            assert!(!Precision::Minutes.seconds(system));
            assert!(Precision::Seconds.seconds(system));
        }
    }

    #[test]
    fn saved_choices_round_trip_and_unknown_values_are_rejected() {
        for choice in Precision::ALL {
            let bytes = serde_json::to_vec(&choice).unwrap();
            assert_eq!(serde_json::from_slice::<Precision>(&bytes).unwrap(), choice);
        }
        assert!(serde_json::from_str::<Precision>(r#""hour""#).is_err());
    }
}
