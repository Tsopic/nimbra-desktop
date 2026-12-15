//! Whether WebKit's sandbox can run here, asked once before WPE WebKit starts.
//!
//! WPE WebKit's 2.0 API always runs its web and network processes in bubblewrap, with the
//! system's `/usr/bin/bwrap` and `/usr/bin/xdg-dbus-proxy`, and when it can't start them
//! it aborts the app. So the app tries first: both programs there, and a bubblewrap
//! that can make its namespaces (Ubuntu 24.04 and newer allow them only to programs with an
//! AppArmor profile that says so: the .deb installs one). If it can't, WPE WebKit is not
//! used: emails show in Nimbra's own reader and messages are written in the plain editor.
//! The sandbox is never turned off: mail is untrusted.
//!
//! Inside Flatpak WebKit runs its processes through `flatpak-spawn` instead, so there is
//! nothing to ask. Nor when whoever started the app turned WebKit's sandbox off themselves
//! (`WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS`, as CI's AppImage check does in containers
//! that can't make namespaces): the app never sets it.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The programs WebKit runs its sandbox with, at the paths it was built with.
const PROGRAMS: [&str; 2] = ["/usr/bin/bwrap", "/usr/bin/xdg-dbus-proxy"];

/// How long bubblewrap may take to run `true` before it is taken as not working.
const PATIENCE: Duration = Duration::from_secs(3);

/// Whether WPE WebKit can start its processes; `Err` says why not, for the log.
pub fn check() -> Result<(), String> {
    let unsandboxed = std::env::var_os("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS")
        .is_some_and(|value| !value.is_empty() && value != "0");
    if unsandboxed {
        eprintln!(
            "nimbra: WebKit's sandbox was turned off (WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS)"
        );
    }
    decide(
        Path::new("/.flatpak-info").exists() || unsandboxed,
        |path| Path::new(path).exists(),
        try_bwrap,
    )
}

/// The decision, from what is known about the system: whether WebKit needs the system's
/// bubblewrap at all (`needless`: inside Flatpak, or its sandbox turned off), whether a
/// program is there (`exists`), and how a bubblewrap run went (`run`, asked last and only
/// when both programs are there).
fn decide(
    needless: bool,
    exists: impl Fn(&str) -> bool,
    run: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if needless {
        return Ok(());
    }
    if let Some(missing) = PROGRAMS.iter().find(|program| !exists(program)) {
        return Err(format!("{missing} is missing"));
    }
    run().map_err(|why| format!("bubblewrap can't run ({why})"))
}

/// Runs `true` in a bubblewrap sandbox much as WebKit's (every namespace new), waiting at
/// most `PATIENCE`.
fn try_bwrap() -> Result<(), String> {
    let mut child = Command::new(PROGRAMS[0])
        .args([
            "--ro-bind",
            "/",
            "/",
            "--unshare-all",
            "--die-with-parent",
            "true",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => {
                let mut said = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    use std::io::Read as _;
                    let _ = stderr.read_to_string(&mut said);
                }
                let said = said.lines().next().unwrap_or_default().trim().to_string();
                return Err(if said.is_empty() {
                    status.to_string()
                } else {
                    said
                });
            }
            Ok(None) if started.elapsed() < PATIENCE => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("it did not finish".into());
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatpak_or_an_unsandboxed_webkit_needs_no_bubblewrap() {
        let ran = std::cell::Cell::new(false);
        let decided = decide(
            true,
            |_| false,
            || {
                ran.set(true);
                Err("no".into())
            },
        );
        assert_eq!(decided, Ok(()));
        assert!(!ran.get());
    }

    #[test]
    fn a_missing_program_says_which_without_running_bubblewrap() {
        let ran = std::cell::Cell::new(false);
        let run = || {
            ran.set(true);
            Ok(())
        };
        let decided = decide(false, |path| path != "/usr/bin/xdg-dbus-proxy", run);
        assert_eq!(decided, Err("/usr/bin/xdg-dbus-proxy is missing".into()));
        assert_eq!(
            decide(false, |_| false, || Ok(())),
            Err("/usr/bin/bwrap is missing".into())
        );
        assert!(!ran.get());
    }

    #[test]
    fn bubblewrap_decides_once_both_programs_are_there() {
        assert_eq!(decide(false, |_| true, || Ok(())), Ok(()));
        assert_eq!(
            decide(
                false,
                |_| true,
                || Err("bwrap: setting up uid map: Permission denied".into())
            ),
            Err("bubblewrap can't run (bwrap: setting up uid map: Permission denied)".into())
        );
    }
}
