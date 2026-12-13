//! Blocking work for the open mailbox. The caller applies the result only if
//! the account and the check are still current.

use crate::mail::{Client, Label, View};
use crate::tally::Counts;
use anyhow::Result;
use nimbra_core::listing;
use nimbra_core::mailstore::{self, MailStore, Page};

pub(super) struct Refresh {
    pub view: View,
    pub label: Option<String>,
    pub depth: usize,
    pub first: bool,
    pub jmap: bool,
    pub known_email: Option<String>,
    pub need_labels: bool,
    pub known_ids: Vec<String>,
    pub count: bool,
}

pub(super) struct Refreshed {
    pub email: Option<String>,
    pub labels: Option<Vec<Label>>,
    pub counts: Counts,
    pub page: Page,
    pub changed: usize,
}

impl Refresh {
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
