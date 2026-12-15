//! The mail kept on this Mac: each account's encrypted mail database
//! (`nimbra_core::mailstore`). Mailboxes open from it, page through it (the network only
//! past what it holds), follow the change feed in every mailbox at once, keep what was
//! opened, answer search offline, and fill in older mail in the background, back as far
//! as Settings says.

#[path = "kept/refresh.rs"]
mod refresh;

use super::*;
use nimbra_core::listing;
use nimbra_core::mailstore::{self, Backfill, MailStore, Pace, SyncLimit, Window};

/// How often what is kept is trimmed to the window and the budget while Nimbra runs.
const UPKEEP_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// The fill's pace for Gmail over IMAP once its rows are listed, which has no quota of
/// Nimbra's own to space it (the Gmail API's has): a step a minute rather than a second.
/// Such a step is 10 conversations' whole messages, attachments too; listing (50 rows a
/// step) is cheap and keeps the usual pace (`repace_fills`). Gmail allows an account about
/// 2,500 MB of IMAP downloads a day and holds it back for hours past that: 1,440 steps of
/// 10 conversations stays under it while a conversation averages less than about 170 KB.
/// A 100,000-message account filling at a step a second ran into it.
// ponytail: a fixed pause, so an attachment-heavy mailbox can still reach the limit (the cooldown then waits it out); a byte budget per day in nimbra-core's fill is the real fix.
const GMAIL_IMAP_PACE: Pace = Pace {
    pause: Duration::from_secs(60),
    longest_wait: Duration::from_secs(10 * 60),
};

/// A page of the store's rows asked for at once while scrolling.
const KEPT_PAGE: usize = 50;

/// How often the sidebar and Settings are redrawn while a fill is under way.
const FILL_TICK: Duration = Duration::from_secs(2);
/// How long the sidebar says the download finished before it folds the note away.
const DOWNLOADED_FOR: Duration = Duration::from_secs(4);

/// Whether the server asked to slow down (too many requests, or the quota used up), after
/// the engine's own tries.
pub(super) fn is_busy(error: &anyhow::Error) -> bool {
    error.is::<mail::RateLimited>()
}

/// Gmail's IMAP reply once the account is over its bandwidth limit, which the engine does
/// not take for one: a bare `NO System Error (Failure)`. Only Gmail's (`Nimbra::limited`).
// ponytail: matched on words here; belongs in nimbra-core's `limited_said`, drop once it's there.
pub(super) fn gmail_limit_said(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .to_string()
            .to_ascii_lowercase()
            .contains("system error (failure)")
    })
}

/// A JMAP read that could not get a request slot can wait for the next
/// page or sync attempt. Keep reporting failed edits that were not queued.
fn retry_read(error: &anyhow::Error) -> bool {
    is_busy(error) || error.is::<mail::Busy>()
}

/// Whether a failed check is kept quiet (tried again at the next check): whenever the
/// server only asked to slow down, also for one the user asked for (Reload). A rate limit
/// passes by itself; Nimbra waits it out rather than saying so.
pub(super) fn quiet_failure(busy: bool) -> bool {
    busy
}

/// Marks a next-page token as the store's cursor rather than a server's page token. A
/// control character, which no server token has.
const KEPT_MARK: &str = "\u{1}kept:";

/// The store's cursor, as kept among the next-page tokens.
pub(super) fn kept_token(cursor: &str) -> String {
    format!("{KEPT_MARK}{cursor}")
}

/// The store's cursor in a next-page token, when it is one.
pub(super) fn as_kept(token: &str) -> Option<&str> {
    token.strip_prefix(KEPT_MARK)
}

/// Where the page after a store page starts, as a next-page token: none at the end.
pub(super) fn next_token(more: bool, cursor: Option<String>) -> Option<String> {
    cursor.filter(|_| more).map(|cursor| kept_token(&cursor))
}

/// The labels a change adds and takes off, as the store keeps them, so every kept mailbox
/// shows it before the change feed confirms it.
pub(super) fn relabeling(
    change: mail::Change,
) -> (&'static [&'static str], &'static [&'static str]) {
    use mail::Change::*;
    match change {
        Archive => (&[], &["INBOX"]),
        Unarchive => (&["INBOX"], &[]),
        Trash => (&["TRASH"], &["INBOX"]),
        Untrash => (&["INBOX"], &["TRASH"]),
        Star => (&["STARRED"], &[]),
        Unstar => (&[], &["STARRED"]),
        MarkRead => (&[], &["UNREAD"]),
        MarkUnread => (&["UNREAD"], &[]),
        Spam => (&["SPAM"], &["INBOX"]),
        NotSpam => (&["INBOX"], &["SPAM"]),
    }
}

/// A row read from the store, ready to draw (and marked with its account when the list
/// mixes accounts).
pub(super) fn kept_mail(row: crate::data::Row, account: Option<&str>) -> Mail {
    let mut mail = Mail::from(row);
    if let Some(account) = account {
        mail.account = Some(account.to_string());
    }
    mail.refresh_time();
    mail
}

/// A push for a different folder can leave every visible summary unchanged.
/// Compare membership and metadata in order, ignoring only locally loaded bodies.
fn same_page(shown: &[Mail], fresh: &[Mail]) -> bool {
    shown.len() == fresh.len()
        && shown.iter().zip(fresh).all(|(a, b)| {
            a.id.is_some()
                && a.id == b.id
                && a.account == b.account
                && a.timestamp_ms == b.timestamp_ms
                && a.message_count == b.message_count
                && a.thread == b.thread
                && a.sender == b.sender
                && a.sender_address == b.sender_address
                && a.subject == b.subject
                && a.snippet == b.snippet
                && a.unread == b.unread
                && a.starred == b.starred
                && a.labels == b.labels
                && a.message_labels == b.message_labels
                && a.listed_in == b.listed_in
                && a.has_attachments == b.has_attachments
                && a.authenticity == b.authenticity
                && a.brand_domain == b.brand_domain
        })
}

/// The window in effect for an account, from the setting (`keep_mail_for`: its own,
/// else every account's).
pub(super) fn window_of(settings: &crate::settings::Settings, account: &str) -> Window {
    settings.keep_mail_for(account)
}

/// The Settings hint under "Keep mail on this Mac for": how far the fill has come.
pub(super) fn fill_hint(progress: &mailstore::Progress) -> Option<String> {
    if progress.done {
        let oldest = progress.oldest_ms?;
        let date = crate::when::millis(oldest, crate::when::MONTH_YEAR);
        if date.is_empty() {
            return None;
        }
        return Some(t!("app-kept-through", date = date).to_string());
    }
    if progress.running && progress.listed && progress.without_messages > 0 {
        return Some(
            t!(
                "app-kept-downloading",
                n = progress.without_messages,
                count = crate::i18n::number(progress.without_messages)
            )
            .to_string(),
        );
    }
    if progress.running && progress.threads > 0 {
        return Some(
            t!(
                "app-kept-filling",
                n = progress.threads,
                count = crate::i18n::number(progress.threads)
            )
            .to_string(),
        );
    }
    None
}

/// How far the messages are downloaded, for a bar: the share of the conversations kept
/// with their messages. `None` while their rows are still coming (no total yet), and once
/// it is done or stopped.
pub(super) fn fill_fraction(progress: &mailstore::Progress) -> Option<f32> {
    let total = progress.with_messages + progress.without_messages;
    (progress.running && !progress.done && progress.listed && total > 0)
        .then(|| progress.with_messages as f32 / total as f32)
}

/// One account's next page in every account's mailbox: its id, the token it was asked
/// from, and its rows with where the page after starts.
pub(super) type MoreOf = (String, String, anyhow::Result<(Vec<Mail>, Option<String>)>);

/// The next page of every account in every account's mailbox, put in the list (`pages`:
/// each account's next-page token, moved on). An answer for a page no longer next is left
/// out. The first error, if any.
pub(super) fn more_of_every(
    list: &mut Vec<Mail>,
    known: &HashSet<ThreadKey>,
    pages: &mut HashMap<String, String>,
    results: Vec<MoreOf>,
) -> Option<anyhow::Error> {
    let mut first_error = None;
    for (id, page, result) in results {
        if pages.get(&id) != Some(&page) {
            continue;
        }
        match result {
            Ok((rows, next)) => {
                match next {
                    Some(next) => pages.insert(id.clone(), next),
                    None => pages.remove(&id),
                };
                list.extend(rows.into_iter().filter(|mail| {
                    let thread = mail.id.clone().unwrap_or_default();
                    !known.contains(&(thread, id.clone()))
                }));
            }
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    listing::sort_newest_first(list);
    first_error
}

impl Nimbra {
    /// An account's kept mail, once its database is open.
    pub(super) fn db_of(&self, account: &str) -> Option<Arc<MailStore>> {
        self.dbs.get(account).cloned()
    }

    /// The label a mailbox of the account shown is kept under (`None` inside for one that
    /// is not a label), or `None` when the store does not keep it: a search, Snoozed,
    /// every account's, a label not known yet.
    pub(super) fn kept_label(&self, view: View) -> Option<Option<String>> {
        let label = match view {
            View::Label(index) => Some(self.labels.get(index)?.id.clone()),
            _ => None,
        };
        mailstore::stored_name(view, label.as_deref())?;
        Some(label)
    }

    /// Whether the open mailbox lists from the store.
    pub(super) fn lists_kept(&self, view: View) -> bool {
        self.kept_label(view).is_some() && self.dbs.contains_key(&self.account_id)
    }

    /// Opens an account's mail database (first time: brings in what the record store kept),
    /// keeps it to the window chosen in Settings and trims it to that window and the
    /// engine's contents budget (1 GB). Blocking (disk): off the main thread.
    pub(super) fn open_db(store: &crate::store::Store, window: Window) -> Option<Arc<MailStore>> {
        match MailStore::for_store(store) {
            Ok(db) => {
                // A new window prunes by itself.
                let trimmed = match db.window() {
                    Ok(kept) if kept == window => db.prune(),
                    _ => db.set_window(window),
                };
                if trimmed.is_err() {
                    eprintln!("nimbra: could not trim the kept mail");
                }
                Some(db)
            }
            Err(_) => {
                // Never the error's text: it could name a path with the account in it.
                eprintln!("nimbra: kept mail unavailable; listing from the server");
                None
            }
        }
    }

    /// An account's database is open: it is used from now on.
    pub(super) fn db_opened(
        &mut self,
        account: String,
        db: Arc<MailStore>,
        cx: &mut Context<Self>,
    ) {
        if !self.keeps(&account) {
            return;
        }
        // Its connection is made before its database opens: from now on it looks in the
        // database for rows it listed before, a relaunch ago too, instead of fetching them.
        if let Some(client) = self.client_for(Some(&account)) {
            client.keep_listed_in(&db);
        }
        // The user may have changed the preference while the store opened.
        db.set_window_soon(self.settings.keep_mail_for(&account));
        db.set_budget_soon(self.settings.budget_for(&account));
        self.dbs.insert(account, db);
        self.tend_fills(cx);
    }

    /// An account signed out or removed: its database and its fill are let go (the
    /// engine closes the database before its folder is removed). Let go off the main
    /// thread: the last hold on a database waits for the writes handed to it.
    pub(super) fn forget_db(&mut self, account: &str) {
        if let Some(fill) = self.fills.remove(account) {
            fill.stop();
        }
        self.paced_fills.remove(account);
        if let Some(db) = self.dbs.remove(account) {
            std::thread::spawn(move || drop(db));
        }
    }

    /// Starts, pauses or resumes each account's background fill. It runs once a mailbox
    /// was checked from the store this session, and waits while a page is loading or a
    /// message is being sent, so it never stands in the way.
    pub(super) fn tend_fills(&mut self, cx: &mut Context<Self>) {
        if !self.fill_ready {
            return;
        }
        let conditions = crate::integration::conditions();
        let busy = self.loading_more || !self.sends.is_empty();
        let accounts: Vec<String> = self.dbs.keys().cloned().collect();
        self.fills.retain(|account, fill| {
            let keep = accounts.contains(account);
            if !keep {
                fill.stop();
            }
            keep
        });
        self.paced_fills
            .retain(|account| accounts.contains(account));
        self.repace_fills();
        for account in accounts {
            let limit = self.settings.sync_for(&account);
            if limit == SyncLimit::OnDemand {
                self.fills.remove(&account);
                continue;
            }
            let Some(client) = self.client_for(Some(&account)) else {
                continue;
            };
            let Some(db) = self.db_of(&account) else {
                continue;
            };
            let cooling = self.cooling_left(&account).is_some();
            let pace = if self.paced_fills.contains(&account) {
                GMAIL_IMAP_PACE
            } else {
                Pace::default()
            };
            let adaptive = self.kind_of(&account) == Some(AccountKind::Jmap);
            let fill = self.fills.entry(account).or_insert_with(|| {
                Backfill::start_with_conditions(client, db, pace, adaptive, limit, conditions)
            });
            fill.set_conditions(conditions);
            if busy || cooling {
                fill.pause();
            } else {
                fill.resume();
            }
        }
        self.watch_fills(cx);
    }

    /// A Gmail-over-IMAP fill that has listed every row goes on to whole messages, which
    /// Gmail's bandwidth limit counts: it is stopped, for `tend_fills` to start it again at
    /// `GMAIL_IMAP_PACE`. Returns whether one was.
    fn repace_fills(&mut self) -> bool {
        let due: Vec<String> = self
            .fills
            .iter()
            .filter(|(account, fill)| {
                let now = fill.progress();
                now.listed
                    && !now.done
                    && !self.paced_fills.contains(*account)
                    && self.gmail_imap(account)
            })
            .map(|(account, _)| account.clone())
            .collect();
        for account in &due {
            if let Some(fill) = self.fills.remove(account) {
                fill.stop();
            }
            self.paced_fills.insert(account.clone());
        }
        !due.is_empty()
    }

    /// Redraws every `FILL_TICK` while a fill is under way, so the sidebar and Settings
    /// show how far it has come; stops once none is.
    pub(super) fn watch_fills(&mut self, cx: &mut Context<Self>) {
        if self.watching_fills || self.downloading().is_none() {
            return;
        }
        self.watching_fills = true;
        self.downloaded = None;
        self.glide_bars();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FILL_TICK).await;
                let going = this
                    .update(cx, |this, cx| {
                        let conditions = crate::integration::conditions();
                        if conditions.network_constrained || conditions.power_constrained {
                            this.watching_fills = false;
                            return false;
                        }
                        cx.notify();
                        if this.repace_fills() {
                            this.tend_fills(cx);
                        }
                        this.glide_bars();
                        let going = this.downloading().is_some();
                        let done = this.fills_just_done();
                        this.watching_fills = going;
                        // Finished, not stopped: said a moment, then folded away.
                        if !going && done {
                            this.downloaded = Some(false);
                        }
                        going
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
            cx.background_executor().timer(DOWNLOADED_FOR).await;
            this.update(cx, |this, cx| {
                if this.downloaded.is_some() {
                    this.downloaded = Some(true);
                    cx.notify();
                }
            })
            .ok();
            cx.background_executor().timer(sidebar::FOLD).await;
            this.update(cx, |this, cx| {
                if this.downloaded == Some(true) {
                    this.downloaded = None;
                    this.bars.clear();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// A fill under watch has just finished, before the next tick says so (`downloaded`).
    pub(super) fn fills_just_done(&self) -> bool {
        self.watching_fills && self.fills.values().any(|f| f.progress().done)
    }

    /// Each download bar's next mark: where it is now, the one before kept to glide from.
    fn glide_bars(&mut self) {
        let mut now: Vec<(Option<String>, f32)> = self
            .fills
            .iter()
            .filter_map(|(account, fill)| {
                Some((Some(account.clone()), fill_fraction(&fill.progress())?))
            })
            .collect();
        now.extend(self.downloading().and_then(|(f, _)| f).map(|f| (None, f)));
        for (key, to) in now {
            let bar = self.bars.entry(key).or_insert((to, to));
            *bar = (bar.1, to);
        }
    }

    /// A download bar's marks to glide between (`glide_bars`), or `to` when it has none yet.
    pub(super) fn bar(&self, key: Option<&str>, to: f32) -> (f32, f32) {
        self.bars
            .get(&key.map(String::from))
            .copied()
            .unwrap_or((to, to))
    }

    /// The fills under way, for the sidebar: how far the messages are, every account's
    /// together (`None` while any account's rows are still coming), and the account when
    /// only one is. `None` when no fill is under way.
    pub(super) fn downloading(&self) -> Option<(Option<f32>, Option<String>)> {
        let going: Vec<(&String, mailstore::Progress)> = self
            .fills
            .iter()
            .map(|(account, fill)| (account, fill.progress()))
            .filter(|(_, p)| p.running && !p.done)
            .collect();
        let only = match going.as_slice() {
            [] => return None,
            [(account, _)] => Some((*account).clone()),
            _ => None,
        };
        let fraction = going.iter().all(|(_, p)| p.listed).then(|| {
            let with: u64 = going.iter().map(|(_, p)| p.with_messages).sum();
            let without: u64 = going.iter().map(|(_, p)| p.without_messages).sum();
            with as f32 / (with + without).max(1) as f32
        });
        Some((fraction, only))
    }

    /// A page of the list did not load. When the server asked to slow down, it is tried
    /// again quietly after a pause, longer each time (a rate limit passes), and never said.
    /// Any other failure is said at once.
    pub(super) fn page_failed(&mut self, view: View, error: anyhow::Error, cx: &mut Context<Self>) {
        let waits = retry_read(&error) || self.limited(&self.account_id, &error);
        self.page_failures += 1;
        // A rate limit: tried again quietly, waiting longer each time, never said.
        if waits {
            if self.limited(&self.account_id, &error) {
                self.cool_down(&self.account_id.clone(), cx);
            }
            let wait = first_sync::busy_wait(self.page_failures);
            // Never the error's text: it is the server's.
            eprintln!(
                "nimbra: a page did not load; trying again in {} s",
                wait.as_secs()
            );
            // Held as loading meanwhile, so drawing does not ask at once, and the fills wait.
            self.loading_more = true;
            self.pause_fills();
            let generation = self.account_gen;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    if this.account_gen == generation {
                        this.loading_more = false;
                        this.tend_fills(cx);
                        cx.notify(); // drawing asks again
                    }
                })
                .ok();
            })
            .detach();
            return;
        }
        self.page_failures = 0;
        self.more_failed.insert(view);
        self.fail(error, cx);
    }

    /// A check failed. One the server asked to slow down is tried again at the next check,
    /// without a word. Any other failure is said.
    pub(super) fn check_failed(
        &mut self,
        _shown: bool,
        error: anyhow::Error,
        cx: &mut Context<Self>,
    ) {
        let busy = self.held_by_limit(&error);
        if busy {
            self.check_failures += 1;
        }
        if self.limited(&self.account_id, &error) {
            self.cool_down(&self.account_id.clone(), cx);
        }
        if quiet_failure(busy) {
            eprintln!("nimbra: the server asked to slow down; checking again next time");
            self.sync_owed = true;
            cx.notify();
            return;
        }
        self.check_failures = 0;
        self.fail(error, cx);
    }

    /// Holds every fill after the page under way (a page of the list is wanted).
    pub(super) fn pause_fills(&mut self) {
        for fill in self.fills.values() {
            fill.pause();
        }
    }

    /// Compare effective choices so changing a default leaves overridden accounts
    /// alone. A count change never prunes mail. Dropping a worker stops it after
    /// any request already in flight.
    pub(super) fn change_history(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut crate::settings::Settings),
    ) {
        let before: Vec<_> = self
            .dbs
            .keys()
            .map(|id| {
                (
                    id.clone(),
                    self.settings.sync_for(id),
                    self.settings.keep_mail_for(id),
                    self.settings.budget_for(id),
                )
            })
            .collect();
        change(&mut self.settings);
        self.save_settings(cx);
        for (id, limit, window, budget) in before {
            let next_budget = self.settings.budget_for(&id);
            let next = self.settings.keep_mail_for(&id);
            if next != window || next_budget != budget || self.settings.sync_for(&id) != limit {
                self.fills.remove(&id);
            }
            if next != window {
                self.dbs[&id].set_window_soon(next);
            }
            if next_budget != budget {
                self.dbs[&id].set_budget_soon(next_budget);
            }
        }
        self.tend_fills(cx);
        cx.notify();
    }

    /// Trims every account's kept mail to the window and the contents budget.
    pub(super) fn prune_kept(&mut self, cx: &mut Context<Self>) {
        let dbs: Vec<Arc<MailStore>> = self.dbs.values().cloned().collect();
        cx.background_spawn(async move {
            for db in dbs {
                if db.prune().is_err() {
                    eprintln!("nimbra: could not trim the kept mail");
                }
            }
        })
        .detach();
    }

    /// Trims what is kept once a day while Nimbra stays open (it is trimmed at launch as
    /// each database opens).
    pub(super) fn watch_upkeep(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(UPKEEP_EVERY).await;
                if this.update(cx, |this, cx| this.prune_kept(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(super) fn kept_hint(&self, account: &str) -> Option<String> {
        fill_hint(&self.fills.get(account)?.progress())
    }

    /// Quitting: the fills stop and what was handed to each database's writer is written.
    pub(super) fn close_kept(&mut self, deadline: std::time::Instant) {
        for (_, fill) in self.fills.drain() {
            fill.stop();
        }
        for db in self.dbs.values() {
            if !db.flush(deadline) {
                eprintln!("nimbra: some of the kept mail may not be saved");
            }
        }
    }

    /// A change made here, in every kept mailbox of its account at once. In the order
    /// made (the database's writer takes them in turn), without waiting.
    pub(super) fn relabel_kept(&self, account: &str, id: &str, change: mail::Change) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let (add, remove) = relabeling(change);
        let labels = |labels: &[&str]| labels.iter().map(|l| l.to_string()).collect();
        db.relabel_soon(id, labels(add), labels(remove));
    }

    /// A thread deleted for good (or gone from the server) leaves the store.
    pub(super) fn forget_kept(&self, account: &str, id: &str, cx: &mut Context<Self>) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let id = id.to_string();
        cx.background_spawn(async move {
            db.forget_thread(&id).ok();
        })
        .detach();
    }

    /// Keeps the messages of a thread just loaded, so it opens at once later, offline
    /// too. Without waiting.
    pub(super) fn keep_loaded(&self, account: &str, row: crate::data::Row) {
        if let Some(db) = self.db_of(account) {
            db.keep_content_soon(row);
        }
    }

    /// Checks one thread of `account` again in its kept mail (`mailstore::recheck`), when
    /// the server just said its row is out of date, then brings the open mailbox up to date
    /// if it shows that account's kept mail (its own, or every account's): a row the server
    /// no longer lists there goes.
    pub(super) fn recheck_kept(
        &mut self,
        account: &str,
        client: Arc<mail::Client>,
        thread_id: String,
        cx: &mut Context<Self>,
    ) {
        let Some(db) = self.db_of(account) else {
            return;
        };
        let account = account.to_string();
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { mailstore::recheck(&*client, &db, &thread_id) })
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                if result.is_err() {
                    // Never log subjects or addresses.
                    eprintln!("nimbra: a thread could not be checked again");
                    return;
                }
                let shown = this.mailbox.is_every()
                    || (account == this.account_id && this.lists_kept(this.mailbox));
                if shown {
                    this.refresh(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Brings the open mailbox up to date from its account's kept mail: the change feed
    /// applied to every kept mailbox at once (`mailstore::sync`), then its rows read again
    /// from the top, as deep as it is listed (a mailbox never listed is listed from the
    /// server and kept). False when the store does not keep it, so the caller asks the
    /// server as before.
    pub(super) fn refresh_stored(&mut self, cx: &mut Context<Self>) -> bool {
        let view = self.mailbox;
        let Some(label) = self.kept_label(view) else {
            return false;
        };
        let (Some(client), Some(db)) = (self.connection.clone(), self.db_of(&self.account_id))
        else {
            return false;
        };
        if self.fetching() {
            return true;
        }
        // The loading screen is only for a mailbox never listed before.
        if self.mails.is_empty() && !self.cache.contains_key(&view) {
            self.status = Status::Loading;
        }
        let check = self.checks.start(view, &self.query);
        let asked = Asked::now(self.changes_seen());
        // The account's address once a session per mailbox, as a first listing asks it.
        let first = !self.paged.contains(&view);
        let jmap = self.kind_of(&self.account_id) == Some(AccountKind::Jmap);
        let known_email = if jmap && first {
            self.email_of(&self.account_id)
        } else {
            None
        };
        let need_labels = self.needs_listing_labels();
        let count = need_labels
            || self
                .counted
                .is_none_or(|at| !at.stands(self.changes_seen()));
        let known_ids = listing::count_ids(self.labels.iter().map(|l| l.id.as_str()));
        let depth = self
            .done
            .iter()
            .filter(|done| !**done)
            .count()
            .clamp(listing::PAGE, 500);
        let request = refresh::Refresh {
            observed: self.observed.take(),
            view,
            label,
            depth,
            first,
            jmap,
            known_email,
            need_labels,
            known_ids,
            count,
        };
        let generation = self.account_gen;
        let stamp = self.tally.stamp();
        let store = self.store.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), async move {
                let refresh::Refreshed {
                    email,
                    labels,
                    counts,
                    count_after,
                    mut page,
                    changed,
                } = request.load(&*client, &db)?;
                super::mailbox::screened(store.as_deref(), view, &mut page.rows);
                let rows: Vec<Mail> = page
                    .rows
                    .into_iter()
                    .map(|row| kept_mail(row, None))
                    .collect();
                anyhow::Ok((
                    email,
                    labels,
                    (counts, count_after),
                    rows,
                    next_token(page.more, page.cursor),
                    changed,
                ))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                let shown = this.shows_checking();
                if !this.finish_check(check, cx) {
                    return;
                }
                match result {
                    Ok((email, labels, (counts, count_after), rows, next, changed)) => {
                        this.check_failures = 0;
                        this.checked.insert(this.record_for(view), asked);
                        this.paged.insert(view);
                        if !this.writes.any() {
                            this.shifted.remove(&view);
                        }
                        match next {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        this.take_counts(counts, stamp, asked);
                        if let Some(labels) = labels {
                            this.take_listing_labels(labels);
                        }
                        // Count only; never log subjects or addresses.
                        eprintln!(
                            "nimbra: {view:?} from the kept mail ({changed} changed threads)"
                        );
                        match email {
                            Some(email) => this.show_inbox(email, rows, cx),
                            None if jmap
                                && !first
                                && !need_labels
                                && this.status == Status::Ready
                                && this.mailbox == view
                                && view == View::Inbox
                                && !this.writes.any()
                                && this.pending.is_empty()
                                && this.history.is_empty()
                                && !this.done.iter().any(|d| *d)
                                && this.open_when_listed.is_none()
                                && this.hidden_drafts.is_empty()
                                && same_page(&this.mails, &rows) =>
                            {
                                // Preserve scroll and selection, but still recover from an
                                // offline open when the same inbox comes back online.
                                if this.notice != this.must_show {
                                    this.notice = None;
                                }
                                if this.mails.get(this.selected).is_some_and(|mail| {
                                    this.body_failed.contains(&this.thread_key(mail))
                                }) {
                                    this.load_selected(cx);
                                }
                                if let Some(start) = this.push_timing.take() {
                                    performance::record_since(
                                        performance::Metric::PushRefresh,
                                        start,
                                    );
                                }
                                cx.notify();
                            }
                            None => this.install(rows, cx),
                        }
                        this.fill_ready = true;
                        this.tend_fills(cx);
                        // Now that the page is shown.
                        if let Some(ids) = count_after {
                            this.count_shown(ids, cx);
                        }
                        // A change seen while this was loading may have come after it.
                        this.keep_up(cx);
                    }
                    Err(error) => this.check_failed(shown, error, cx),
                }
            })
            .ok();
        })
        .detach();
        true
    }

    /// The next page of the open mailbox from the store (the server past what it holds),
    /// from its cursor. Rows already listed are not listed twice.
    pub(super) fn load_more_kept(&mut self, token: String, cx: &mut Context<Self>) -> bool {
        let Some(cursor) = as_kept(&token).map(str::to_string) else {
            return false;
        };
        let view = self.mailbox;
        let (Some(label), Some(db)) = (self.kept_label(view), self.db_of(&self.account_id)) else {
            return false;
        };
        let Some(client) = self.connection.clone() else {
            return false;
        };
        self.loading_more = true;
        self.pause_fills();
        cx.notify();
        let jmap = self.kind_of(&self.account_id) == Some(AccountKind::Jmap);
        let generation = self.account_gen;
        let store = self.store.clone();
        cx.spawn(async move |this, cx| {
            let result = within(cx.background_executor(), async move {
                let mut page = crate::checking::interactive_if(jmap, || {
                    mailstore::summary_page(
                        &*client,
                        &db,
                        view,
                        label.as_deref(),
                        Some(&cursor),
                        KEPT_PAGE,
                    )
                })?;
                super::mailbox::screened(store.as_deref(), view, &mut page.rows);
                let rows: Vec<Mail> = page
                    .rows
                    .into_iter()
                    .map(|row| kept_mail(row, None))
                    .collect();
                anyhow::Ok((rows, next_token(page.more, page.cursor)))
            })
            .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation {
                    return;
                }
                this.loading_more = false;
                this.tend_fills(cx);
                if this.mailbox != view {
                    cx.notify();
                    return;
                }
                if this.next_pages.get(&view) != Some(&token) {
                    cx.notify(); // drawing asks again, from where the next page starts now
                    return;
                }
                match result {
                    Ok((rows, next)) => {
                        this.page_failures = 0;
                        match next {
                            Some(next) => this.next_pages.insert(view, next),
                            None => this.next_pages.remove(&view),
                        };
                        let known: HashSet<String> =
                            this.mails.iter().filter_map(|m| m.id.clone()).collect();
                        let fresh: Vec<Mail> = rows
                            .into_iter()
                            .filter(|m| m.id.as_ref().is_none_or(|id| !known.contains(id)))
                            .collect();
                        this.done.extend(std::iter::repeat_n(false, fresh.len()));
                        this.mails.extend(fresh);
                        this.cache.insert(this.mailbox, this.listed_light());
                    }
                    Err(error) => this.page_failed(view, error, cx),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// The finder's results from every kept mail in scope, put in at their dates (`add_hits`):
    /// what was kept months ago is found offline too.
    pub(super) fn kept_hits(&mut self, query: &str, generation: u64, cx: &mut Context<Self>) {
        let Some(query) = finder::read_query(query).filter(mailstore::can_search) else {
            return;
        };
        let labels = self.label_ids();
        let anywhere = query.has_place();
        let scope = self.scope();
        let asked: Vec<(String, Arc<MailStore>)> = self
            .dbs
            .iter()
            .filter(|(id, _)| match &scope {
                Scope::All => true,
                Scope::Account(account) => *id == account,
            })
            .map(|(id, db)| (id.clone(), db.clone()))
            .collect();
        if asked.is_empty() {
            return;
        }
        self.finder_coming.kept = true;
        let shown = self.account_id.clone();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_spawn(async move {
                    let mut mails: Vec<Mail> = Vec::new();
                    for (account, db) in asked {
                        let label = |name: &str| labels.id(Some(&account), name);
                        let Ok(rows) = db.search(&query, FINDER_HITS, label) else {
                            continue;
                        };
                        let mark = (account != shown).then_some(account.as_str());
                        mails.extend(
                            rows.into_iter()
                                .filter(|row| anywhere || !hidden_from_search(&row.labels))
                                .map(|row| kept_mail(row, mark)),
                        );
                    }
                    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
                    mails
                })
                .await;
            this.update(cx, |this, cx| {
                if this.finder_gen != generation {
                    return;
                }
                this.finder_coming.kept = false;
                this.add_hits(found.iter().map(Hit::from_mail).collect());
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Nimbra {
    /// Whether `account`'s mail service is holding it back: it said to slow down
    /// (`is_busy`), or it is Gmail over IMAP and said `System Error (Failure)`
    /// (`gmail_limit_said`), which from any other server is no limit. What waits a cooldown
    /// out (`first_sync::cool_down`).
    pub(super) fn limited(&self, account: &str, error: &anyhow::Error) -> bool {
        is_busy(error) || (gmail_limit_said(error) && self.gmail_imap(account))
    }

    /// The account is Gmail added with an app password (over IMAP), not through Gmail's API.
    pub(super) fn gmail_imap(&self, account: &str) -> bool {
        self.servers_of(account).is_some_and(|s| s.is_gmail())
    }

    /// Whether `error` came of Gmail's limit: it said to slow down, or a check ran out of
    /// time (`TooSlow`) while the account's requests waited on that limit, which is no slow
    /// server. Said and tried again as a slow-down, not as "took too long".
    pub(super) fn held_by_limit(&self, error: &anyhow::Error) -> bool {
        retry_read(error)
            || self.limited(&self.account_id, error)
            || (error.is::<crate::checking::TooSlow>()
                && nimbra_core::quota::held_back(&self.account_id))
    }

    /// A search the kept mail answers whole, when every account searched keeps all its mail
    /// (everything, all downloaded): listed from it at once, the servers not asked. Anything
    /// else, or a full page (there may be more), goes to the servers (`server_search`).
    /// Whether it was listed so.
    pub(super) fn search_kept_only(&mut self, cx: &mut Context<Self>) -> bool {
        let query = self.query.clone();
        if self.server_search.as_ref() == Some(&query) {
            return false;
        }
        let Some(request) = finder::read_query(&query).filter(mailstore::answers_whole) else {
            return false;
        };
        let view = self.mailbox;
        let ids: Vec<String> = if view.is_every() {
            self.every_accounts(view)
                .into_iter()
                .map(|(id, ..)| id)
                .collect()
        } else {
            vec![self.account_id.clone()]
        };
        let complete = |id: &String| {
            window_of(&self.settings, id) == Window::Everything
                && self.fills.get(id).is_some_and(|fill| {
                    let progress = fill.progress();
                    progress.done && progress.error.is_none()
                })
        };
        let asked: Vec<(String, Arc<MailStore>)> = ids
            .iter()
            .filter_map(|id| Some((id.clone(), self.db_of(id)?)))
            .collect();
        if ids.is_empty() || asked.len() != ids.len() || !ids.iter().all(complete) {
            return false;
        }
        let labels = self.label_ids();
        let generation = self.account_gen;
        let shown = self.account_id.clone();
        cx.spawn(async move |this, cx| {
            let mails = cx
                .background_spawn(kept_search_rows(
                    asked,
                    request,
                    labels,
                    view.is_every(),
                    shown,
                ))
                .await;
            this.update(cx, |this, cx| {
                if this.account_gen != generation || this.mailbox != view || this.query != query {
                    return;
                }
                if mails.len() >= listing::PAGE {
                    // More than a page: the servers count and page it.
                    this.server_search = Some(query);
                    this.fetch_inbox(cx);
                    return;
                }
                eprintln!(
                    "nimbra: Search from the kept mail alone ({} threads)",
                    mails.len()
                );
                this.search_total = Some((query, (mails.len(), true)));
                this.install(mails, cx);
                this.status = Status::Ready;
                cx.notify();
            })
            .ok();
        })
        .detach();
        true
    }

    /// A search lists what the kept mail has at once, while the servers are asked
    /// (`check`): their answer, which goes further back and knows their words, takes its
    /// place when it comes. The account shown's kept mail for its own search; for every
    /// account's (`View::every(View::Search)`), that of each account searched, newest first.
    /// Only what the kept mail surely finds (`MailStore::search`).
    /// Nothing when no account searched keeps mail.
    pub(super) fn search_kept_first(&mut self, check: u64, cx: &mut Context<Self>) {
        let query = self.query.clone();
        let Some(request) = finder::read_query(&query).filter(mailstore::can_search) else {
            return;
        };
        let view = self.mailbox;
        let asked: Vec<(String, Arc<MailStore>)> = if view.is_every() {
            self.every_accounts(view)
                .into_iter()
                .filter_map(|(id, _, _)| Some((id.clone(), self.db_of(&id)?)))
                .collect()
        } else {
            self.db_of(&self.account_id)
                .map(|db| (self.account_id.clone(), db))
                .into_iter()
                .collect()
        };
        if asked.is_empty() {
            return;
        }
        let labels = self.label_ids();
        let generation = self.account_gen;
        let shown = self.account_id.clone();
        cx.spawn(async move |this, cx| {
            let mails = cx
                .background_spawn(kept_search_rows(
                    asked,
                    request,
                    labels,
                    view.is_every(),
                    shown,
                ))
                .await;
            this.update(cx, |this, cx| {
                // The servers answered first, or the search changed: their answer stands.
                // Every account's check runs until the last account answers: there the
                // first answer to be listed ends the wait.
                if this.account_gen != generation
                    || this.mailbox != view
                    || this.query != query
                    || !this.checks.is_current(check, view, &query)
                    || (view.is_every() && this.status != Status::Loading)
                {
                    return;
                }
                if mails.is_empty() {
                    return;
                }
                // Count only; never the words searched for.
                eprintln!(
                    "nimbra: Search from the kept mail ({} threads)",
                    mails.len()
                );
                this.install(mails, cx);
                if this.status == Status::Loading {
                    this.status = Status::Ready;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// The kept mail's answer to a search, newest first: each account's threads (`asked`),
/// marked with their account's when `every` account is searched or it is not the one shown.
/// Trash and Spam only when the search says to look there (`in:`), as the servers.
async fn kept_search_rows(
    asked: Vec<(String, Arc<MailStore>)>,
    request: nimbra_core::query::Query,
    labels: LabelIds,
    every: bool,
    shown: String,
) -> Vec<Mail> {
    let anywhere = request.has_place();
    let mut mails: Vec<Mail> = Vec::new();
    for (account, db) in asked {
        let rows = db
            .search(&request, listing::PAGE, |name| {
                labels.id(Some(&account), name)
            })
            .unwrap_or_default();
        let mark = (every || account != shown).then_some(account.as_str());
        mails.extend(
            rows.into_iter()
                .filter(|row| anywhere || !hidden_from_search(&row.labels))
                .map(|row| kept_mail(row, mark)),
        );
    }
    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
    mails.truncate(listing::PAGE);
    mails
}

/// What Gmail's search leaves out unless asked: Trash and Spam.
pub(super) fn hidden_from_search(labels: &[String]) -> bool {
    labels
        .iter()
        .any(|label| label == "TRASH" || label == "SPAM")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_anywhere_says_where_to_look_not_what_to_find() {
        let can = |text: &str| {
            finder::read_query(text).is_some_and(|q| mailstore::can_search(&q))
                && finder::read_query(text).is_some_and(|q| q.has_place())
        };
        assert!(can("x11 in:anywhere"));
        assert!(can("IN:ANYWHERE x11"));
        // Nothing to find in the kept mail, only where to look.
        assert!(!finder::read_query("in:anywhere").is_some_and(|q| mailstore::can_search(&q)));
    }

    #[test]
    fn a_kept_cursor_is_told_apart_from_a_server_token() {
        let token = kept_token("1700000000000:42");
        assert_eq!(as_kept(&token), Some("1700000000000:42"));
        assert_eq!(as_kept("08123456789"), None);
        assert_eq!(as_kept(""), None);
    }

    #[test]
    fn there_is_a_next_page_only_when_there_is_more() {
        assert_eq!(
            next_token(true, Some("c".into()))
                .as_deref()
                .and_then(as_kept),
            Some("c")
        );
        assert_eq!(next_token(false, Some("c".into())), None);
        assert_eq!(next_token(true, None), None);
    }

    #[test]
    fn each_change_relabels_the_kept_thread_and_undo_reverses_it() {
        use mail::Change::*;
        for change in [
            Archive, Unarchive, Trash, Untrash, Star, Unstar, MarkRead, MarkUnread, Spam, NotSpam,
        ] {
            let (add, remove) = relabeling(change);
            assert!(!add.is_empty() || !remove.is_empty());
            assert!(add.iter().all(|l| !remove.contains(l)));
            if let Some(undo) = change.inverse() {
                let (undo_add, undo_remove) = relabeling(undo);
                assert_eq!(undo_add, remove, "{change:?}");
                assert_eq!(undo_remove, add, "{change:?}");
            }
        }
        assert_eq!(relabeling(MarkRead), (&[][..], &["UNREAD"][..]));
    }

    #[test]
    fn the_hint_says_how_far_the_fill_has_come() {
        let filling = mailstore::Progress {
            threads: 4120,
            running: true,
            ..Default::default()
        };
        assert_eq!(
            fill_hint(&filling).as_deref(),
            Some("Filling in: 4,120 conversations so far")
        );
        assert_eq!(fill_fraction(&filling), None);
        let downloading = mailstore::Progress {
            threads: 9000,
            listed: true,
            with_messages: 7750,
            without_messages: 1250,
            running: true,
            ..Default::default()
        };
        assert_eq!(
            fill_hint(&downloading).as_deref(),
            Some("Downloading messages: 1,250 conversations left")
        );
        assert_eq!(fill_fraction(&downloading), Some(7750. / 9000.));
        let done = mailstore::Progress {
            threads: 9000,
            done: true,
            // Mid-March 2025, far from a month's edge in any time zone.
            oldest_ms: Some(1_742_000_000_000),
            ..Default::default()
        };
        assert_eq!(fill_hint(&done).as_deref(), Some("Kept through March 2025"));
        assert_eq!(fill_hint(&mailstore::Progress::default()), None);
    }

    #[test]
    fn a_busy_jmap_read_waits_without_hiding_failed_edits() {
        let busy = anyhow::Error::new(mail::Busy);
        assert!(super::retry_read(&busy));
        assert!(!is_busy(&busy));
        assert!(super::retry_read(&anyhow::Error::new(mail::RateLimited)));
        assert!(!super::retry_read(&anyhow::Error::new(mail::Offline)));
    }

    #[test]
    fn a_rate_limit_is_never_said() {
        assert!(quiet_failure(true));
        // Any other failure: said, as before.
        assert!(!quiet_failure(false));
        assert!(is_busy(&anyhow::Error::new(mail::RateLimited)));
        // The words alone are not the server asking to slow down.
        assert!(!is_busy(&anyhow::anyhow!("too many requests")));
        // Gmail over IMAP, past its bandwidth limit: a limit for Gmail's accounts only
        // (`Nimbra::limited`), so not one for every server.
        let failure = anyhow::anyhow!("No Response: System Error (Failure)").context("checking");
        assert!(super::gmail_limit_said(&failure) && !is_busy(&failure));
        // A connection closed without a TLS goodbye is offline, never a limit.
        let hung_up = anyhow::anyhow!("peer closed connection without sending TLS close_notify")
            .context(mail::Offline);
        assert!(!super::gmail_limit_said(&hung_up) && !is_busy(&hung_up));
    }

    #[test]
    fn a_busy_server_is_said_in_the_language_shown() {
        // An edit or a send that could not get a slot, when it is said.
        assert_eq!(
            error_text(&anyhow::Error::new(mail::Busy)),
            t!("errors-busy").to_string()
        );
    }

    #[test]
    fn unchanged_page_keeps_loaded_content_but_never_skips_a_changed_row() {
        let fresh = vec![row("a", "one", 3), row("b", "one", 1)];
        let mut shown = fresh.clone();
        shown[0].loaded = true;
        assert!(same_page(&shown, &fresh));
        shown[0].unread = true;
        assert!(!same_page(&shown, &fresh));
        shown[0].unread = false;
        shown.swap(0, 1);
        assert!(!same_page(&shown, &fresh));
        assert!(!same_page(&fresh[..1], &fresh));
    }

    fn row(id: &str, account: &str, timestamp_ms: i64) -> Mail {
        let mut row = crate::data::Row::from_summary(mail::Summary {
            id: id.into(),
            sender: String::new(),
            sender_address: String::new(),
            brand_domain: None,
            authenticity: mail::Authenticity::Unknown,
            subject: String::new(),
            snippet: String::new(),
            timestamp_ms,
            message_count: 1,
            unread: false,
            starred: false,
            labels: Vec::new(),
            message_labels: Vec::new(),
            senders: Vec::new(),
            has_attachments: None,
            people: Vec::new(),
        });
        row.account = Some(account.into());
        Mail::from(row)
    }

    #[test]
    fn every_accounts_next_pages_merge_newest_first_and_skip_what_is_listed() {
        let mut list = vec![row("a1", "a", 100)];
        let known: HashSet<ThreadKey> = [("a1".to_string(), "a".to_string())].into();
        let mut pages: HashMap<String, String> =
            [("a".into(), "pa".into()), ("b".into(), "pb".into())].into();
        let results = vec![
            (
                "a".to_string(),
                "pa".to_string(),
                Ok((vec![row("a1", "a", 100), row("a2", "a", 50)], None)),
            ),
            (
                "b".to_string(),
                "pb".to_string(),
                Ok((vec![row("b1", "b", 80)], Some("pb2".into()))),
            ),
        ];
        assert!(more_of_every(&mut list, &known, &mut pages, results).is_none());
        let ids: Vec<_> = list.iter().map(|m| m.id.clone().unwrap()).collect();
        assert_eq!(ids, ["a1", "b1", "a2"]);
        assert_eq!(pages.get("a"), None);
        assert_eq!(pages.get("b").map(String::as_str), Some("pb2"));
    }

    #[test]
    fn a_page_no_longer_next_is_left_out() {
        let mut list = Vec::new();
        let mut pages: HashMap<String, String> = [("a".into(), "now".into())].into();
        let results = vec![(
            "a".to_string(),
            "before".to_string(),
            Ok((vec![row("x", "a", 1)], None)),
        )];
        more_of_every(&mut list, &HashSet::new(), &mut pages, results);
        assert!(list.is_empty());
        assert_eq!(pages.get("a").map(String::as_str), Some("now"));
    }

    #[test]
    fn trash_and_spam_stay_out_of_a_search() {
        assert!(hidden_from_search(&["INBOX".into(), "TRASH".into()]));
        assert!(hidden_from_search(&["SPAM".into()]));
        assert!(!hidden_from_search(&["INBOX".into(), "UNREAD".into()]));
        assert!(!hidden_from_search(&[]));
    }
}
