//! Settings › Data & Storage › Performance: how long a few things take in this run of
//! Nimbra, read only. Nothing here is saved, logged or sent, and nothing names an account,
//! a folder or a message: only durations and counts, kept in memory until the app quits.
//!
//! Instrumenting, from any thread:
//! - `record(Metric::ThreadLoad, elapsed)` or `record_since(metric, started)`;
//! - `Timer::start(metric)`, then `finish()` (or let it drop) to record, `cancel()` not to;
//! - `cache(hit)` for each lookup in the local mail cache.
//!
//! JMAP request counts are not recorded here: they are read from
//! `nimbra_core::jmap::request_counts()` when the view is drawn (`snapshot`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// How many of a metric's latest samples its percentiles are taken over. Counts and the
/// slowest time are over the whole run.
pub const SAMPLES: usize = 256;

/// What is timed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    /// From launch to the first window's list drawn.
    Startup,
    /// From picking another account to its list drawn.
    AccountSwitch,
    /// From picking another folder to its list drawn.
    FolderSwitch,
    /// From opening a conversation to its messages drawn.
    ThreadLoad,
    /// From a server push (state change) arriving to the list refreshed.
    PushRefresh,
}

impl Metric {
    pub const ALL: [Metric; 5] = [
        Metric::Startup,
        Metric::AccountSwitch,
        Metric::FolderSwitch,
        Metric::ThreadLoad,
        Metric::PushRefresh,
    ];

    fn index(self) -> usize {
        self as usize
    }
}

/// One metric's samples: the latest `SAMPLES` (a ring), and the run's count and slowest.
struct Samples {
    /// Microseconds.
    ring: [u64; SAMPLES],
    /// How many of `ring` are filled.
    len: usize,
    /// Where the next sample goes.
    next: usize,
    count: u64,
    max: u64,
}

impl Samples {
    const fn new() -> Self {
        Self {
            ring: [0; SAMPLES],
            len: 0,
            next: 0,
            count: 0,
            max: 0,
        }
    }

    fn push(&mut self, micros: u64) {
        self.ring[self.next] = micros;
        self.next = (self.next + 1) % SAMPLES;
        self.len = (self.len + 1).min(SAMPLES);
        self.count = self.count.saturating_add(1);
        self.max = self.max.max(micros);
    }

    fn timing(&self) -> Timing {
        let mut sorted = self.ring[..self.len].to_vec();
        sorted.sort_unstable();
        Timing {
            count: self.count,
            p50: percentile(&sorted, 50).map(Duration::from_micros),
            p95: percentile(&sorted, 95).map(Duration::from_micros),
            max: (self.count > 0).then(|| Duration::from_micros(self.max)),
        }
    }
}

/// The nearest-rank `p`th percentile of `sorted` (ascending); `None` when empty.
fn percentile(sorted: &[u64], p: usize) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (sorted.len() * p).div_ceil(100).max(1);
    Some(sorted[rank.min(sorted.len()) - 1])
}

/// Everything measured in a run. One lives for the app (`RECORDER`); tests make their own.
struct Recorder {
    timings: [Mutex<Samples>; Metric::ALL.len()],
    hits: AtomicU64,
    misses: AtomicU64,
}

impl Recorder {
    const fn new() -> Self {
        Self {
            timings: [const { Mutex::new(Samples::new()) }; Metric::ALL.len()],
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        }
    }

    fn record(&self, metric: Metric, elapsed: Duration) {
        let micros = u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX);
        // A panic elsewhere while holding the lock leaves the samples whole: keep them.
        self.timings[metric.index()]
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(micros);
    }

    fn cache(&self, hit: bool) {
        let counter = if hit { &self.hits } else { &self.misses };
        counter.fetch_add(1, Ordering::Relaxed);
    }

    fn timing(&self, metric: Metric) -> Timing {
        self.timings[metric.index()]
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .timing()
    }

    fn snapshot(&self, jmap: Jmap) -> Snapshot {
        Snapshot {
            timings: Metric::ALL.map(|metric| (metric, self.timing(metric))),
            cache: Cache {
                hits: self.hits.load(Ordering::Relaxed),
                misses: self.misses.load(Ordering::Relaxed),
            },
            jmap,
        }
    }
}

static RECORDER: Recorder = Recorder::new();

/// Records that `metric` took `elapsed`.
pub fn record(metric: Metric, elapsed: Duration) {
    RECORDER.record(metric, elapsed);
}

/// Records that `metric` took from `started` until now.
pub fn record_since(metric: Metric, started: Instant) {
    record(metric, started.elapsed());
}

/// Counts one lookup in the local mail cache, found there (`hit`) or not.
pub fn cache(hit: bool) {
    RECORDER.cache(hit);
}

/// Times `metric` from `start` until `finish` or until dropped; `cancel` records nothing
/// (a load that failed or was superseded).
#[must_use = "a timer records when finished or dropped"]
pub struct Timer {
    metric: Metric,
    started: Option<Instant>,
}

impl Timer {
    pub fn start(metric: Metric) -> Self {
        Self {
            metric,
            started: Some(Instant::now()),
        }
    }

    pub fn finish(self) {
        drop(self);
    }

    pub fn cancel(mut self) {
        self.started = None;
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(started) = self.started.take() {
            record_since(self.metric, started);
        }
    }
}

/// A metric's times: the run's count and slowest, the percentiles of the latest `SAMPLES`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timing {
    pub count: u64,
    pub p50: Option<Duration>,
    pub p95: Option<Duration>,
    pub max: Option<Duration>,
}

/// Lookups in the local mail cache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cache {
    pub hits: u64,
    pub misses: u64,
}

impl Cache {
    pub fn lookups(self) -> u64 {
        self.hits.saturating_add(self.misses)
    }

    /// The share found in the cache, in whole percent (rounded down, so 100 only when
    /// every lookup was a hit); `None` before any lookup.
    pub fn hit_percent(self) -> Option<u64> {
        let lookups = self.lookups();
        (lookups > 0).then(|| (u128::from(self.hits) * 100 / u128::from(lookups)) as u64)
    }
}

/// Requests made to JMAP servers this run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Jmap {
    /// API calls over HTTP.
    pub http: u64,
    /// API calls over the WebSocket.
    pub websocket: u64,
    /// Blob downloads.
    pub blobs: u64,
}

impl Jmap {
    pub fn total(self) -> u64 {
        self.http
            .saturating_add(self.websocket)
            .saturating_add(self.blobs)
    }
}

impl From<(u64, u64, u64)> for Jmap {
    fn from((http, websocket, blobs): (u64, u64, u64)) -> Self {
        Self {
            http,
            websocket,
            blobs,
        }
    }
}

/// What the view shows, read at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub timings: [(Metric, Timing); Metric::ALL.len()],
    pub cache: Cache,
    pub jmap: Jmap,
}

/// Everything measured so far in this run.
pub fn snapshot() -> Snapshot {
    RECORDER.snapshot(nimbra_core::jmap::request_counts().into())
}

/// How a duration is shown, before the words: whole milliseconds under ten seconds, whole
/// seconds from there. Sub-millisecond times are `Under` (shown "<1 ms").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Under,
    Millis(u64),
    Seconds(u64),
}

impl Shown {
    pub fn of(duration: Duration) -> Self {
        let millis = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        match millis {
            0 => Shown::Under,
            1..10_000 => Shown::Millis(millis),
            _ => Shown::Seconds(duration.as_secs()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn nothing_recorded_has_no_times() {
        let recorder = Recorder::new();
        let timing = recorder.timing(Metric::ThreadLoad);
        assert_eq!(timing, Timing::default());
        let snapshot = recorder.snapshot(Jmap::default());
        assert_eq!(snapshot.cache.hit_percent(), None);
        assert_eq!(snapshot.jmap.total(), 0);
        assert_eq!(snapshot.timings.map(|(m, _)| m), Metric::ALL);
    }

    #[test]
    fn percentiles_are_nearest_rank() {
        assert_eq!(percentile(&[], 50), None);
        assert_eq!(percentile(&[7], 50), Some(7));
        assert_eq!(percentile(&[7], 95), Some(7));
        let hundred: Vec<u64> = (1..=100).collect();
        assert_eq!(percentile(&hundred, 50), Some(50));
        assert_eq!(percentile(&hundred, 95), Some(95));
        let four = [10, 20, 30, 40];
        assert_eq!(percentile(&four, 50), Some(20));
        assert_eq!(percentile(&four, 95), Some(40));
    }

    #[test]
    fn metrics_are_kept_apart_and_recorded_in_any_order() {
        let recorder = Recorder::new();
        for n in [30, 10, 20] {
            recorder.record(Metric::FolderSwitch, ms(n));
        }
        recorder.record(Metric::Startup, ms(900));
        let folder = recorder.timing(Metric::FolderSwitch);
        assert_eq!(folder.count, 3);
        assert_eq!(folder.p50, Some(ms(20)));
        assert_eq!(folder.p95, Some(ms(30)));
        assert_eq!(folder.max, Some(ms(30)));
        assert_eq!(recorder.timing(Metric::Startup).count, 1);
        assert_eq!(recorder.timing(Metric::ThreadLoad).count, 0);
    }

    #[test]
    fn percentiles_follow_the_latest_samples_while_count_and_max_cover_the_run() {
        let recorder = Recorder::new();
        recorder.record(Metric::ThreadLoad, Duration::from_secs(60));
        for _ in 0..SAMPLES {
            recorder.record(Metric::ThreadLoad, ms(5));
        }
        let timing = recorder.timing(Metric::ThreadLoad);
        assert_eq!(timing.count, SAMPLES as u64 + 1);
        assert_eq!(timing.p50, Some(ms(5)));
        // The slow first load has left the ring, but stays the slowest of the run.
        assert_eq!(timing.p95, Some(ms(5)));
        assert_eq!(timing.max, Some(Duration::from_secs(60)));
    }

    #[test]
    fn cache_hit_rate_rounds_down() {
        let recorder = Recorder::new();
        recorder.cache(true);
        recorder.cache(true);
        recorder.cache(false);
        let cache = recorder.snapshot(Jmap::default()).cache;
        assert_eq!((cache.hits, cache.misses, cache.lookups()), (2, 1, 3));
        assert_eq!(cache.hit_percent(), Some(66));
        let almost = Cache {
            hits: 999,
            misses: 1,
        };
        assert_eq!(almost.hit_percent(), Some(99));
        let all = Cache { hits: 4, misses: 0 };
        assert_eq!(all.hit_percent(), Some(100));
    }

    #[test]
    fn jmap_counts_come_in_their_order() {
        let jmap = Jmap::from((3, 5, 7));
        assert_eq!((jmap.http, jmap.websocket, jmap.blobs), (3, 5, 7));
        assert_eq!(jmap.total(), 15);
        assert_eq!(Jmap::from((u64::MAX, 1, 1)).total(), u64::MAX);
    }

    #[test]
    fn recording_from_many_threads_loses_nothing() {
        let recorder = std::sync::Arc::new(Recorder::new());
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let recorder = recorder.clone();
                std::thread::spawn(move || {
                    for n in 0..100 {
                        recorder.record(Metric::PushRefresh, ms(n));
                        recorder.cache(n % 2 == 0);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(recorder.timing(Metric::PushRefresh).count, 800);
        let cache = recorder.snapshot(Jmap::default()).cache;
        assert_eq!((cache.hits, cache.misses), (400, 400));
    }

    #[test]
    fn durations_show_in_whole_units() {
        assert_eq!(Shown::of(Duration::from_micros(400)), Shown::Under);
        assert_eq!(Shown::of(Duration::from_micros(1_999)), Shown::Millis(1));
        assert_eq!(Shown::of(ms(9_999)), Shown::Millis(9_999));
        assert_eq!(Shown::of(ms(10_000)), Shown::Seconds(10));
        assert_eq!(Shown::of(ms(75_900)), Shown::Seconds(75));
    }

    #[test]
    fn a_timer_records_once_unless_cancelled() {
        // The app's recorder is shared with other tests: compare counts, not times.
        let before = RECORDER.timing(Metric::AccountSwitch).count;
        Timer::start(Metric::AccountSwitch).finish();
        drop(Timer::start(Metric::AccountSwitch));
        Timer::start(Metric::AccountSwitch).cancel();
        assert_eq!(RECORDER.timing(Metric::AccountSwitch).count, before + 2);
    }
}
