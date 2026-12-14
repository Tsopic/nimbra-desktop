//! Reading several accounts' stored lists at once, a few at a time, each result kept in
//! its caller's place so what is put together from them does not depend on which read
//! finished first.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// How many accounts' stored lists `open_stored` reads at once: enough to overlap their
/// disks and decoding, few enough not to crowd the background executor.
pub(super) const STORED_READS: usize = 3;

/// `f` over `items` on at most `limit` threads, the results in `items`' order. One item,
/// or a `limit` of one, runs on the calling thread. Blocking: returns when every item is
/// done. A panic in `f` is the caller's, as it would be in a loop.
pub(super) fn map_ordered<T, R, F>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send,
    R: Send,
    F: Fn(T) -> R + Sync,
{
    let workers = limit.max(1).min(items.len());
    if workers <= 1 {
        return items.into_iter().map(f).collect();
    }
    let slots: Vec<Mutex<(Option<T>, Option<R>)>> = items
        .into_iter()
        .map(|item| Mutex::new((Some(item), None)))
        .collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(slot) = slots.get(index) else {
                        break;
                    };
                    let item = lock(slot).0.take();
                    if let Some(item) = item {
                        let result = f(item);
                        lock(slot).1 = Some(result);
                    }
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|slot| {
            slot.into_inner()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .1
                .expect("every item is mapped once the scope ends")
        })
        .collect()
}

fn lock<T>(slot: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::time::Duration;

    #[test]
    fn keeps_the_callers_order() {
        let items: Vec<u64> = (0..10).collect();
        // Earlier items take longest, so they finish last.
        let out = map_ordered(items, 3, |n| {
            std::thread::sleep(Duration::from_millis((10 - n) * 3));
            n * 2
        });
        assert_eq!(out, (0..10).map(|n| n * 2).collect::<Vec<_>>());
    }

    #[test]
    fn never_runs_more_than_the_limit_at_once() {
        let running = AtomicUsize::new(0);
        let most = AtomicUsize::new(0);
        let out = map_ordered((0..12).collect::<Vec<u32>>(), 3, |n| {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(5));
            running.fetch_sub(1, Ordering::SeqCst);
            n
        });
        assert_eq!(out.len(), 12);
        assert!(most.load(Ordering::SeqCst) <= 3);
        assert!(most.load(Ordering::SeqCst) >= 2, "reads overlap");
    }

    #[test]
    fn one_item_or_limit_one_stays_on_the_calling_thread() {
        let here = std::thread::current().id();
        assert_eq!(
            map_ordered(vec![1], 3, |_| std::thread::current().id()),
            vec![here]
        );
        assert_eq!(
            map_ordered(vec![1, 2], 1, |_| std::thread::current().id()),
            vec![here, here]
        );
        assert_eq!(
            map_ordered(vec![1, 2], 0, |_| std::thread::current().id()),
            vec![here, here]
        );
    }

    #[test]
    fn nothing_in_nothing_out() {
        assert!(map_ordered(Vec::<u8>::new(), 3, |n| n).is_empty());
    }

    #[test]
    fn errors_stay_in_their_place() {
        let out = map_ordered(
            vec![1, 2, 3, 4],
            3,
            |n| {
                if n % 2 == 0 { Err(n) } else { Ok(n) }
            },
        );
        assert_eq!(out, vec![Ok(1), Err(2), Ok(3), Err(4)]);
    }

    #[test]
    #[should_panic]
    fn a_panic_reaches_the_caller() {
        map_ordered(vec![1, 2, 3], 3, |n| {
            assert_ne!(n, 2);
            n
        });
    }
}
