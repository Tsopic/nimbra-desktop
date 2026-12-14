//! Synthetic demo runs for profile-guided optimization and the native benchmarks
//! (`scripts/pgo-macos.sh`). Only on sample mail (`NIMBRA_DEMO`) and only when
//! `NIMBRA_PERF_EXIT_AFTER_MS` is set: the app then measures its first frame, waits
//! `NIMBRA_PERF_SETTLE_MS` (default 3000) for start-up work to finish, measures its own CPU
//! time over an idle window of `NIMBRA_PERF_EXIT_AFTER_MS`, writes what it measured to
//! `NIMBRA_PERF_METRICS` (if set) and quits the usual way, so an instrumented build writes
//! its profile on exit. Otherwise nothing here runs.
//!
//! The report holds durations, CPU times and a sanitized variant name: nothing about any
//! account, folder or message (sample mail has none anyway). CPU time is this process's
//! own; the web views' processes are not counted.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui::{AnyWindowHandle, App};

/// The longest a run waits for its first frame before it gives up and quits.
const FIRST_FRAME_LIMIT: Duration = Duration::from_secs(120);
const DEFAULT_SETTLE: Duration = Duration::from_millis(3_000);

struct Plan {
    idle: Duration,
    settle: Duration,
    metrics: Option<std::path::PathBuf>,
    variant: String,
    launched_at_ms: Option<u128>,
}

impl Plan {
    fn from_env() -> Option<Self> {
        std::env::var_os("NIMBRA_DEMO")?;
        let idle = millis_var("NIMBRA_PERF_EXIT_AFTER_MS")?;
        Some(Plan {
            idle,
            settle: millis_var("NIMBRA_PERF_SETTLE_MS").unwrap_or(DEFAULT_SETTLE),
            metrics: std::env::var_os("NIMBRA_PERF_METRICS")
                .filter(|path| !path.is_empty())
                .map(Into::into),
            variant: sanitize(&std::env::var("NIMBRA_PERF_VARIANT").unwrap_or_default()),
            launched_at_ms: std::env::var("NIMBRA_PERF_LAUNCHED_AT_MS")
                .ok()
                .and_then(|ms| ms.trim().parse().ok()),
        })
    }
}

fn millis_var(name: &str) -> Option<Duration> {
    let ms: u64 = std::env::var(name).ok()?.trim().parse().ok()?;
    Some(Duration::from_millis(ms.min(600_000)))
}

/// Letters, digits, `.`, `_` and `-` only, at most 40.
fn sanitize(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .take(40)
        .collect()
}

fn now_ms() -> Option<u128> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|since| since.as_millis())
}

fn ms(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// This process's CPU time (user and system) and its peak resident size, in bytes.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn usage() -> Option<(Duration, u64)> {
    // SAFETY: getrusage fills the struct it is given; a zeroed rusage is a valid value.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: `usage` is a valid, writable rusage for the call's whole length.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) } != 0 {
        return None;
    }
    let time = |t: libc::timeval| {
        Duration::from_secs(u64::try_from(t.tv_sec).unwrap_or(0))
            + Duration::from_micros(u64::try_from(t.tv_usec).unwrap_or(0))
    };
    let max_rss = u64::try_from(usage.ru_maxrss).unwrap_or(0);
    // Bytes on a Mac, kibibytes on Linux.
    let peak = if cfg!(target_os = "macos") {
        max_rss
    } else {
        max_rss * 1024
    };
    Some((time(usage.ru_utime) + time(usage.ru_stime), peak))
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn usage() -> Option<(Duration, u64)> {
    None
}

/// Starts a measured demo run if the environment asks for one (see the module's notes).
/// Call once, after the main window is open.
pub(crate) fn install(window: impl Into<AnyWindowHandle>, cx: &mut App) {
    let Some(plan) = Plan::from_env() else {
        return;
    };
    let plan = Rc::new(plan);
    let installed = Instant::now();
    let done = Rc::new(Cell::new(false));
    eprintln!(
        "nimbra: measured demo run (variant {:?}): idle window {} ms",
        plan.variant,
        ms(plan.idle)
    );

    // No frame in time (no display, say): report it and quit all the same.
    {
        let plan = plan.clone();
        let done = done.clone();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(FIRST_FRAME_LIMIT).await;
            if !done.replace(true) {
                write(&plan, serde_json::json!({ "status": "no-first-frame" }));
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    }

    let window: AnyWindowHandle = window.into();
    let scheduled = window.update(cx, move |_, window, _| {
        window.on_next_frame(move |_, cx| first_frame(plan, installed, done, cx));
    });
    if scheduled.is_err() {
        eprintln!("nimbra: measured demo run: the main window is gone");
    }
}

fn first_frame(plan: Rc<Plan>, installed: Instant, done: Rc<Cell<bool>>, cx: &mut App) {
    let first_frame = installed.elapsed();
    let launch_to_first_frame = plan
        .launched_at_ms
        .zip(now_ms())
        .map(|(launched, now)| now.saturating_sub(launched));
    let at_first_frame = usage();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(plan.settle).await;
        let idle_start = usage();
        let started = Instant::now();
        cx.background_executor().timer(plan.idle).await;
        let window = started.elapsed();
        let idle_end = usage();
        if done.replace(true) {
            return;
        }
        let idle_cpu = idle_start
            .zip(idle_end)
            .map(|((before, _), (after, _))| after.saturating_sub(before));
        let percent = idle_cpu.map(|cpu| {
            let share = cpu.as_secs_f64() / window.as_secs_f64().max(0.001) * 100.0;
            (share * 100.0).round() / 100.0
        });
        write(
            &plan,
            serde_json::json!({
                "status": "ok",
                "launch_to_first_frame_ms": launch_to_first_frame
                    .map(|elapsed| u64::try_from(elapsed).unwrap_or(u64::MAX)),
                "install_to_first_frame_ms": ms(first_frame),
                "cpu_to_first_frame_ms": at_first_frame.map(|(cpu, _)| ms(cpu)),
                "settle_ms": ms(plan.settle),
                "idle_window_ms": ms(window),
                "idle_cpu_ms": idle_cpu.map(ms),
                "idle_cpu_percent": percent,
                "peak_rss_mb": idle_end.map(|(_, peak)| peak / (1024 * 1024)),
            }),
        );
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// Writes the report, with what every report has, where `NIMBRA_PERF_METRICS` says.
fn write(plan: &Plan, mut report: serde_json::Value) {
    let Some(path) = &plan.metrics else {
        return;
    };
    if let Some(fields) = report.as_object_mut() {
        fields.insert("schema".into(), 1.into());
        fields.insert("tool".into(), "nimbra-demo-run".into());
        fields.insert("variant".into(), plan.variant.clone().into());
        fields.insert("os".into(), std::env::consts::OS.into());
        fields.insert("arch".into(), std::env::consts::ARCH.into());
    }
    let text = serde_json::to_string_pretty(&report).unwrap_or_default();
    if let Err(error) = std::fs::write(path, text + "\n") {
        eprintln!("nimbra: measured demo run: could not write its report: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_are_sanitized() {
        assert_eq!(sanitize("open-thread/../x y"), "open-thread..xy");
        assert_eq!(sanitize(&"v".repeat(90)).len(), 40);
    }
}
