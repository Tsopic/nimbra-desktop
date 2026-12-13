//! GPUI's own log (a window that cannot draw, a lost GPU, a missing GPU feature), printed to
//! stderr: its warnings and errors always, so a window that stops drawing says why in the
//! file below. Never mail content: GPUI logs about windows, input and drawing only, and only
//! its crates (`gpui*`) are printed by default. `NIMBRA_LOG=1` prints every crate's warnings
//! and errors, `NIMBRA_LOG=debug` everything.
//!
//! What Nimbra prints also goes to a file of its own, `nimbra.log` (`keep_in_file`), each
//! line after the time it was printed: a release build started from the Finder, the Start
//! menu or a launcher has nowhere else to print (a Windows app has no console at all).
//! Settings › Diagnostics reads it, for a report of a problem, and shows the file
//! (`reveal`). It holds what the app says of what it does (a mailbox listed, a server that
//! was slow), never mail, passwords or tokens. Kept to about `KEEP` bytes:
//! the one before is kept as `nimbra.old.log`.

use std::path::PathBuf;

/// How large the log grows before it starts again (the one before kept beside it).
const KEEP: u64 = 2 * 1024 * 1024;

/// Every crate's lines (`NIMBRA_LOG` set), or GPUI's alone.
struct Stderr {
    every_crate: bool,
}

impl log::Log for Stderr {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
            && (self.every_crate || metadata.target().starts_with("gpui"))
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!(
                "nimbra [{} {}] {}",
                record.level(),
                record.target(),
                record.args()
            );
        }
    }

    fn flush(&self) {}
}

/// Starts printing the log (see the module). First thing in `main`.
pub fn install() {
    static GPUI: Stderr = Stderr { every_crate: false };
    static EVERY: Stderr = Stderr { every_crate: true };
    let (logger, level) = match std::env::var_os("NIMBRA_LOG") {
        None => (&GPUI, log::LevelFilter::Warn),
        Some(asked) => (
            &EVERY,
            match asked.to_str() {
                Some("debug") => log::LevelFilter::Debug,
                Some("info") => log::LevelFilter::Info,
                _ => log::LevelFilter::Warn,
            },
        ),
    };
    if log::set_logger(logger).is_ok() {
        log::set_max_level(level);
    }
}

/// The debug log's file.
pub fn file() -> Option<PathBuf> {
    crate::folders::logs().map(|dir| dir.join("nimbra.log"))
}

/// Sends what Nimbra prints to its log file, each line with the time it was printed
/// (`copy_lines`). A release build with no terminal (started from the Finder or a
/// launcher) writes only there; one run in a terminal, a development build say, prints
/// there as before and writes the file too.
pub fn keep_in_file() {
    use std::io::IsTerminal as _;
    let Some(path) = file() else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(&path).is_ok_and(|kept| kept.len() > KEEP) {
        let _ = std::fs::rename(&path, path.with_extension("old.log"));
    }
    let Ok(log) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    else {
        return;
    };
    let terminal = std::io::stderr().is_terminal() || cfg!(debug_assertions);
    if copy_lines(log, terminal) {
        eprintln!(
            "nimbra {} started ({} {})",
            env!("CARGO_PKG_VERSION"),
            crate::usage::system_name(),
            crate::usage::system_version()
        );
    }
}

/// Points stderr at a pipe whose lines a thread of its own writes to `log`, each after the
/// time it came (`stamped`), and, with `terminal`, as they are to where stderr went before.
/// A panic waits a moment for its message to be copied before the process ends.
fn copy_lines(log: std::fs::File, terminal: bool) -> bool {
    use std::io::{Read as _, Write as _};
    let Ok((mut reader, writer)) = std::io::pipe() else {
        return false;
    };
    let mut before = terminal.then(stderr_copy).flatten();
    if !point_stderr_at(writer) {
        return false;
    }
    let mut log = log;
    let copied = std::thread::Builder::new()
        .name("nimbra-log".into())
        .spawn(move || {
            let mut buffer = [0u8; 8192];
            let mut line_start = true;
            while let Ok(read) = reader.read(&mut buffer) {
                if read == 0 {
                    break;
                }
                let read = &buffer[..read];
                if let Some(before) = &mut before {
                    let _ = before.write_all(read);
                }
                let now = chrono::Local::now().format("%H:%M:%S").to_string();
                let _ = log.write_all(&stamped(read, &now, &mut line_start));
            }
        })
        .is_ok();
    if copied {
        let shown = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            shown(info);
            std::thread::sleep(std::time::Duration::from_millis(200));
        }));
        #[cfg(target_os = "linux")]
        crash::install();
    }
    copied
}

/// A crash in native code (GTK, WebKit, a graphics driver) is no panic: the process ended
/// before the thread above copied the last lines printed, so the log never said why. On such
/// a signal the log gets a line naming it, and a moment to copy what came before; then the
/// signal goes on to the handler that was there before (the standard library's, which tells a
/// stack overflow) or ends the app. An X error GDK did not expect ends the app with no signal
/// (`_exit`), so not here: `gtk_loop` keeps GTK's own work from causing one.
#[cfg(target_os = "linux")]
mod crash {
    use std::sync::OnceLock;

    /// The signals that end the app with no panic, each with its line in the log. `SIGTRAP`
    /// is GLib's fatal error (`g_error`) when it stops at a breakpoint instead of aborting.
    const SIGNALS: [(libc::c_int, &[u8]); 6] = [
        (
            libc::SIGSEGV,
            b"\nnimbra: crashed (SIGSEGV: bad memory access)\n",
        ),
        (
            libc::SIGBUS,
            b"\nnimbra: crashed (SIGBUS: bad memory access)\n",
        ),
        (
            libc::SIGILL,
            b"\nnimbra: crashed (SIGILL: illegal instruction)\n",
        ),
        (
            libc::SIGFPE,
            b"\nnimbra: crashed (SIGFPE: arithmetic error)\n",
        ),
        (libc::SIGABRT, b"\nnimbra: crashed (SIGABRT: aborted)\n"),
        (libc::SIGTRAP, b"\nnimbra: crashed (SIGTRAP: fatal error)\n"),
    ];

    /// What each signal did before: set once, before the handler is, and only read after.
    static BEFORE: OnceLock<[libc::sigaction; SIGNALS.len()]> = OnceLock::new();

    pub(super) fn install() {
        // SAFETY: `sigaction` reads the actions into zeroed structs of the right type, then
        // sets ours; `on_signal` has the signature SA_SIGINFO asks for.
        unsafe {
            let mut before: [libc::sigaction; SIGNALS.len()] = std::mem::zeroed();
            for ((signal, _), old) in SIGNALS.iter().zip(before.iter_mut()) {
                libc::sigaction(*signal, std::ptr::null(), old);
            }
            if BEFORE.set(before).is_err() {
                return;
            }
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = on_signal as *const () as usize;
            // On the alternate stack the standard library sets up, so a stack overflow
            // still gets here; SA_NODEFER: the signal raised again below is not held back.
            action.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK | libc::SA_NODEFER;
            libc::sigemptyset(&mut action.sa_mask);
            for (signal, _) in SIGNALS {
                libc::sigaction(signal, &action, std::ptr::null_mut());
            }
        }
    }

    /// Only async-signal-safe calls: `write`, `nanosleep`, `sigaction`, `raise`.
    extern "C" fn on_signal(signal: libc::c_int, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
        let Some(at) = SIGNALS.iter().position(|(s, _)| *s == signal) else {
            return;
        };
        let line = SIGNALS[at].1;
        // SAFETY: async-signal-safe calls on stderr (the log's pipe) and a local timespec;
        // `BEFORE` was set before this handler was, and is only read.
        unsafe {
            libc::write(libc::STDERR_FILENO, line.as_ptr().cast(), line.len());
            // The log's thread copies the pipe meanwhile (as a panic waits, `copy_lines`).
            let wait = libc::timespec {
                tv_sec: 0,
                tv_nsec: 200_000_000,
            };
            libc::nanosleep(&wait, std::ptr::null_mut());
            // A fault (the kernel's own signals have a positive code) comes back when the
            // instruction runs again, to the handler that was there before, with its own
            // details: the standard library's tells a stack overflow by its address. One
            // sent (abort, a breakpoint, `kill`) never comes back: it ends the app now.
            let fault = matches!(
                signal,
                libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGFPE
            ) && !info.is_null()
                && (*info).si_code > 0;
            match BEFORE.get() {
                Some(before) if fault => {
                    libc::sigaction(signal, &before[at], std::ptr::null_mut());
                }
                _ => {
                    libc::signal(signal, libc::SIG_DFL);
                    libc::raise(signal);
                }
            }
        }
    }
}

/// `text` with `time` and a space at the start of each line; `line_start` says whether the
/// last text ended a line, and is left saying whether this one does.
fn stamped(text: &[u8], time: &str, line_start: &mut bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + time.len() + 1);
    for &byte in text {
        if *line_start {
            out.extend_from_slice(time.as_bytes());
            out.push(b' ');
        }
        out.push(byte);
        *line_start = byte == b'\n';
    }
    out
}

/// Where stderr goes now (a terminal), for the copy of each line printed there.
#[cfg(unix)]
fn stderr_copy() -> Option<std::fs::File> {
    use std::os::fd::AsFd as _;
    let copy = std::io::stderr().as_fd().try_clone_to_owned().ok()?;
    Some(std::fs::File::from(copy))
}

/// Where stderr goes now (a console), for the copy of each line printed there.
#[cfg(windows)]
fn stderr_copy() -> Option<std::fs::File> {
    use std::os::windows::io::AsHandle as _;
    let copy = std::io::stderr().as_handle().try_clone_to_owned().ok()?;
    Some(std::fs::File::from(copy))
}

#[cfg(not(any(unix, windows)))]
fn stderr_copy() -> Option<std::fs::File> {
    None
}

/// Points the process's stderr at `writer`, which stays open for as long as it lasts.
#[cfg(unix)]
fn point_stderr_at(writer: std::io::PipeWriter) -> bool {
    use std::os::fd::AsRawFd as _;
    // SAFETY: both are open file descriptors; 2 then refers to the pipe, which stays open
    // after `writer` closes its own descriptor.
    unsafe { libc::dup2(writer.as_raw_fd(), libc::STDERR_FILENO) != -1 }
}

/// Points the process's stderr at `writer`. The standard library looks the handle up for
/// each write, so `eprintln!` reaches the pipe from then on.
#[cfg(windows)]
fn point_stderr_at(writer: std::io::PipeWriter) -> bool {
    use std::os::windows::io::IntoRawHandle as _;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};
    // SAFETY: an open pipe handle, handed over for as long as the process lasts.
    unsafe { SetStdHandle(STD_ERROR_HANDLE, HANDLE(writer.into_raw_handle())).is_ok() }
}

#[cfg(not(any(unix, windows)))]
fn point_stderr_at(_: std::io::PipeWriter) -> bool {
    false
}

/// Settings › About › Debug log: the log file shown in the Finder or Explorer (its folder
/// elsewhere), to attach to a report. Made empty first if there is none yet.
pub fn reveal() {
    let Some(path) = file() else {
        return;
    };
    if !path.exists() {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::File::create(&path);
    }
    #[cfg(target_os = "macos")]
    let opened = std::process::Command::new("/usr/bin/open")
        .arg("-R")
        .arg(&path)
        .spawn();
    #[cfg(target_os = "windows")]
    let opened = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let opened = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(path.parent().unwrap_or(&path));
        // Not the AppImage's own GTK for the file manager.
        gpui::restore_host_environment(&mut command);
        command.spawn()
    };
    if let Err(error) = opened {
        eprintln!("nimbra: the debug log could not be shown ({error})");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_starts_with_its_time_however_it_was_cut() {
        let mut line_start = true;
        let mut out = stamped(b"nimbra: one\nnimbra: tw", "10:00:01", &mut line_start);
        assert!(!line_start);
        out.extend(stamped(b"o\n", "10:00:02", &mut line_start));
        assert!(line_start);
        out.extend(stamped(b"three\n", "10:00:03", &mut line_start));
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "10:00:01 nimbra: one\n10:00:01 nimbra: two\n10:00:03 three\n"
        );
    }
}
