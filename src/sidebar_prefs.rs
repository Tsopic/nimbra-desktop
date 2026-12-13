//! The sidebar's preferences that only the desktop app has, kept in `sidebar.json` in the
//! data folder (the mailboxes it hides are in the shared settings, `sidebar_hidden`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SidebarPrefs {
    /// A section with hidden mailboxes ends with a row saying how many ("4 hidden"), to
    /// show them for now. Off, they come back from Settings › Appearance › Sidebar, or a
    /// right-click on the row while it is there.
    pub hidden_row: bool,
}

impl Default for SidebarPrefs {
    fn default() -> Self {
        SidebarPrefs { hidden_row: true }
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("sidebar.json")
}

/// The saved preferences; the defaults where none are saved (or the file isn't understood).
pub fn load() -> SidebarPrefs {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> SidebarPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Saves them off the main thread, written whole or not at all.
pub fn save(prefs: SidebarPrefs) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    std::thread::spawn(move || {
        let partial = path.with_extension("json.partial");
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| serde_json::to_vec(&prefs).map_err(std::io::Error::other))
            .and_then(|json| std::fs::write(&partial, json))
            .and_then(|()| std::fs::rename(&partial, &path));
        if written.is_err() {
            eprintln!("nimbra: could not save the sidebar's preferences");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hidden_row_shows_unless_turned_off() {
        assert!(SidebarPrefs::default().hidden_row);
        assert!(parse(b"{}").hidden_row);
        assert!(!parse(br#"{"hidden_row":false}"#).hidden_row);
        assert!(parse(b"not json").hidden_row);
    }
}
