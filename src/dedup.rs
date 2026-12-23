//! Cross-account Message-ID deduplication for listings and new-mail notifications.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, SystemTime};

use nimbra_core::mail::{self, Summary};
use nimbra_core::notifying::{NAMED, NewMail};
use nimbra_core::store::Store;

use crate::data::Mail;
use crate::list_look::DuplicateUnread;

/// Default maximum threads inspected when deduplicating notifications and overflow counts.
pub const MAX_INSPECT: usize = 20;

/// Default time a notified Message-ID is remembered for cross-account deduplication.
pub const DEFAULT_DEDUP_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Default maximum number of Message-IDs remembered by [`Deduplicator`].
pub const DEFAULT_DEDUP_MAX: usize = 4096;

/// A Message-ID canonicalized for cross-account duplicate matching: `normal_message_id`,
/// requiring a non-empty `left@right` inside the brackets, preserving the left part's case
/// and lowercasing the domain on the right.
pub fn dedup_message_id(raw: &str) -> Option<String> {
    let normal = mail::normal_message_id(raw)?;
    let inner = normal.strip_prefix('<')?.strip_suffix('>')?;
    let (left, right) = inner.rsplit_once('@')?;
    if left.is_empty() || right.is_empty() {
        return None;
    }
    Some(format!("<{left}@{}>", right.to_ascii_lowercase()))
}

/// Normalizes and deduplicates Message-IDs while preserving order and case.
pub(crate) fn normalize_message_ids<'a>(ids: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in ids.into_iter().filter_map(mail::normal_message_id) {
        if seen.insert(id.clone()) {
            out.push(id);
        }
    }
    out
}

/// Every normalized Message-ID known on a `Row` (`message_id`, `latest_message_id`, and
/// loaded `earlier` headers).
pub(crate) fn row_message_ids(row: &nimbra_core::listing::Row) -> Vec<String> {
    normalize_message_ids(
        row.message_id()
            .into_iter()
            .chain(row.latest_message_id.as_deref())
            .chain(row.earlier.iter().map(|e| e.header.message_id.as_str())),
    )
}

/// One row in a deduplicated cross-account listing (`deduplicate`).
#[derive(Clone)]
pub struct Grouped {
    pub primary: Mail,
    pub duplicates: Vec<Mail>,
    pub unread: bool,
    pub starred: bool,
    pub has_attachments: Option<bool>,
    pub has_invite: Option<bool>,
    pub timestamp_ms: i64,
}

fn merge_flag(flags: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut any = false;
    let mut all_false = true;
    for flag in flags {
        any = true;
        match flag {
            Some(true) => return Some(true),
            Some(false) => {}
            None => all_false = false,
        }
    }
    (any && all_false).then_some(false)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PrimaryKey {
    neg_message_count: std::cmp::Reverse<usize>,
    neg_id_count: std::cmp::Reverse<usize>,
    blank_snippet: bool,
    account_rank: usize,
    timestamp_ms: i64,
    account: String,
    id: String,
}

impl PrimaryKey {
    fn of(row: &Mail, id_count: usize, account_rank: usize) -> Self {
        Self {
            neg_message_count: std::cmp::Reverse(row.message_count),
            neg_id_count: std::cmp::Reverse(id_count),
            blank_snippet: row.snippet.trim().is_empty(),
            account_rank,
            timestamp_ms: row.timestamp_ms,
            account: row.account.clone().unwrap_or_default(),
            id: row.id.clone().unwrap_or_default(),
        }
    }
}

/// Groups duplicate rows across different accounts using canonical `dedup_message_id`
/// matching. Rows without a valid Message-ID never collapse. Two threads in the same
/// account never collapse. Multi-message threads collapse only when one message-ID set is
/// a subset of the other, so diverged conversations stay separate.
///
/// The result is sorted newest first by each group's merged `timestamp_ms`.
pub fn deduplicate(
    rows: Vec<Mail>,
    unread_mode: DuplicateUnread,
    account_rank: impl Fn(Option<&str>) -> usize,
) -> Vec<Grouped> {
    struct Entry {
        row: Mail,
        ids: HashSet<String>,
        key: PrimaryKey,
    }

    struct Bucket {
        members: Vec<Entry>,
        ids: HashSet<String>,
        accounts: HashSet<Option<String>>,
        best_key: PrimaryKey,
    }

    let mut singletons: Vec<Mail> = Vec::new();
    let mut keyed: Vec<Entry> = Vec::new();

    for row in rows {
        let ids: HashSet<String> = row
            .all_message_ids()
            .into_iter()
            .filter_map(|id| dedup_message_id(&id))
            .collect();
        if ids.is_empty() {
            singletons.push(row);
        } else {
            let key = PrimaryKey::of(&row, ids.len(), account_rank(row.account.as_deref()));
            keyed.push(Entry { row, ids, key });
        }
    }

    // Process largest message-ID sets first so supersets absorb subsets deterministically.
    keyed.sort_by(|a, b| {
        b.ids
            .len()
            .cmp(&a.ids.len())
            .then_with(|| a.key.cmp(&b.key))
    });

    let mut buckets: Vec<Bucket> = Vec::new();
    let mut index: HashMap<String, Vec<usize>> = HashMap::new();

    for entry in keyed {
        let account = entry.row.account.clone();
        let mut candidates: HashSet<usize> = HashSet::new();
        for id in &entry.ids {
            if let Some(list) = index.get(id) {
                candidates.extend(list.iter().copied());
            }
        }
        let target = candidates
            .into_iter()
            .filter(|&b_idx| {
                let bucket = &buckets[b_idx];
                !bucket.accounts.contains(&account)
                    && (entry.ids.is_subset(&bucket.ids) || bucket.ids.is_subset(&entry.ids))
            })
            .min_by(|&a, &b| buckets[a].best_key.cmp(&buckets[b].best_key));

        if let Some(b_idx) = target {
            let bucket = &mut buckets[b_idx];
            if entry.key < bucket.best_key {
                bucket.best_key = entry.key.clone();
            }
            for id in &entry.ids {
                if bucket.ids.insert(id.clone()) {
                    index.entry(id.clone()).or_default().push(b_idx);
                }
            }
            bucket.accounts.insert(account);
            bucket.members.push(entry);
        } else {
            let b_idx = buckets.len();
            for id in &entry.ids {
                index.entry(id.clone()).or_default().push(b_idx);
            }
            let mut accounts = HashSet::new();
            accounts.insert(account);
            let best_key = entry.key.clone();
            let ids = entry.ids.clone();
            buckets.push(Bucket {
                members: vec![entry],
                ids,
                accounts,
                best_key,
            });
        }
    }

    let mut out: Vec<Grouped> = Vec::with_capacity(buckets.len() + singletons.len());

    for mut bucket in buckets {
        bucket.members.sort_by(|a, b| a.key.cmp(&b.key));
        let unread = match unread_mode {
            DuplicateUnread::AnyUnread => bucket.members.iter().any(|m| m.row.unread),
            DuplicateUnread::AnyRead => bucket.members.iter().all(|m| m.row.unread),
        };
        let starred = bucket.members.iter().any(|m| m.row.starred);
        let has_attachments = merge_flag(bucket.members.iter().map(|m| m.row.has_attachments));
        let has_invite = merge_flag(bucket.members.iter().map(|m| m.row.has_invite));
        let timestamp_ms = bucket
            .members
            .iter()
            .map(|m| m.row.timestamp_ms)
            .max()
            .unwrap_or(0);
        let mut iter = bucket.members.into_iter().map(|m| m.row);
        let primary = iter.next().expect("bucket has at least one member");
        let duplicates = iter.collect();
        out.push(Grouped {
            primary,
            duplicates,
            unread,
            starred,
            has_attachments,
            has_invite,
            timestamp_ms,
        });
    }

    for row in singletons {
        out.push(Grouped {
            unread: row.unread,
            starred: row.starred,
            has_attachments: row.has_attachments,
            has_invite: row.has_invite,
            timestamp_ms: row.timestamp_ms,
            primary: row,
            duplicates: Vec::new(),
        });
    }

    out.sort_by(|a, b| {
        b.timestamp_ms.cmp(&a.timestamp_ms).then_with(|| {
            a.primary
                .account
                .as_deref()
                .unwrap_or("")
                .cmp(b.primary.account.as_deref().unwrap_or(""))
                .then_with(|| {
                    a.primary
                        .id
                        .as_deref()
                        .unwrap_or("")
                        .cmp(b.primary.id.as_deref().unwrap_or(""))
                })
        })
    });
    out
}

/// How many extra unread copies are collapsed across `groups`, for adjusting summed raw
/// per-account unread counts. Works for both `DuplicateUnread::AnyUnread` and
/// `DuplicateUnread::AnyRead`.
pub fn duplicate_unread_overlap(groups: &[Grouped]) -> u32 {
    groups
        .iter()
        .map(|group| {
            let raw_unread = std::iter::once(&group.primary)
                .chain(group.duplicates.iter())
                .filter(|row| row.unread)
                .count() as u32;
            raw_unread.saturating_sub(u32::from(group.unread))
        })
        .fold(0u32, u32::saturating_add)
}

/// Screens blocked senders and fetches summaries for up to `limit` fresh threads so callers
/// can deduplicate both named notifications and overflow counts. Blocking (network).
pub fn fresh_summaries(
    client: &mail::Client,
    store: Option<&Store>,
    fresh: Vec<String>,
    limit: usize,
) -> (Vec<String>, Vec<Summary>) {
    let fresh = match store {
        Some(store) => nimbra_core::blocking::screen(client, store, fresh),
        None => fresh,
    };
    let summaries = fresh
        .iter()
        .take(limit)
        .filter_map(|id| client.summary(id, false).ok())
        .collect();
    (fresh, summaries)
}

/// Tracks recently notified canonical Message-IDs across accounts so duplicate copies do
/// not produce repeated notifications. Uses `SystemTime` so sleep does not pause TTL expiry.
#[derive(Debug, Clone)]
pub struct Deduplicator {
    ttl: Duration,
    max_entries: usize,
    seen: HashMap<String, SystemTime>,
    order: VecDeque<(String, SystemTime)>,
}

impl Default for Deduplicator {
    fn default() -> Self {
        Self::new()
    }
}

impl Deduplicator {
    /// Creates a deduplicator with `DEFAULT_DEDUP_TTL` and `DEFAULT_DEDUP_MAX`.
    pub fn new() -> Self {
        Self::with_limits(DEFAULT_DEDUP_TTL, DEFAULT_DEDUP_MAX)
    }

    /// Creates a deduplicator with explicit TTL and maximum remembered entries.
    pub fn with_limits(ttl: Duration, max_entries: usize) -> Self {
        Self {
            ttl,
            max_entries,
            seen: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn prune_at(&mut self, now: SystemTime) {
        while let Some((id, at)) = self.order.front() {
            let expired = now
                .duration_since(*at)
                .is_ok_and(|elapsed| elapsed >= self.ttl);
            let stale = self.seen.get(id) != Some(at);
            if expired || stale {
                let (id, at) = self.order.pop_front().expect("front exists");
                if self.seen.get(&id) == Some(&at) {
                    self.seen.remove(&id);
                }
            } else {
                break;
            }
        }
        while self.seen.len() > self.max_entries {
            let Some((id, at)) = self.order.pop_front() else {
                break;
            };
            if self.seen.get(&id) == Some(&at) {
                self.seen.remove(&id);
            }
        }
    }

    /// Whether `message_id` was recently recorded.
    #[allow(dead_code)]
    pub fn is_duplicate(&mut self, message_id: &str) -> bool {
        self.is_duplicate_at(message_id, SystemTime::now())
    }

    /// `is_duplicate` evaluated at `now`.
    pub fn is_duplicate_at(&mut self, message_id: &str, now: SystemTime) -> bool {
        if self.max_entries == 0 {
            return false;
        }
        self.prune_at(now);
        let Some(id) = dedup_message_id(message_id) else {
            return false;
        };
        self.seen.contains_key(&id)
    }

    /// Records `message_id` as notified now. Callers must skip this for muted accounts.
    #[allow(dead_code)]
    pub fn record(&mut self, message_id: &str) {
        self.record_at(message_id, SystemTime::now());
    }

    /// `record` evaluated at `now`.
    pub fn record_at(&mut self, message_id: &str, now: SystemTime) {
        if self.max_entries == 0 {
            return;
        }
        self.prune_at(now);
        let Some(id) = dedup_message_id(message_id) else {
            return;
        };
        self.seen.insert(id.clone(), now);
        self.order.push_back((id, now));
        self.prune_at(now);
    }

    /// Filters a `NewMail` batch against recently notified IDs and `already_read`.
    /// When `record` is true, every surviving summary's canonical Message-ID is recorded
    /// (including overflow summaries beyond `NAMED`). Returned `named` is capped at `NAMED`.
    pub fn filter_new_mail(
        &mut self,
        news: &NewMail,
        already_read: impl Fn(&str) -> bool,
        record: bool,
    ) -> NewMail {
        self.filter_new_mail_at(news, already_read, record, SystemTime::now())
    }

    /// `filter_new_mail` evaluated at `now`.
    pub fn filter_new_mail_at(
        &mut self,
        news: &NewMail,
        already_read: impl Fn(&str) -> bool,
        record: bool,
        now: SystemTime,
    ) -> NewMail {
        let mut dropped: HashSet<&str> = HashSet::new();
        let mut surviving: Vec<Summary> = Vec::new();
        let mut to_record: Vec<String> = Vec::new();
        let mut batch_seen: HashSet<String> = HashSet::new();

        for summary in &news.named {
            let key = summary
                .message_ids
                .last()
                .and_then(|id| dedup_message_id(id));
            if let Some(ref id) = key
                && (self.is_duplicate_at(id, now)
                    || already_read(id)
                    || !batch_seen.insert(id.clone()))
            {
                dropped.insert(summary.id.as_str());
                continue;
            }
            if record && let Some(id) = key {
                to_record.push(id);
            }
            surviving.push(summary.clone());
        }

        if record {
            for id in to_record {
                self.record_at(&id, now);
            }
        }

        let fresh: Vec<String> = news
            .fresh
            .iter()
            .filter(|id| !dropped.contains(id.as_str()))
            .cloned()
            .collect();
        // `fresh` has mail that is not told about too (`new_important_mail`).
        let more = news.more + surviving.len().saturating_sub(NAMED);
        surviving.truncate(NAMED);
        NewMail {
            fresh,
            named: surviving,
            more,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use nimbra_core::testing::Fake;

    use super::*;
    use crate::data::Row;

    fn dedup_row(account: Option<&str>, id: &str, ids: &[&str], timestamp_ms: i64) -> Mail {
        Mail {
            row: Row {
                id: Some(id.to_string()),
                account: account.map(str::to_string),
                latest_message_id: ids.last().map(|s| s.to_string()),
                message_count: ids.len().max(1),
                snippet: "Hello".into(),
                timestamp_ms,
                ..Row::default()
            },
            message_ids: normalize_message_ids(ids.iter().copied()),
            ..Mail::default()
        }
    }

    fn summary_with_id(id: &str, message_id: Option<&str>) -> Summary {
        let mut s = Fake::thread(id, &["INBOX", "UNREAD"], 1);
        s.message_ids = message_id.map(str::to_string).into_iter().collect();
        s
    }

    #[test]
    fn dedup_message_id_lowercases_domain_and_keeps_left_case() {
        assert_eq!(
            dedup_message_id(" <AbC@EXAMPLE.COM> "),
            Some("<AbC@example.com>".into())
        );
        assert_eq!(
            dedup_message_id("AbC@Sub.Example.COM"),
            Some("<AbC@sub.example.com>".into())
        );
        assert_eq!(
            dedup_message_id("<a@b@EXAMPLE.COM>"),
            Some("<a@b@example.com>".into())
        );
        assert_eq!(dedup_message_id("<no-at-sign>"), None);
        assert_eq!(dedup_message_id("<@example.com>"), None);
        assert_eq!(dedup_message_id("<local@>"), None);
        assert_eq!(dedup_message_id("<@>"), None);
        assert_eq!(dedup_message_id(""), None);
        assert_eq!(dedup_message_id("<>"), None);
        assert_eq!(dedup_message_id("<has space@example.com>"), None);
        assert_ne!(
            dedup_message_id("<AbC@example.com>"),
            dedup_message_id("<abc@example.com>")
        );
    }

    #[test]
    fn deduplicate_skips_missing_invalid_and_same_account_rows() {
        let rows = vec![
            dedup_row(Some("a"), "no-id", &[], 500),
            dedup_row(Some("b"), "invalid-id", &["no-at-sign"], 400),
            dedup_row(Some("a"), "same-1", &["<m1@example.com>"], 300),
            dedup_row(Some("a"), "same-2", &["<m1@example.com>"], 200),
            dedup_row(None, "none-1", &["<m2@example.com>"], 150),
            dedup_row(None, "none-2", &["<m2@example.com>"], 100),
        ];
        let groups = deduplicate(rows, DuplicateUnread::AnyUnread, |_| 0);
        assert_eq!(groups.len(), 6);
        assert!(groups.iter().all(|g| g.duplicates.is_empty()));
    }

    #[test]
    fn deduplicate_domain_case_and_local_case() {
        let rows = vec![
            dedup_row(Some("a"), "r1", &["<AbC@EXAMPLE.COM>"], 100),
            dedup_row(Some("b"), "r2", &["<AbC@example.com>"], 200),
            dedup_row(Some("c"), "r3", &["<abc@example.com>"], 300),
        ];
        let groups = deduplicate(rows, DuplicateUnread::AnyUnread, |a| match a {
            Some("a") => 0,
            Some("b") => 1,
            _ => 2,
        });
        assert_eq!(groups.len(), 2);
        // Newest group first: r3 has different local-part case so stays separate.
        assert_eq!(groups[0].primary.id.as_deref(), Some("r3"));
        assert!(groups[0].duplicates.is_empty());
        // r1 and r2 match on domain-lowercased ID; merged timestamp is max (200), primary is a.
        assert_eq!(groups[1].primary.id.as_deref(), Some("r1"));
        assert_eq!(groups[1].duplicates.len(), 1);
        assert_eq!(groups[1].duplicates[0].id.as_deref(), Some("r2"));
        assert_eq!(groups[1].timestamp_ms, 200);
    }

    #[test]
    fn deduplicate_subsets_transitively_and_keeps_diverged_threads_apart() {
        let rows = vec![
            dedup_row(Some("b"), "sub-b", &["<m1@x>"], 100),
            dedup_row(Some("c"), "sub-c", &["<m1@x>"], 120),
            dedup_row(Some("a"), "sup-a", &["<m1@x>", "<m2@x>"], 200),
            dedup_row(Some("d"), "div-d", &["<m1@x>", "<m3@x>"], 250),
        ];
        let rank = |a: Option<&str>| match a {
            Some("a") => 0,
            Some("b") => 1,
            Some("c") => 2,
            _ => 3,
        };
        let groups = deduplicate(rows, DuplicateUnread::AnyUnread, rank);
        assert_eq!(groups.len(), 2);
        // Diverged thread stays separate from sup-a.
        assert_eq!(groups[0].primary.id.as_deref(), Some("div-d"));
        assert!(groups[0].duplicates.is_empty());
        // Both single-message subsets collapse under sup-a transitively.
        assert_eq!(groups[1].primary.id.as_deref(), Some("sup-a"));
        let dup_ids: Vec<_> = groups[1]
            .duplicates
            .iter()
            .filter_map(|r| r.id.as_deref())
            .collect();
        assert_eq!(dup_ids, vec!["sub-b", "sub-c"]);

        // A second thread in account "a" never collapses into sup-a even when another account matches.
        let with_same_account = vec![
            dedup_row(Some("a"), "sup-a", &["<m1@x>", "<m2@x>"], 200),
            dedup_row(Some("b"), "sub-b", &["<m1@x>"], 100),
            dedup_row(Some("a"), "other-a", &["<m1@x>"], 90),
        ];
        let groups = deduplicate(with_same_account, DuplicateUnread::AnyUnread, rank);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].primary.id.as_deref(), Some("sup-a"));
        assert_eq!(groups[0].duplicates.len(), 1);
        assert_eq!(groups[0].duplicates[0].id.as_deref(), Some("sub-b"));
        assert_eq!(groups[1].primary.id.as_deref(), Some("other-a"));
        assert!(groups[1].duplicates.is_empty());
    }

    #[test]
    fn deduplicate_primary_selection_is_deterministic_and_ignores_loaded() {
        let rank = |a: Option<&str>| match a {
            Some("default") => 0,
            Some("second") => 1,
            _ => 2,
        };

        // 1. Larger message_count wins even if rank is worse and loaded is false.
        let mut r_small = dedup_row(Some("default"), "small", &["<m@x>"], 100);
        r_small.loaded = true;
        let mut r_big = dedup_row(Some("second"), "big", &["<m@x>"], 200);
        r_big.message_count = 3;
        let g = deduplicate(vec![r_small, r_big], DuplicateUnread::AnyUnread, rank);
        assert_eq!(g[0].primary.id.as_deref(), Some("big"));

        // 2. Non-empty trimmed snippet beats blank snippet (e.g. IMAP vs Gmail).
        let mut r_blank = dedup_row(Some("default"), "blank", &["<m@x>"], 100);
        r_blank.snippet = "   ".into();
        r_blank.loaded = true;
        let r_filled = dedup_row(Some("second"), "filled", &["<m@x>"], 200);
        let g = deduplicate(vec![r_blank, r_filled], DuplicateUnread::AnyUnread, rank);
        assert_eq!(g[0].primary.id.as_deref(), Some("filled"));

        // 3. Lowest account_rank wins.
        let r_second = dedup_row(Some("second"), "s", &["<m@x>"], 100);
        let r_default = dedup_row(Some("default"), "d", &["<m@x>"], 200);
        let g = deduplicate(vec![r_second, r_default], DuplicateUnread::AnyUnread, rank);
        assert_eq!(g[0].primary.id.as_deref(), Some("d"));

        // 4. Earliest timestamp_ms wins when account_rank ties.
        let r_later = dedup_row(Some("second"), "later", &["<m@x>"], 200);
        let r_earlier = dedup_row(Some("third"), "earlier", &["<m@x>"], 100);
        let g = deduplicate(vec![r_later, r_earlier], DuplicateUnread::AnyUnread, |_| 0);
        assert_eq!(g[0].primary.id.as_deref(), Some("earlier"));

        // 5. Lexicographical account then id when everything else ties.
        let r_z = dedup_row(Some("z"), "1", &["<m@x>"], 100);
        let r_a = dedup_row(Some("a"), "2", &["<m@x>"], 100);
        let g = deduplicate(vec![r_z, r_a], DuplicateUnread::AnyUnread, |_| 0);
        assert_eq!(g[0].primary.id.as_deref(), Some("2"));
    }

    #[test]
    fn deduplicate_merges_flags_and_computes_unread_overlap() {
        let mut a = dedup_row(Some("a"), "a1", &["<m@x>"], 100);
        a.unread = true;
        a.starred = false;
        a.has_attachments = Some(false);
        a.has_invite = None;

        let mut b = dedup_row(Some("b"), "b1", &["<m@x>"], 200);
        b.unread = false;
        b.starred = true;
        b.has_attachments = None;
        b.has_invite = Some(true);

        let any_unread = deduplicate(
            vec![a.clone(), b.clone()],
            DuplicateUnread::AnyUnread,
            |_| 0,
        );
        assert!(any_unread[0].unread);
        assert!(any_unread[0].starred);
        assert_eq!(any_unread[0].has_attachments, None);
        assert_eq!(any_unread[0].has_invite, Some(true));
        assert_eq!(any_unread[0].timestamp_ms, 200);
        // Raw primary row stays untouched.
        assert!(!any_unread[0].primary.starred);
        assert_eq!(any_unread[0].primary.timestamp_ms, 100);
        assert_eq!(duplicate_unread_overlap(&any_unread), 0);

        let any_read = deduplicate(vec![a.clone(), b], DuplicateUnread::AnyRead, |_| 0);
        assert!(!any_read[0].unread);
        assert_eq!(duplicate_unread_overlap(&any_read), 1);

        // Both unread: overlap is 1 in both modes.
        let mut b_unread = dedup_row(Some("b"), "b2", &["<m@x>"], 200);
        b_unread.unread = true;
        b_unread.has_attachments = Some(false);
        let both_unread = deduplicate(vec![a, b_unread], DuplicateUnread::AnyUnread, |_| 0);
        assert!(both_unread[0].unread);
        assert_eq!(both_unread[0].has_attachments, Some(false));
        assert_eq!(duplicate_unread_overlap(&both_unread), 1);
    }

    #[test]
    fn deduplicator_normalizes_expires_and_evicts_oldest() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        let mut dedup = Deduplicator::with_limits(Duration::from_secs(60), 2);

        assert!(!dedup.is_duplicate_at("<AbC@EXAMPLE.COM>", t0));
        dedup.record_at("<AbC@EXAMPLE.COM>", t0);
        assert!(dedup.is_duplicate_at("<AbC@example.com>", t0));
        assert!(!dedup.is_duplicate_at("<abc@example.com>", t0));
        assert!(!dedup.is_duplicate_at("no-at-sign", t0));

        // Clock moving backward keeps entry alive.
        assert!(dedup.is_duplicate_at("<AbC@example.com>", t0 - Duration::from_secs(5)));

        // Re-record refreshes position so the other entry is evicted first.
        dedup.record_at("<second@example.com>", t0 + Duration::from_secs(10));
        dedup.record_at("<AbC@example.com>", t0 + Duration::from_secs(20));
        dedup.record_at("<third@example.com>", t0 + Duration::from_secs(30));
        assert!(dedup.is_duplicate_at("<AbC@example.com>", t0 + Duration::from_secs(30)));
        assert!(dedup.is_duplicate_at("<third@example.com>", t0 + Duration::from_secs(30)));
        assert!(!dedup.is_duplicate_at("<second@example.com>", t0 + Duration::from_secs(30)));

        // Past TTL expires cleanly.
        assert!(!dedup.is_duplicate_at("<AbC@example.com>", t0 + Duration::from_secs(80)));
        assert!(!dedup.is_duplicate_at("<third@example.com>", t0 + Duration::from_secs(90)));

        // Zero capacity never records or reports duplicates.
        let mut disabled = Deduplicator::with_limits(Duration::from_secs(60), 0);
        disabled.record_at("<a@example.com>", t0);
        assert!(!disabled.is_duplicate_at("<a@example.com>", t0));
    }

    #[test]
    fn filter_new_mail_deduplicates_named_overflow_and_respects_record_flag() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        let mut dedup = Deduplicator::new();
        let news = NewMail {
            fresh: vec!["t1", "t2", "t3", "t4", "t5", "t6"]
                .into_iter()
                .map(String::from)
                .collect(),
            named: vec![
                summary_with_id("t1", Some("<m1@EXAMPLE.COM>")),
                summary_with_id("t2", Some("<m2@example.com>")),
                summary_with_id("t3", Some("<m3@example.com>")),
                summary_with_id("t4", Some("<m4@example.com>")),
                summary_with_id("t5", Some("<m1@example.com>")),
                summary_with_id("t6", None),
            ],
            more: 0,
        };

        // Muted account (record = false): does not pollute deduplicator.
        let muted = dedup.filter_new_mail_at(&news, |id| id == "<m2@example.com>", false, t0);
        assert_eq!(muted.fresh, vec!["t1", "t3", "t4", "t6"]);
        assert_eq!(muted.named.len(), NAMED);
        assert_eq!(muted.more, 1);
        assert!(!dedup.is_duplicate_at("<m1@example.com>", t0));

        // Delivered account (record = true): records all surviving inspected IDs including overflow.
        let delivered = dedup.filter_new_mail_at(&news, |id| id == "<m2@example.com>", true, t0);
        assert_eq!(delivered.fresh, vec!["t1", "t3", "t4", "t6"]);
        let ids: Vec<_> = delivered.named.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, vec!["t1", "t3", "t4"]);
        assert_eq!(delivered.more, 1);
        assert!(dedup.is_duplicate_at("<m1@example.com>", t0));
        assert!(!dedup.is_duplicate_at("<m2@example.com>", t0));
        assert!(dedup.is_duplicate_at("<m3@example.com>", t0));
        assert!(dedup.is_duplicate_at("<m4@example.com>", t0));

        // Second account receiving copies of the same burst stays quiet for all recorded IDs.
        let second = NewMail {
            fresh: vec!["x1", "x4", "x5"]
                .into_iter()
                .map(String::from)
                .collect(),
            named: vec![
                summary_with_id("x1", Some("<m1@example.com>")),
                summary_with_id("x4", Some("<m4@example.com>")),
                summary_with_id("x5", Some("<m5@example.com>")),
            ],
            more: 0,
        };
        let filtered = dedup.filter_new_mail_at(&second, |_| false, true, t0);
        assert_eq!(filtered.fresh, vec!["x5"]);
        assert_eq!(filtered.named.len(), 1);
        assert_eq!(filtered.named[0].id, "x5");
        assert_eq!(filtered.more, 0);
    }

    #[test]
    fn fresh_summaries_screens_blocked_and_respects_limit() {
        let fake = Fake::new("me@example.com");
        let client: Arc<mail::Client> = fake.clone();
        let store = Store::temp();
        for i in 0..5 {
            fake.add(Fake::thread(&format!("t{i}"), &["INBOX", "UNREAD"], i));
        }
        nimbra_core::blocking::set(&store, "t4@example.com", true).unwrap();
        let ids: Vec<String> = (0..5).map(|i| format!("t{i}")).collect();
        let (screened, summaries) = fresh_summaries(&*client, Some(&store), ids, 4);
        assert_eq!(screened.len(), 4);
        assert_eq!(summaries.len(), 4);
    }
}
