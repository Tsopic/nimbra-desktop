//! Opening an account fast, at launch or on a switch. What its store kept (the list, the
//! counts, the conversation that was open) is shown before any request goes out; the
//! extras of opening it (its photo, its people's addresses, its labels and send-as
//! addresses) wait until the list is on screen, so they never hold up its first page.
//!
//! The conversation open in a mailbox is kept in the account's own store (encrypted, and
//! deleted with it at sign-out), never in the plain `place.json` next to the window frame.
//! It is read with the store's first page (`mailbox::StoreRead`), so no second keychain
//! read and no second prompt.

use super::*;

/// The record, in an account's store, of the conversation open in it.
pub(in crate::app) const SELECTED: &str = "selected";

/// How long the extras wait once the list is on screen: a few frames, so that the first
/// frames with the list draw before their work starts.
const SHOWN_GRACE: Duration = Duration::from_millis(150);

/// How long they wait for a list that has not come (offline, a slow server, a mailbox kept
/// empty): they go then anyway.
const LIST_FALLBACK: Duration = Duration::from_secs(4);

/// The conversation open in a mailbox: the mailbox by `View::number`, the thread by id.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(in crate::app) struct Selected {
    pub(in crate::app) view: usize,
    pub(in crate::app) id: String,
}

impl Selected {
    /// What to keep for `mail` open in `view`. Never a search (never reopened), every
    /// account's mailbox (its rows are other accounts' too, and it is never opened from one
    /// account's store), or a thread without an id of the server's (a draft made up here,
    /// only in memory).
    pub(in crate::app) fn of(view: View, mail: &Mail) -> Option<Selected> {
        if view.is_every() || view.base() == View::Search {
            return None;
        }
        let id = mail.id.as_deref().filter(|id| !id.is_empty())?;
        if super::super::composer::made_up(id) {
            return None;
        }
        Some(Selected {
            view: view.number(),
            id: id.to_string(),
        })
    }

    /// Where it is in `mails`, listed in `view`: `None` when it was another mailbox's, or
    /// is not in the list any more (archived, deleted elsewhere, past the first page).
    pub(in crate::app) fn index_in(&self, view: View, mails: &[Mail]) -> Option<usize> {
        if self.view != view.number() {
            return None;
        }
        mails
            .iter()
            .position(|mail| mail.id.as_deref() == Some(self.id.as_str()))
    }
}

/// What opening an account asks after its list is shown (`Nimbra::defer_extras`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum Labels {
    /// Its labels (and with them its send-as addresses), asked again.
    Refresh,
    /// Only its send-as addresses: a fresh JMAP inbox asks for its folders with its first
    /// sync already.
    SendAs,
}

impl Labels {
    /// What a store opened on `view` asks: `jmap` the account's kind, `known` whether its
    /// labels were kept, `listed` whether rows were.
    pub(in crate::app) fn for_open(jmap: bool, view: View, known: bool, listed: bool) -> Labels {
        if jmap && view == View::Inbox && !known && !listed {
            Labels::SendAs
        } else {
            Labels::Refresh
        }
    }
}

/// The extras of opening an account's store, held until its list shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::app) struct Extras {
    pub(in crate::app) generation: u64,
    pub(in crate::app) account: String,
    /// `None`: not asked (the store opened under a list already on screen).
    pub(in crate::app) labels: Option<Labels>,
}

/// `Nimbra::startup`.
#[derive(Default)]
pub(in crate::app) struct Startup {
    /// Held until the list is on screen (`startup_list_shown`) or the wait ends.
    extras: Option<Extras>,
    /// The conversation last kept, each account's: keeping the same one again writes
    /// nothing.
    kept: HashMap<String, Selected>,
}

impl Startup {
    /// Notes `selected` as kept for `account`: whether it is new, and has to be written.
    pub(in crate::app) fn note(&mut self, account: &str, selected: &Selected) -> bool {
        if self.kept.get(account) == Some(selected) {
            return false;
        }
        self.kept.insert(account.to_string(), selected.clone());
        true
    }

    /// An account's kept mail cleared: what was noted as kept of it is not on disk any more.
    pub(in crate::app) fn forget_kept(&mut self, account: &str) {
        self.kept.remove(account);
    }

    /// An account signed out or removed: what was noted of it goes, and anything still held
    /// for it.
    pub(in crate::app) fn forget(&mut self, account: &str) {
        self.forget_kept(account);
        if self
            .extras
            .as_ref()
            .is_some_and(|extras| extras.account == account)
        {
            self.extras = None;
        }
    }

    /// The extras held, when they are `generation`'s.
    fn take_due(&mut self, generation: u64) -> Option<Extras> {
        if self
            .extras
            .as_ref()
            .is_some_and(|extras| extras.generation == generation)
        {
            self.extras.take()
        } else {
            None
        }
    }
}

/// How long extras wait: `shown`, the list is on screen already.
fn wait_for(shown: bool) -> Duration {
    if shown { SHOWN_GRACE } else { LIST_FALLBACK }
}

impl Nimbra {
    /// Holds what opening the store asks besides the list (`store_opened`) until the list
    /// is on screen: `shown` says it is already (the store's rows), else a listing will be
    /// (`startup_list_shown`), or the wait for one ends.
    pub(in crate::app) fn defer_extras(
        &mut self,
        extras: Extras,
        shown: bool,
        cx: &mut Context<Self>,
    ) {
        // Another account's by now (a switch while its store was read): only the part that
        // follows the account, at once.
        if extras.generation != self.account_gen {
            self.run_extras(extras, cx);
            return;
        }
        if let Some(older) = self.startup.extras.replace(extras) {
            self.run_extras(older, cx);
        }
        self.schedule_extras(wait_for(shown), cx);
    }

    /// Hook: the shown account's list is on screen, from a listing (a store's rows count
    /// already). The extras held for it start a few frames later. Cheap when none are
    /// held: call it whenever a first page is put in the list.
    pub(in crate::app) fn startup_list_shown(&mut self, cx: &mut Context<Self>) {
        if self
            .startup
            .extras
            .as_ref()
            .is_some_and(|extras| extras.generation == self.account_gen)
        {
            self.schedule_extras(SHOWN_GRACE, cx);
        }
    }

    fn schedule_extras(&mut self, wait: Duration, cx: &mut Context<Self>) {
        let generation = self.account_gen;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            this.update(cx, |this, cx| {
                if let Some(extras) = this.startup.take_due(generation) {
                    this.run_extras(extras, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn run_extras(&mut self, extras: Extras, cx: &mut Context<Self>) {
        let Extras {
            generation,
            account,
            labels,
        } = extras;
        // The photo and the people of past mail follow the account, shown or not. Each looks
        // its connection and store up again, so an account signed out meanwhile is skipped.
        if self.keeps(&account) {
            self.load_photo(account.clone(), cx);
            self.scan_contacts(account.clone(), cx);
        }
        if generation != self.account_gen || account != self.account_id {
            return;
        }
        match labels {
            // Not `now`: a listing that brought the labels meanwhile already counts.
            Some(Labels::Refresh) => self.refresh_labels(false, cx),
            Some(Labels::SendAs) => self.refresh_send_as(cx),
            None => {}
        }
        cx.notify();
    }

    /// Hook: keeps the conversation open in the shown account's store, when it changed,
    /// for the next launch (or return to this account) to open on. Call it whenever the
    /// selection changes; selecting the same one again writes nothing. Not while signed out,
    /// for an account being signed out or removed (its store is being deleted), nor for
    /// what `Selected::of` leaves out.
    pub(in crate::app) fn keep_selected(&mut self) {
        if self.status != Status::Ready
            || !self
                .settings
                .accounts
                .iter()
                .any(|a| a.id == self.account_id)
        {
            return;
        }
        let Some(store) = self.store.clone() else {
            return;
        };
        let Some(selected) = self
            .mails
            .get(self.selected)
            .and_then(|mail| Selected::of(self.mailbox, mail))
        else {
            return;
        };
        if self.startup.note(&self.account_id, &selected) {
            store.save_soon(SELECTED, selected);
        }
    }

    /// Opens the kept conversation, when `mails` (just read from the store, listed in
    /// `view`) still has it: its row, scrolled to. Returns the row to select.
    pub(in crate::app) fn restore_selected(
        &mut self,
        view: View,
        mails: &[Mail],
        selected: Option<Selected>,
    ) -> usize {
        let Some(selected) = selected else {
            return 0;
        };
        let row = selected.index_in(view, mails);
        // What is on disk is what is kept: choosing it again writes nothing.
        self.startup.note(&self.account_id.clone(), &selected);
        match row {
            Some(row) => {
                if row > 0 {
                    self.reveal_row.set(true);
                }
                row
            }
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::mailbox;
    use super::*;

    fn rows() -> Vec<Mail> {
        let mut mails = crate::data::inbox();
        for (i, mail) in mails.iter_mut().enumerate() {
            mail.id = Some(format!("t{i}"));
        }
        assert!(mails.len() >= 3);
        mails
    }

    #[test]
    fn the_open_conversation_is_kept_only_where_it_reopens() {
        let mails = rows();
        let kept = Selected::of(View::Inbox, &mails[2]).unwrap();
        assert_eq!(kept.id, "t2");
        assert_eq!(kept.view, View::Inbox.number());
        assert_eq!(Selected::of(View::Search, &mails[2]), None);
        assert_eq!(Selected::of(View::every(View::Search), &mails[2]), None);
        assert_eq!(Selected::of(View::ALL_INBOXES, &mails[2]), None);
        let mut draft = mails[0].clone();
        draft.id = Some("nimbra-draft-1".into());
        assert!(super::super::super::composer::made_up("nimbra-draft-1"));
        assert_eq!(Selected::of(View::Drafts, &draft), None);
        draft.id = None;
        assert_eq!(Selected::of(View::Drafts, &draft), None);
        draft.id = Some(String::new());
        assert_eq!(Selected::of(View::Drafts, &draft), None);
    }

    #[test]
    fn the_kept_conversation_reopens_only_in_its_own_mailbox() {
        let mails = rows();
        let kept = Selected::of(View::Sent, &mails[2]).unwrap();
        assert_eq!(kept.index_in(View::Sent, &mails), Some(2));
        assert_eq!(kept.index_in(View::Inbox, &mails), None, "another mailbox");
        assert_eq!(
            kept.index_in(View::Sent, &mails[..2]),
            None,
            "not listed now"
        );
    }

    #[test]
    fn keeping_the_same_conversation_again_writes_nothing() {
        let mails = rows();
        let mut startup = Startup::default();
        let first = Selected::of(View::Inbox, &mails[0]).unwrap();
        let second = Selected::of(View::Inbox, &mails[1]).unwrap();
        assert!(startup.note("a1", &first));
        assert!(!startup.note("a1", &first));
        assert!(startup.note("a2", &first), "each account's own");
        assert!(startup.note("a1", &second));
        startup.forget("a1");
        assert!(startup.note("a1", &second), "forgotten at sign-out");
    }

    #[test]
    fn extras_are_taken_once_and_only_for_their_account_s_opening() {
        let mut startup = Startup {
            extras: Some(Extras {
                generation: 4,
                account: "a1".into(),
                labels: Some(Labels::Refresh),
            }),
            ..Startup::default()
        };
        assert_eq!(startup.take_due(3), None, "an older opening's timer");
        assert!(startup.take_due(4).is_some());
        assert_eq!(startup.take_due(4), None, "taken once");
        startup.extras = Some(Extras {
            generation: 5,
            account: "a2".into(),
            labels: None,
        });
        startup.forget_kept("a2");
        assert!(startup.extras.is_some(), "a clear of kept mail leaves them");
        startup.forget("a2");
        assert_eq!(startup.take_due(5), None, "signed out before they ran");
    }

    #[test]
    fn a_fresh_jmap_inbox_asks_only_for_send_as() {
        assert_eq!(
            Labels::for_open(true, View::Inbox, false, false),
            Labels::SendAs
        );
        assert_eq!(
            Labels::for_open(true, View::Inbox, true, false),
            Labels::Refresh
        );
        assert_eq!(
            Labels::for_open(true, View::Sent, false, false),
            Labels::Refresh
        );
        assert_eq!(
            Labels::for_open(false, View::Inbox, false, false),
            Labels::Refresh
        );
    }

    #[test]
    fn extras_wait_a_few_frames_after_a_shown_list_and_longer_without() {
        assert!(wait_for(true) < Duration::from_millis(500));
        assert!(wait_for(false) > wait_for(true));
    }

    #[test]
    fn the_store_s_first_read_brings_the_kept_conversation() {
        let store = Arc::new(crate::store::Store::temp());
        let page = super::super::super::record(View::Inbox);
        store
            .save(&page, &mailbox::stored(&crate::data::inbox()))
            .unwrap();
        let kept = Selected {
            view: View::Inbox.number(),
            id: "t1".into(),
        };
        store.save(SELECTED, &kept).unwrap();
        let opened = mailbox::StoreRead {
            // Invalid for Keychain access: a second store open would fail.
            account: "test-startup".into(),
            view: View::Inbox,
            view_record: page,
            kept_label: None,
            window: Default::default(),
            client: None,
        }
        .run(None, Some(store))
        .unwrap();
        assert_eq!(opened.selected, Some(kept));
    }
}
