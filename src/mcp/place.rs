//! Where the app listens for assistants, and the greeting that opens each connection.
//! Shared word for word by the app (`mcp`) and the `nimbra-mcp` helper, which includes this
//! file: std only.
//!
//! After connecting, the helper sends `GREETING` and its `VERSION`; the app answers one
//! byte (`ACCEPTED` or a refusal) and then the connection carries MCP's stdio framing
//! (one JSON-RPC message a line) both ways.

use std::path::PathBuf;

pub const GREETING: &[u8; 4] = b"NMCP";
/// The helper's protocol. A helper copied out of the app (a `.mcpb`) may be older or newer
/// than the app it reaches: the app refuses one it does not know, with a clear answer.
pub const VERSION: u8 = 1;

pub const ACCEPTED: u8 = 0;
/// Assistants are turned off in Settings › Assistants MCP.
pub const TURNED_OFF: u8 = 1;
/// The helper speaks a version this app does not.
pub const UNKNOWN_VERSION: u8 = 2;
/// The user said no to this assistant, or nobody answered.
pub const NOT_ALLOWED: u8 = 3;
/// The process on the other end is not this user's, or not Nimbra's helper.
pub const NOT_TRUSTED: u8 = 4;

/// What a refusal means, for the helper to print.
#[allow(dead_code)]
pub fn refusal(code: u8) -> &'static str {
    match code {
        TURNED_OFF => {
            "assistants are turned off: turn them on in Nimbra › Settings › Assistants MCP"
        }
        UNKNOWN_VERSION => {
            "this helper doesn't match the installed Nimbra: update Nimbra, then reconnect the assistant"
        }
        NOT_ALLOWED => {
            "Nimbra didn't allow this assistant (it can be allowed in Settings › Assistants MCP)"
        }
        NOT_TRUSTED => "Nimbra didn't trust the process that connected",
        _ => "Nimbra refused the connection",
    }
}

/// Where the app listens. A development build takes another place from
/// `NIMBRA_MCP_SOCKET` (tests, and a second copy beside the installed app); a release never.
pub fn socket() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("NIMBRA_MCP_SOCKET") {
        return Some(PathBuf::from(path));
    }
    usual()
}

/// The socket's usual path. macOS: in the app's data folder (only this user's). Linux: in the
/// user's runtime folder, the app's own folder there under Flatpak (as `one_instance`).
/// Windows: a named pipe, named for the user (its access is limited to them).
#[cfg(target_os = "macos")]
fn usual() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(home.join("Library/Application Support/Nimbra/mcp.sock"))
}

#[cfg(target_os = "linux")]
fn usual() -> Option<PathBuf> {
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    if !runtime.is_absolute() {
        return None;
    }
    const APP_ID: &str = "com.riangle.nimbra";
    let folder = if std::path::Path::new("/.flatpak-info").exists() {
        runtime.join("app").join(APP_ID)
    } else {
        runtime.join(APP_ID)
    };
    Some(folder.join("mcp"))
}

#[cfg(target_os = "windows")]
fn usual() -> Option<PathBuf> {
    let user = std::env::var("USERNAME").ok()?;
    let user: String = user
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    Some(PathBuf::from(format!(r"\\.\pipe\Nimbra.MCP.{user}")))
}

/// Unix socket paths are capped (104 bytes on macOS, 108 on Linux, with the final NUL).
#[allow(dead_code)]
pub const MOST_PATH: usize = 103;
