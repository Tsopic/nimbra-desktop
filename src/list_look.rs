//! How the message list is laid out (Settings › Appearance): beside the reading pane or
//! across the window (no split), how tall its rows are, what sets them apart, and whether
//! the inbox lists its starred threads first. Kept next to the settings.

use serde::{Deserialize, Serialize};

/// How tall a list row is: Default has the sender above the subject. Comfortable and
/// Compact bring them closer beside the reading pane, and put a row on one line with no
/// split (`RowText::with_density`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    #[default]
    Default,
    Comfortable,
    Compact,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Default, Density::Comfortable, Density::Compact];
}

/// What sets a message apart from the one above it: only the gap, a line in the gap, or a
/// faint background behind every other one. None of them moves a row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Separation {
    #[default]
    None,
    Lines,
    Stripes,
}

impl Separation {
    pub const ALL: [Separation; 3] = [Separation::None, Separation::Lines, Separation::Stripes];
}

/// What Inbox zero shows over its horizon: the sun or the moon where the clock puts it, or
/// the Classic "Inbox zero." headline in the serif, with the line of the day in its italic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ZeroLook {
    #[default]
    Daylight,
    Classic,
}

/// A look a later version added reads as the sun and the moon, so the rest of the layout
/// kept beside it stays as it was.
impl<'de> Deserialize<'de> for ZeroLook {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(from)?.as_str() {
            "classic" => ZeroLook::Classic,
            _ => ZeroLook::Daylight,
        })
    }
}

impl ZeroLook {
    pub const ALL: [ZeroLook; 2] = [ZeroLook::Daylight, ZeroLook::Classic];
}

/// How a combined row of duplicate copies counts as unread (`ListLook::duplicate_unread`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DuplicateUnread {
    /// A combined row is unread while any copy is unread.
    #[default]
    AnyUnread,
    /// A combined row is read once any copy is read.
    AnyRead,
}

/// An option a later version added reads as `AnyUnread`, so the rest of the layout kept
/// beside it stays as it was.
impl<'de> Deserialize<'de> for DuplicateUnread {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Ok(match String::deserialize(from)?.as_str() {
            "anyread" => DuplicateUnread::AnyRead,
            _ => DuplicateUnread::AnyUnread,
        })
    }
}

fn yes() -> bool {
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListLook {
    /// The list across the window; an opened conversation takes its place until Esc.
    pub no_split: bool,
    pub density: Density,
    pub separation: Separation,
    /// Inbox type: the inbox's starred threads in a section of their own, above the rest.
    pub starred_first: bool,
    /// In a list of several accounts, each row marked with its account's colour.
    pub account_colors: bool,
    /// Unread mail bolder, read mail quieter and the unread dot larger.
    pub unread_stand_out: bool,
    /// With the subject on its own line, the start of the email on two lines under it, in
    /// the height one took (`RowText::with_two_line_preview`).
    pub two_line_preview: bool,
    /// What Inbox zero shows: the list's empty inbox, in every account and All inboxes.
    pub zero: ZeroLook,
    /// Combine identical messages across accounts into one row in cross-account views. On
    /// unless turned off (files kept before it too).
    #[serde(default = "yes")]
    pub deduplicate_mail: bool,
    /// When duplicate copies across accounts share one row, whether it counts as unread
    /// while any copy is unread or as read once any copy is read.
    pub duplicate_unread: DuplicateUnread,
}

impl Default for ListLook {
    fn default() -> Self {
        Self {
            no_split: false,
            density: Density::default(),
            separation: Separation::default(),
            starred_first: false,
            account_colors: false,
            unread_stand_out: false,
            two_line_preview: false,
            zero: ZeroLook::default(),
            deduplicate_mail: true,
            duplicate_unread: DuplicateUnread::default(),
        }
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("list.json")
}

pub fn load() -> ListLook {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Blocking: call it off the main thread.
pub fn save(look: ListLook) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let written = serde_json::to_vec(&look)
        .map_err(std::io::Error::other)
        .and_then(|json| crate::folders::write_whole(&path, &json));
    if written.is_err() {
        eprintln!("nimbra: could not save the list's layout");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_older_file_reads_as_the_split_list() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert_eq!(none, ListLook::default());
        assert!(!none.no_split);
        let kept: ListLook =
            serde_json::from_str(r#"{"no_split":true,"density":"compact"}"#).unwrap();
        assert!(kept.no_split);
        assert_eq!(kept.density, Density::Compact);
        assert!(!kept.starred_first);
        assert_eq!(kept.separation, Separation::None);
        let kept: ListLook = serde_json::from_str(r#"{"separation":"stripes"}"#).unwrap();
        assert_eq!(kept.separation, Separation::Stripes);
        // The calm list stays the default; each emphasis is its own choice.
        assert!(!none.two_line_preview && !none.account_colors);
        let kept: ListLook = serde_json::from_str(r#"{"two_line_preview":true}"#).unwrap();
        assert!(kept.two_line_preview && !kept.account_colors);
        let kept: ListLook = serde_json::from_str(r#"{"account_colors":true}"#).unwrap();
        assert!(kept.account_colors && !kept.two_line_preview);
        assert!(!none.unread_stand_out);
        let kept: ListLook =
            serde_json::from_str(r#"{"unread_stand_out":true,"account_colors":true}"#).unwrap();
        assert!(kept.account_colors && kept.unread_stand_out && !kept.two_line_preview);
    }

    #[test]
    fn inbox_zero_keeps_the_sun_and_moon_unless_classic_was_picked() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert_eq!(none.zero, ZeroLook::Daylight);
        let kept: ListLook = serde_json::from_str(r#"{"zero":"classic"}"#).unwrap();
        assert_eq!(kept.zero, ZeroLook::Classic);
        let again: ListLook = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        assert_eq!(again.zero, ZeroLook::Classic);
        // A look this version doesn't know leaves the rest of the layout as it was kept.
        let unknown: ListLook =
            serde_json::from_str(r#"{"zero":"aurora","no_split":true}"#).unwrap();
        assert_eq!(unknown.zero, ZeroLook::Daylight);
        assert!(unknown.no_split);
    }

    #[test]
    fn deduplication_defaults_on_and_round_trips() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert!(none.deduplicate_mail);
        assert_eq!(none.duplicate_unread, DuplicateUnread::AnyUnread);
        assert!(ListLook::default().deduplicate_mail);
        assert_eq!(
            ListLook::default().duplicate_unread,
            DuplicateUnread::AnyUnread
        );
        for mode in [DuplicateUnread::AnyUnread, DuplicateUnread::AnyRead] {
            let kept = ListLook {
                deduplicate_mail: false,
                duplicate_unread: mode,
                ..ListLook::default()
            };
            let json = serde_json::to_string(&kept).unwrap();
            let back: ListLook = serde_json::from_str(&json).unwrap();
            assert!(!back.deduplicate_mail);
            assert_eq!(back.duplicate_unread, mode);
        }
        assert_eq!(
            serde_json::to_string(&DuplicateUnread::AnyUnread).unwrap(),
            "\"anyunread\""
        );
        assert_eq!(
            serde_json::to_string(&DuplicateUnread::AnyRead).unwrap(),
            "\"anyread\""
        );
        // An unknown duplicate_unread value falls back to AnyUnread without disturbing other fields.
        let unknown: ListLook =
            serde_json::from_str(r#"{"duplicate_unread":"future","deduplicate_mail":false}"#)
                .unwrap();
        assert_eq!(unknown.duplicate_unread, DuplicateUnread::AnyUnread);
        assert!(!unknown.deduplicate_mail);
    }
}
