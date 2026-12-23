//! Finding an installed CLI (`claude`, `codex`, `agy`) without a shell: the path the user set, the
//! absolute folders on PATH, then where their installers put them. An app opened from the
//! Dock or a launcher gets a short PATH, so the usual install folders are looked in too.
//! Relative PATH entries are skipped, so the current folder is never searched.

use std::path::{Path, PathBuf};

/// The program named `name`, if it is installed where Nimbra looks.
pub fn find(name: &str, set_by_user: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = set_by_user {
        return (path.is_absolute() && runnable(path)).then(|| path.to_path_buf());
    }
    let file = file_name(name);
    folders()
        .into_iter()
        .map(|folder| folder.join(&file))
        .find(|path| runnable(path))
}

fn file_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// Where to look, in order, without duplicates: PATH's absolute entries, then install
/// folders.
pub fn folders() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let path = std::env::var_os("PATH").unwrap_or_default();
    for folder in std::env::split_paths(&path) {
        if folder.is_absolute() && !out.contains(&folder) {
            out.push(folder);
        }
    }
    for folder in install_folders() {
        if folder.is_absolute() && !out.contains(&folder) {
            out.push(folder);
        }
    }
    out
}

fn install_folders() -> Vec<PathBuf> {
    let home = home();
    let mut out = Vec::new();
    if let Some(home) = &home {
        // Claude Code's native installer, then npm, Bun, Volta and pnpm.
        out.push(home.join(".local/bin"));
        out.push(home.join(".claude/local"));
        out.push(home.join(".npm-global/bin"));
        out.push(home.join(".bun/bin"));
        out.push(home.join(".volta/bin"));
        out.push(home.join("Library/pnpm"));
        out.push(home.join(".local/share/pnpm"));
    }
    if cfg!(target_os = "macos") {
        out.push(PathBuf::from("/opt/homebrew/bin"));
        out.push(PathBuf::from("/usr/local/bin"));
    }
    if cfg!(target_os = "linux") {
        out.push(PathBuf::from("/usr/local/bin"));
        out.push(PathBuf::from("/usr/bin"));
        if let Some(home) = &home {
            out.push(home.join(".linuxbrew/bin"));
        }
        out.push(PathBuf::from("/home/linuxbrew/.linuxbrew/bin"));
    }
    if cfg!(windows) {
        if let Some(home) = &home {
            out.push(home.join(".local\\bin"));
        }
        if let Some(roaming) = std::env::var_os("APPDATA") {
            // Claude Code from npm: npm's own folder has only a script that starts this one.
            out.push(
                PathBuf::from(roaming).join("npm\\node_modules\\@anthropic-ai\\claude-code\\bin"),
            );
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let local = PathBuf::from(local);
            out.push(local.join("Programs\\OpenAI\\Codex\\bin"));
            // Antigravity's installer.
            out.push(local.join("agy\\bin"));
        }
    }
    out
}

pub fn home() -> Option<PathBuf> {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

#[cfg(unix)]
fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn runnable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.is_file())
        .unwrap_or(false)
}

/// PATH for the CLI's own process: the folder it's in first (an npm install's `#!/usr/bin/env
/// node` needs node, which sits beside it), then where Nimbra looked.
pub fn child_path(program: &Path) -> std::ffi::OsString {
    let mut list: Vec<PathBuf> = Vec::new();
    if let Some(parent) = program.parent() {
        list.push(parent.to_path_buf());
    }
    for folder in folders() {
        if !list.contains(&folder) {
            list.push(folder);
        }
    }
    std::env::join_paths(list).unwrap_or_default()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn user_path_must_be_absolute_and_runnable() {
        assert_eq!(find("claude", Some(Path::new("claude"))), None);
        let dir = std::env::temp_dir().join(format!("nimbra-locate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("fake-cli");
        std::fs::write(&program, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(find("x", Some(&program)), None, "not executable");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(find("x", Some(&program)), Some(program.clone()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn folders_are_absolute() {
        assert!(folders().iter().all(|f| f.is_absolute()));
    }

    #[test]
    fn child_path_starts_beside_the_program() {
        let path = child_path(Path::new("/opt/tools/bin/claude"));
        let first = std::env::split_paths(&path).next().unwrap();
        assert_eq!(first, PathBuf::from("/opt/tools/bin"));
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;

    #[test]
    fn claude_code_from_npm_is_looked_for() {
        let roaming = PathBuf::from(std::env::var_os("APPDATA").unwrap());
        let folder = roaming.join("npm\\node_modules\\@anthropic-ai\\claude-code\\bin");
        assert!(folders().contains(&folder));
    }
}
