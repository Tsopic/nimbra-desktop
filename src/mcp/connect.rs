//! Connecting an assistant: the command that starts the helper, as each app's settings
//! want it, and writing it into the settings files of the apps that keep one (Claude
//! Desktop, Cursor). A settings file is changed only by adding Nimbra's entry: every other
//! server and setting stays, and a file Nimbra can't read is left alone.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

/// The name assistants know Nimbra's server by (`mcp__nimbra__search_threads`).
pub const NAME: &str = "nimbra";

/// The program and its arguments that start the helper on this installation.
pub fn command() -> Option<(String, Vec<String>)> {
    // Flatpak: the helper is inside the sandbox, started through flatpak.
    #[cfg(target_os = "linux")]
    if Path::new("/.flatpak-info").exists() {
        return Some((
            "flatpak".into(),
            vec![
                "run".into(),
                "--command=nimbra-mcp".into(),
                crate::freedesktop::APP_ID.into(),
            ],
        ));
    }
    let exe = std::env::current_exe().ok()?;
    // An AppImage runs from a folder that moves each launch: its own path stays.
    #[cfg(target_os = "linux")]
    if let Some(image) = std::env::var_os("APPIMAGE") {
        return Some((
            PathBuf::from(image).to_string_lossy().into_owned(),
            vec!["--mcp".into()],
        ));
    }
    let name = if cfg!(windows) {
        "nimbra-mcp.exe"
    } else {
        "nimbra-mcp"
    };
    let helper = exe.parent()?.join(name);
    Some((helper.to_string_lossy().into_owned(), Vec::new()))
}

/// The command as one line for a terminal, each part quoted when it needs to be.
pub fn command_line() -> Option<String> {
    let (program, args) = command()?;
    Some(
        std::iter::once(program)
            .chain(args)
            .map(|part| quoted(&part))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// Claude Code's command to add Nimbra for every project of the user's.
pub fn claude_code() -> Option<String> {
    Some(format!(
        "claude mcp add --scope user {NAME} -- {}",
        command_line()?
    ))
}

fn quoted(part: &str) -> String {
    if part
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-=:".contains(c))
    {
        part.to_string()
    } else {
        format!("'{}'", part.replace('\'', r"'\''"))
    }
}

/// An app whose settings file lists MCP servers under `mcpServers`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    ClaudeDesktop,
    Cursor,
}

impl App {
    pub fn settings_file(self) -> Option<PathBuf> {
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
            .map(PathBuf::from)?;
        match self {
            App::ClaudeDesktop => {
                #[cfg(target_os = "macos")]
                return Some(
                    home.join("Library/Application Support/Claude/claude_desktop_config.json"),
                );
                #[cfg(target_os = "windows")]
                return std::env::var_os("APPDATA")
                    .map(|dir| PathBuf::from(dir).join("Claude/claude_desktop_config.json"));
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                return Some(home.join(".config/Claude/claude_desktop_config.json"));
            }
            App::Cursor => Some(home.join(".cursor/mcp.json")),
        }
    }

    /// Whether the app keeps its settings here (it is installed and has been opened).
    pub fn present(self) -> bool {
        self.settings_file()
            .and_then(|file| file.parent().map(Path::to_path_buf))
            .is_some_and(|folder| folder.is_dir())
    }

    /// Whether Nimbra is in its settings now.
    pub fn connected(self) -> bool {
        self.settings_file()
            .and_then(|file| std::fs::read(file).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .is_some_and(|settings| settings["mcpServers"].get(NAME).is_some())
    }

    /// Adds Nimbra to its settings (or brings its entry up to date). Blocking.
    pub fn connect(self) -> Result<(), String> {
        let file = self.settings_file().ok_or("no home folder")?;
        let (program, args) = command().ok_or("can't tell where Nimbra is installed")?;
        add_server(&file, &program, &args)
    }

    /// Takes Nimbra out of its settings. Blocking.
    pub fn disconnect(self) -> Result<(), String> {
        let file = self.settings_file().ok_or("no home folder")?;
        remove_server(&file)
    }
}

/// Writes `mcpServers.nimbra` into the JSON settings at `file`, keeping the rest.
fn add_server(file: &Path, program: &str, args: &[String]) -> Result<(), String> {
    let mut settings = read(file)?;
    let servers = settings
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(servers) = servers.as_object_mut() else {
        return Err(format!(
            "{} has mcpServers that isn't a list of servers",
            file.display()
        ));
    };
    servers.insert(NAME.into(), json!({ "command": program, "args": args }));
    write(file, &Value::Object(settings))
}

fn remove_server(file: &Path) -> Result<(), String> {
    if !file.exists() {
        return Ok(());
    }
    let mut settings = read(file)?;
    if let Some(servers) = settings
        .get_mut("mcpServers")
        .and_then(Value::as_object_mut)
    {
        servers.remove(NAME);
    }
    write(file, &Value::Object(settings))
}

/// The settings as they are; none yet is empty. One that isn't JSON is never overwritten.
fn read(file: &Path) -> Result<Map<String, Value>, String> {
    match std::fs::read(file) {
        Ok(bytes) if bytes.iter().all(u8::is_ascii_whitespace) => Ok(Map::new()),
        Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
            Ok(Value::Object(map)) => Ok(map),
            _ => Err(format!(
                "{} isn't settings Nimbra can read, so it was left as it is",
                file.display()
            )),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(error) => Err(format!("{}: {error}", file.display())),
    }
}

/// Written whole or not at all: a new file beside it, then renamed over it.
fn write(file: &Path, settings: &Value) -> Result<(), String> {
    let folder = file.parent().ok_or("no folder")?;
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let partial = file.with_extension("json.nimbra-partial");
    std::fs::write(&partial, text + "\n").map_err(|e| e.to_string())?;
    std::fs::rename(&partial, file).map_err(|e| {
        let _ = std::fs::remove_file(&partial);
        e.to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("nimbra-connect-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("settings.json")
    }

    #[test]
    fn adding_keeps_every_other_server_and_setting() {
        let file = temp("keeps");
        std::fs::write(
            &file,
            r#"{"theme": "dark", "mcpServers": {"github": {"command": "gh"}}}"#,
        )
        .unwrap();
        add_server(
            &file,
            "/Applications/Nimbra.app/Contents/MacOS/nimbra-mcp",
            &[],
        )
        .unwrap();
        let settings: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(settings["theme"], "dark");
        assert_eq!(settings["mcpServers"]["github"]["command"], "gh");
        assert_eq!(
            settings["mcpServers"]["nimbra"]["command"],
            "/Applications/Nimbra.app/Contents/MacOS/nimbra-mcp"
        );
        remove_server(&file).unwrap();
        let settings: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert!(settings["mcpServers"].get("nimbra").is_none());
        assert_eq!(settings["mcpServers"]["github"]["command"], "gh");
    }

    #[test]
    fn a_file_that_is_not_json_is_left_alone() {
        let file = temp("broken");
        std::fs::write(&file, "{ not json").unwrap();
        assert!(add_server(&file, "x", &[]).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{ not json");
    }

    #[test]
    fn a_missing_file_is_made() {
        let file = temp("missing");
        add_server(&file, "x", &["--mcp".into()]).unwrap();
        let settings: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(settings["mcpServers"]["nimbra"]["args"][0], "--mcp");
    }

    #[test]
    fn a_path_with_spaces_is_quoted_for_the_terminal() {
        assert_eq!(quoted("/a/b"), "/a/b");
        assert_eq!(quoted("/My Apps/Nimbra"), "'/My Apps/Nimbra'");
        assert_eq!(quoted("it's"), r"'it'\''s'");
    }
}
