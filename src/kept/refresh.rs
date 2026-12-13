//! Blocking work for the open mailbox. The caller applies the result only if
//! the account and the check are still current.

use crate::mail::{Client, Label, View};
use crate::tally::Counts;
use anyhow::Result;
use nimbra_core::listing;
use nimbra_core::mailstore::{self, MailStore, Page};

/// What a check of the open mailbox, kept in the account's store, asks for: taken on the
/// main thread, loaded off it (`load`).
pub(super) struct Refresh {
    /// The mailbox shown, and its label's id for a label.
    pub view: View,
    pub label: Option<String>,
    /// How many rows to list: as many as are shown, a page at least.
    pub depth: usize,
    /// The mailbox's first listing this session: the account's address comes with it.
    pub first: bool,
    /// A JMAP account: an empty store starts from one batched request
    /// (`mailstore::initial_page`), and the feed is always asked for counts.
    pub jmap: bool,
    /// The account's address as settings know it, so a first listing need not ask.
    pub known_email: Option<String>,
    /// No labels are known (`Nimbra::needs_listing_labels`): asked for with the list.
    pub need_labels: bool,
    /// The ids counted for the sidebar, from the labels known.
    pub known_ids: Vec<String>,
    /// The sidebar's counts are due.
    pub count: bool,
}

/// What `Refresh::load` brought, for the main thread to apply.
pub(super) struct Refreshed {
    /// The account's address, on a first listing.
    pub email: Option<String>,
    /// The account's labels, when they were asked for and came.
    pub labels: Option<Vec<Label>>,
    /// The sidebar's counts: empty when none were due or nothing changed.
    pub counts: Counts,
    /// The mailbox's first rows.
    pub page: Page,
    /// How many threads the change feed changed or took away (a count for the log).
    pub changed: usize,
}

impl Refresh {
    /// Brings the store up to date and lists the mailbox's first rows from it. An empty
    /// JMAP store's first listing, which someone is waiting on, is one request ahead of the
    /// account's others: the address, labels, counts and feed point with the first page.
    /// Otherwise the change feed is read, then the page; a label list that fails to come
    /// is left for next time. Blocking (network).
    pub fn load(self, client: &Client, db: &MailStore) -> Result<Refreshed> {
        let label = self.label.as_deref();
        if self.jmap
            && self.first
            && self.need_labels
            && let Some((snapshot, page)) = nimbra_core::quota::interactive(|| {
                mailstore::initial_page(client, db, self.view, label, self.depth)
            })?
        {
            return Ok(Refreshed {
                email: Some(snapshot.email),
                labels: Some(snapshot.labels),
                counts: snapshot.counts,
                page,
                changed: 0,
            });
        }

        let email = match (self.first, self.known_email) {
            (false, _) => None,
            (true, Some(email)) => Some(email),
            (true, None) => Some(client.profile()?.0),
        };
        let labels = self
            .need_labels
            .then(|| client.labels())
            .and_then(Result::ok);
        let ids = match &labels {
            Some(labels) => listing::count_ids(labels.iter().map(|l| l.id.as_str())),
            None => self.known_ids,
        };
        // A JMAP snapshot predates the page. A change can reach the feed
        // before push starts. An unchanged feed still skips the count request.
        let wanted: &[String] = if self.jmap || self.count { &ids } else { &[] };
        let synced = mailstore::sync(client, db, wanted)?;
        let page = mailstore::page(client, db, self.view, label, None, self.depth)?;
        let counts = match synced.counts {
            Some(counts) => counts,
            None if self.count && (self.need_labels || page.fetched) => client.counts(&ids),
            None => Counts::new(),
        };
        Ok(Refreshed {
            email,
            labels,
            counts,
            page,
            changed: synced.changed.len() + synced.gone.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail;
    use nimbra_core::testing::Fake;
    use std::sync::Arc;

    fn refresh(first: bool, need_labels: bool, count: bool) -> Refresh {
        Refresh {
            view: View::Inbox,
            label: None,
            depth: listing::PAGE,
            first,
            jmap: true,
            known_email: Some("known@example.com".into()),
            need_labels,
            known_ids: listing::count_ids([]),
            count,
        }
    }

    fn fake() -> Arc<Fake> {
        let fake = Fake::new("me@example.com");
        *fake.labels.lock().unwrap() = vec![mail::Label::new("Label_1", "Work")];
        fake.add(Fake::thread("a", &["INBOX", "UNREAD"], 2));
        fake.add(Fake::thread("b", &["INBOX"], 1));
        fake
    }

    #[test]
    fn an_empty_store_without_a_batched_start_lists_as_before() {
        // The fake has no batched start (`listing_snapshot`): the usual requests, in turn.
        let fake = fake();
        let client: Arc<mail::Client> = fake.clone();
        let db = MailStore::temp();
        let done = refresh(true, true, true).load(&*client, &db).unwrap();
        // The address settings know, without asking the server for it.
        assert_eq!(done.email.as_deref(), Some("known@example.com"));
        let labels = done.labels.expect("labels asked for");
        assert_eq!(labels.len(), 1);
        let ids: Vec<_> = done.page.rows.iter().filter_map(|r| r.id.clone()).collect();
        assert_eq!(ids, ["a", "b"]);
        // Counted for the labels just listed, as well as the system's.
        assert_eq!(done.counts.get("INBOX"), Some(&(1, 2)));
        assert!(done.counts.contains_key("Label_1"));
        assert_eq!(done.changed, 0);
    }

    #[test]
    fn a_later_check_asks_only_for_what_is_due() {
        let fake = fake();
        let client: Arc<mail::Client> = fake.clone();
        let db = MailStore::temp();
        let done = refresh(false, false, false).load(&*client, &db).unwrap();
        assert_eq!(done.email, None);
        assert!(done.labels.is_none());
        assert!(done.counts.is_empty());
        assert_eq!(done.page.rows.len(), 2);
    }

    #[test]
    fn a_first_listing_with_no_address_known_asks_for_it() {
        let fake = fake();
        let client: Arc<mail::Client> = fake.clone();
        let db = MailStore::temp();
        let mut asked = refresh(true, false, false);
        asked.known_email = None;
        let done = asked.load(&*client, &db).unwrap();
        assert_eq!(done.email.as_deref(), Some("me@example.com"));
    }
}
