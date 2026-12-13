//! Search: the field in the sidebar, what it suggests while you type (from the mail already
//! listed), and running the search in Gmail.

use super::*;
use futures::StreamExt as _;
use nimbra_core::listing;

/// The app's icon for the search panel's footer, flat (no system glass or glare, which is
/// noise this small), light or dark with the theme: 36 pixels, for 18 pt on a Retina screen,
/// shrunk smoothly ahead of time (`sips -Z 36`) from the full-size flat icons. GPUI scales
/// an image down without smoothing, so a large icon drawn this small comes out jagged.
static SMALL_ICON: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-36.png")));
static SMALL_ICON_DARK: std::sync::LazyLock<std::sync::Arc<gpui::Image>> =
    std::sync::LazyLock::new(|| crate::ui::png(include_bytes!("../assets/app-icon-dark-36.png")));

/// The search panel's width.
const FINDER_WIDTH: f32 = 680.;

/// The space around the results inside their scrolling list, kept in view when the arrow
/// keys move to the first or last row (`reveal_finder_row`).
pub(super) const FINDER_PAD: f32 = 8.;

/// A row's padding at each side, its avatar (or icon) and the gap after it (`row_base`).
const ROW_PAD: f32 = 12.;
const ROW_AVATAR: f32 = 28.;
const ROW_GAP: f32 = 12.;

/// The room for a result's subject and preview lines: the panel, less its 1pt border on
/// each side, the list's padding, the row's padding, the avatar and the gap after it.
const HIT_TEXT: f32 = FINDER_WIDTH - 2. - 2. * FINDER_PAD - 2. * ROW_PAD - ROW_AVATAR - ROW_GAP;
/// The space between a result's subject and its paperclip (`attachment_pill`).
const HIT_PILL_GAP: f32 = 6.;

/// The accounts a search looks in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    /// Every account.
    All,
    /// One account, by id.
    Account(String),
}

/// One result in the search panel.
#[derive(Clone)]
pub(super) struct Hit {
    pub(super) sender: SharedString,
    pub(super) subject: SharedString,
    pub(super) snippet: SharedString,
    pub(super) time: SharedString,
    pub(super) unread: bool,
    /// The conversation itself, so clicking it can open it straight away.
    pub(super) mail: Box<Mail>,
}

impl Hit {
    pub(super) fn from_mail(mail: &Mail) -> Self {
        Hit {
            sender: mail.sender.clone().into(),
            subject: mail.subject.clone().into(),
            snippet: mail.snippet.clone().into(),
            time: mail.time.clone(),
            unread: mail.unread,
            mail: Box::new(mail.clone()),
        }
    }

    /// Whether its row has a line for the preview (rows without one are shorter).
    fn has_preview(&self) -> bool {
        !self.snippet.trim().is_empty()
    }
}

/// Search tips shown while the search box is empty: what to type, and the key of the
/// message saying what it finds.
pub(super) const SEARCH_TIPS: &[(&str, &str)] = &[
    ("from:", "search-tip-from"),
    ("cc:", "search-tip-cc"),
    ("bcc:", "search-tip-bcc"),
    ("has:attachment", "search-tip-attachment"),
    ("is:unread", "search-tip-unread"),
    ("newer_than:7d", "search-tip-week"),
];

/// Local results shown at most.
const LOCAL_HITS: usize = 8;
/// Up to this many mails are searched on the spot; more go to a background thread.
const SEARCH_INLINE: usize = 2000;
/// Results shown at most, from this Mac and the accounts' servers.
pub(super) const FINDER_HITS: usize = 12;

/// How many of a new search's results replace the last search's held ones while more are
/// still coming: about what the panel shows without scrolling.
const FINDER_FILL: usize = 5;

/// How many results the panel asks each account's server for.
const PANEL_PAGE: usize = 10;

/// What tells a result apart: its thread (or, for sample mail, its subject) and its
/// account.
type HitKey = (String, String);

/// An account's answer to a search: by account (`None`, the account shown), its results.
type Answer = (
    Option<String>,
    anyhow::Result<(Vec<mail::Summary>, Option<String>)>,
);

/// What the panel's search is still waiting for: the mail on this Mac searched off the
/// main thread, the mail kept on this Mac, and the accounts' servers.
#[derive(Clone, Copy, Default)]
pub(super) struct Coming {
    local: bool,
    pub(super) kept: bool,
    pub(super) server: bool,
}

impl Coming {
    fn any(self) -> bool {
        self.local || self.kept || self.server
    }
}

/// The last search's results held on screen while a new search gathers its own.
pub(super) struct Held {
    /// The new search's results so far, newest first.
    pending: Vec<Hit>,
    /// The "See all" row's words as they were when the hold began; None if there was no
    /// such row.
    see_all: Option<String>,
}

/// Whether a search's results wait, the last search's staying on screen: it has fewer
/// than fill the panel so far, and more is still coming.
fn holds(found: usize, coming: bool) -> bool {
    found < FINDER_FILL && coming
}

/// `found` put into `list` at their dates, newest first, leaving out any already there
/// (by `key`), keeping at most `cap`.
fn add_new<T, K: std::hash::Hash + Eq>(
    list: &mut Vec<T>,
    found: Vec<T>,
    key: impl Fn(&T) -> K,
    at: impl Fn(&T) -> i64,
    cap: usize,
) {
    crate::listing::insert_by_date(list, found, key, at);
    list.truncate(cap);
}

/// Someone the search panel offers above the conversations: picked, it finds all mail
/// exchanged with them (`person_query`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Person {
    pub(super) name: String,
    /// Lowercase.
    pub(super) address: String,
    /// What the mail on this Mac says about them: `Pass` once mail from them passed DMARC,
    /// so their picture is asked for only as for any other sender.
    pub(super) authenticity: mail::Authenticity,
}

/// The most people the search panel offers.
const PEOPLE: usize = 3;

/// The search for mail exchanged with a person picked in the search panel, on every kind
/// of account: their address alone when it cannot be one (`people_search_query`).
fn person_query(address: &str) -> String {
    nimbra_core::mail::people_search_query(address).unwrap_or_else(|| address.to_string())
}

/// Whether people are offered for what is typed: not for an empty query, nor one with
/// search words such as `from:`.
fn offers_people(query: &str) -> bool {
    let query = query.trim();
    !query.is_empty() && !query.contains(':')
}

/// Where row `sel` (0 is All results, then `people`, then the conversations) is among the
/// panel's children, which count the section titles. The first row of a section brings its
/// title into view with it.
fn finder_child(sel: usize, people: usize) -> usize {
    let people_rows = if people > 0 { 1 + people } else { 0 };
    match sel {
        0 | 1 => 0,
        _ if sel <= people => 1 + sel,
        _ if sel == people + 1 => 1 + people_rows,
        _ => 1 + people_rows + sel - people,
    }
}

/// Where the highlight goes when the conversations change from `before` to `after` below
/// `people`: a person picked stays picked, and so does All results above them; past the
/// people, as `selection_after`.
fn selection_with_people<K: PartialEq>(
    sel: usize,
    people: usize,
    before: &[K],
    after: &[K],
) -> usize {
    if people == 0 {
        return selection_after(sel, before, after);
    }
    if sel <= people {
        return sel;
    }
    selection_after(sel - people, before, after) + people
}

/// Where the highlight goes when the results change from `before` to `after` (their keys).
/// Row 0 is "All results", then the results, then "See all": a highlighted result stays
/// on it wherever it went, "See all" stays the last row, and the first result is
/// highlighted when the first ones come.
fn selection_after<K: PartialEq>(sel: usize, before: &[K], after: &[K]) -> usize {
    match sel.checked_sub(1).map(|k| before.get(k)) {
        None => usize::from(before.is_empty() && !after.is_empty()),
        Some(Some(key)) => after
            .iter()
            .position(|k| k == key)
            .map_or(sel.min(after.len()), |k| k + 1),
        Some(None) => after.len() + 1,
    }
}

/// The search's results in all, from every account's count: exact only when every one
/// was. None when any account could not say, rather than a number short by its share.
fn total_count(counts: &[Option<mail::SearchCount>]) -> Option<(usize, bool)> {
    counts.iter().try_fold((0, true), |(n, exact), count| {
        count.map(|c| (n + c.results, exact && c.exact))
    })
}

/// The last row's words: "See all results for “q”", with how many when the accounts said:
/// "about" when any of them could only estimate.
fn see_all_label(query: &str, count: Option<(usize, bool)>) -> String {
    let query = short(query, 40);
    match count {
        Some((1, true)) => t!("search-see-one", query = query),
        Some((n, true)) => t!(
            "search-see-count",
            n = n,
            count = crate::i18n::number(n as u64),
            query = query
        ),
        Some((n, false)) => t!(
            "search-see-about",
            n = n,
            count = crate::i18n::number(n as u64),
            query = query
        ),
        None => t!("search-see-all", query = query),
    }
    .to_string()
}

/// The "See all" row's words (`see_all_row`), if the results end in one: the held ones'
/// as they were, or, when the search found more than the panel shows (an account had more,
/// or `shown` fills it), this search's.
fn see_all_words(
    held: Option<&Held>,
    more: bool,
    shown: usize,
    query: &str,
    count: Option<(usize, bool)>,
) -> Option<String> {
    match held {
        Some(held) => held.see_all.clone(),
        None => (more || shown >= FINDER_HITS).then(|| see_all_label(query, count)),
    }
}

/// Whether an account said it has more than it answered with: a next page, or a full
/// page of `asked`.
fn has_more(answers: &[Answer], asked: usize) -> bool {
    answers.iter().any(|(_, result)| {
        result
            .as_ref()
            .is_ok_and(|(summaries, next)| next.is_some() || summaries.len() >= asked)
    })
}

/// The accounts' answers to a search as rows, newest first, each marked with its account
/// (`None`: the account shown). An account that failed is left out.
fn found_mails(answers: Vec<Answer>) -> Vec<Mail> {
    let mut mails: Vec<Mail> = answers
        .into_iter()
        .filter_map(|(account, result)| Some((account, result.ok()?.0)))
        .flat_map(|(account, summaries)| {
            summaries.into_iter().map(move |summary| match &account {
                Some(id) => listing::of_account::<Mail>(summary, id),
                None => Mail::from_summary(summary),
            })
        })
        .collect();
    mails.sort_by_key(|mail| std::cmp::Reverse(mail.timestamp_ms));
    mails
}

/// The rows of `after` above row `now` that were not in `before`: what went in above it.
fn inserted_above<K: PartialEq>(before: &[K], after: &[K], now: usize) -> Vec<usize> {
    (0..now.min(after.len()))
        .filter(|&k| !before.contains(&after[k]))
        .collect()
}

/// A mail's text to search, lowercased once when the panel is first typed in, and where
/// the mail is: in the list on screen (`view` None) or kept for a mailbox.
pub(super) struct Searchable {
    text: String,
    /// The addresses it was from, to or copied to (`exchanged_with`), lowercased, each
    /// between spaces: what a `with:` word finds.
    addresses: String,
    view: Option<View>,
    row: usize,
    identity: String,
    timestamp_ms: i64,
}

/// What tells a thread apart in the search: its id, or the subject for sample mail.
fn identity(mail: &Mail) -> &str {
    mail.id.as_deref().unwrap_or(&mail.subject)
}

pub(super) fn search_text(mail: &Mail) -> String {
    format!(
        "{} {} {} {} {}",
        mail.sender, mail.header.from.address, mail.subject, mail.snippet, mail.participants
    )
    .to_lowercase()
}

/// Every address a thread was from, to or copied to, as written.
fn exchanged_with(mail: &Mail) -> impl Iterator<Item = &str> {
    let headers = std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header));
    std::iter::once(mail.sender_address.as_str()).chain(headers.flat_map(|h| {
        std::iter::once(&h.from)
            .chain(&h.to)
            .chain(&h.cc)
            .map(|p| p.address.as_str())
    }))
}

/// `Searchable::addresses` of a mail.
fn search_addresses(mail: &Mail) -> String {
    let mut addresses = String::from(" ");
    for address in exchanged_with(mail).filter(|a| !a.is_empty()) {
        addresses.push_str(&address.to_lowercase());
        addresses.push(' ');
    }
    addresses
}

/// What a query looks for here, lowercased: its words, and the addresses of its `with:`
/// words (`mail::people_search_query`). Other Gmail operators are left to Gmail.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Terms {
    pub(super) words: Vec<String>,
    pub(super) with: Vec<String>,
}

impl Terms {
    pub(super) fn of(query: &str) -> Self {
        let mut terms = Terms::default();
        for word in query.split_whitespace() {
            match with_address(word) {
                Some(address) => terms.with.push(address),
                None if !word.contains(':') => terms.words.push(word.to_lowercase()),
                None => {}
            }
        }
        terms
    }

    /// Nothing to look for here.
    pub(super) fn is_empty(&self) -> bool {
        self.words.is_empty() && self.with.is_empty()
    }
}

/// The address of a `with:` search word (`mail::people_search_query`), lowercased.
pub(super) fn with_address(word: &str) -> Option<String> {
    let (key, value) = word.split_once(':')?;
    key.eq_ignore_ascii_case("with")
        .then(|| value.trim_matches('"').to_lowercase())
}

/// Whether sample mail is found by a search, as a provider would find it: each `with:`
/// word by an address the thread was from, to or copied to, and the rest of the query as
/// text in its sender, subject or snippet.
pub(super) fn sample_found(mail: &Mail, query: &str) -> bool {
    let query = query.to_lowercase();
    let mut with = Vec::new();
    let mut text = Vec::new();
    let mut subject = Vec::new();
    let mut from = Vec::new();
    for word in query.split_whitespace() {
        if let Some(address) = with_address(word) {
            with.push(address);
        } else if let Some(word) = word.strip_prefix("subject:") {
            subject.push(word.trim_matches('"'));
        } else if let Some(word) = word.strip_prefix("from:") {
            from.push(word.trim_matches('"'));
        } else {
            text.push(word);
        }
    }
    let text = text.join(" ");
    let exchanged = |address: &str| exchanged_with(mail).any(|a| a.eq_ignore_ascii_case(address));
    let in_subject = mail.subject.to_lowercase();
    let sender = format!("{} {}", mail.sender, mail.sender_address).to_lowercase();
    with.iter().all(|address| exchanged(address))
        && subject.iter().all(|word| in_subject.contains(word))
        && from.iter().all(|word| sender.contains(word))
        && [&mail.sender, &mail.subject, &mail.snippet]
            .iter()
            .any(|field| field.to_lowercase().contains(&text))
}

/// Whether a word of `text` starts with `word`, as the kept mail's search and the
/// servers' find it: "x11" finds "X11" and "x11rb", never "libx11".
fn starts_a_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !before.is_alphanumeric())
    })
}

/// The key of the search panel's Trash and Spam switch, as shown (`input::AltTab`).
const ANYWHERE_KEY: &str = "⌥⇥";

/// The search the accounts are asked for `typed`: with `in:anywhere` added when it looks in
/// Trash and Spam too (unless typed already).
pub(super) fn sent_query(typed: &str, anywhere: bool) -> String {
    if anywhere && !mail::searches_anywhere(typed) {
        format!("{typed} {}", mail::ANYWHERE)
    } else {
        typed.to_string()
    }
}

/// Whether the search leaves `mail` out, listed in `view`: what is in Trash or Spam, as
/// the servers' searches (and All results) do.
fn hidden_from_search(view: View, mail: &Mail) -> bool {
    nimbra_core::mail::Bin::of_view(view).is_some()
        || nimbra_core::mail::Bin::of_labels(&mail.labels).is_some()
}

/// The entries holding every word and every `with:` address, newest first, at most
/// `limit`.
pub(super) fn matching(index: &[Searchable], terms: &Terms, limit: usize) -> Vec<usize> {
    let with: Vec<String> = terms.with.iter().map(|a| format!(" {a} ")).collect();
    let mut found: Vec<usize> = (0..index.len())
        .filter(|&k| {
            let entry = &index[k];
            terms.words.iter().all(|w| starts_a_word(&entry.text, w))
                && with.iter().all(|a| entry.addresses.contains(a.as_str()))
        })
        .collect();
    found.sort_by(|a, b| index[*b].timestamp_ms.cmp(&index[*a].timestamp_ms));
    found.truncate(limit);
    found
}

impl Nimbra {
    /// Whether there is more than one account to search.
    pub(super) fn several_accounts(&self) -> bool {
        !self.is_demo() && self.settings.accounts.len() >= 2
    }

    /// The accounts a search started here looks in: the search's own, every account's
    /// from All inboxes (and every account's other mailboxes), or the account shown.
    fn search_scope_here(&self) -> Scope {
        if !self.several_accounts() {
            Scope::Account(self.account_id.clone())
        } else if self.mailbox.base() == View::Search {
            self.search_scope.clone()
        } else if self.mailbox.is_every() {
            Scope::All
        } else {
            Scope::Account(self.account_id.clone())
        }
    }

    /// The accounts the search panel searches: as picked, or as where the window is.
    pub(super) fn scope(&self) -> Scope {
        self.finder_scope
            .clone()
            .unwrap_or_else(|| self.search_scope_here())
    }

    /// Whether a thread is in the accounts searched.
    fn in_scope(&self, scope: &Scope, mail: &Mail) -> bool {
        match scope {
            Scope::All => true,
            Scope::Account(id) => self.account_of(mail) == id,
        }
    }

    /// Picks the accounts the search panel searches, and searches them.
    pub(super) fn set_scope(&mut self, scope: Scope, cx: &mut Context<Self>) {
        if self.scope() == scope {
            return;
        }
        self.finder_scope = Some(scope);
        self.finder_changed(cx);
    }

    /// Tab and Shift-Tab: the next or previous of All accounts and each account.
    pub(super) fn step_scope(&mut self, delta: isize, cx: &mut Context<Self>) {
        let scopes: Vec<Scope> = std::iter::once(Scope::All)
            .chain(
                self.settings
                    .accounts
                    .iter()
                    .map(|account| Scope::Account(account.id.clone())),
            )
            .collect();
        let now = scopes.iter().position(|s| *s == self.scope()).unwrap_or(0) as isize;
        let next = (now + delta).rem_euclid(scopes.len() as isize) as usize;
        self.finder_scope_scroll.scroll_to_item(next);
        self.set_scope(scopes[next].clone(), cx);
    }

    /// / or ⌘F: the search panel.
    pub(super) fn focus_search(&mut self, cx: &mut Context<Self>) {
        if self.compose.is_some()
            || self.modal_open()
            || matches!(self.status, Status::SignedOut | Status::SigningIn)
        {
            return;
        }
        self.menu = None;
        self.palette = false;
        self.finder_open = true;
        self.finder_index = None;
        self.finder_scope = None;
        let query = self.typed_query();
        self.finder
            .update(cx, |input, cx| input.set(query, usize::MAX, cx));
        self.finder_changed(cx);
        self.pending_focus = Some(self.finder.read(cx).focus_handle(cx));
        // The row of accounts is measured as it is first drawn: drawn once more, its edges
        // know whether there is more to scroll to.
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        cx.notify();
    }

    /// Closes the search panel, its results with it. The accounts picked there stay for the
    /// search it runs (`run_search` lets go of them) and are let go when it opens again.
    pub(super) fn close_finder(&mut self, cx: &mut Context<Self>) {
        self.finder_open = false;
        self.finder_index = None;
        self.reset_finder_search();
        self.finder_hits.clear();
        self.finder_people.clear();
        self.finder_sel = 0;
        self.pending_focus = Some(self.focus.clone());
        crate::memory::settle();
        cx.notify();
    }

    /// Lets go of the panel's search: answers still on their way are no longer wanted.
    fn reset_finder_search(&mut self) {
        self.finder_gen += 1;
        self.finder_coming = Coming::default();
        self.finder_held = None;
        self.finder_more = false;
        self.finder_count = None;
    }

    /// What was typed changed: results from the mail on this Mac at once, then the mail kept
    /// on this Mac and (after a short pause) the accounts' own search, each put in at its
    /// dates.
    pub(super) fn finder_changed(&mut self, cx: &mut Context<Self>) {
        let typed = self.finder.read(cx).text().trim().to_string();
        let query = sent_query(&typed, self.search_anywhere);
        // The "See all" row as it is, kept with the results on screen if they are held.
        let see_all = match &self.finder_held {
            Some(held) => held.see_all.clone(),
            None => self.see_all_row(),
        };
        self.reset_finder_search();
        self.finder_query = typed.clone();
        self.pictures.new_view(std::time::Instant::now());
        // The people for what is typed, at once: they are known here, and stay as the
        // conversations come in under them.
        let people = self.people_for(&typed);
        if people != self.finder_people {
            self.finder_people = people;
            self.finder_sel =
                usize::from(!self.finder_people.is_empty() || !self.finder_hits.is_empty());
        }
        let generation = self.finder_gen;
        let local = self.local_hits(&query, generation, cx);
        // Then the mail kept on this Mac, older than what is in memory, offline too.
        self.kept_hits(&query, generation, cx);
        let searching = typed.chars().count() >= 2 && self.connection.is_some();
        self.finder_coming.server = searching;
        // Too few yet to fill the panel, with more on its way: the last results stay and
        // these wait with whatever comes next (`add_hits`), so the panel does not drop to a
        // row or two between letters.
        if !self.finder_hits.is_empty() && holds(local.len(), self.finder_coming.any()) {
            self.finder_held = Some(Held {
                pending: local,
                see_all,
            });
        } else {
            self.show_gathered(local);
        }
        cx.notify();
        if !searching {
            return;
        }
        // The accounts searched: each one, or the one picked. `None` for the account shown,
        // whose rows carry no account.
        let asked: Vec<(Option<String>, Arc<mail::Client>)> = match self.scope() {
            Scope::All if self.several_accounts() => self
                .every_accounts(View::ALL_INBOXES)
                .into_iter()
                .map(|(id, client, _)| (Some(id), client))
                .collect(),
            Scope::Account(id) if id != self.account_id => self
                .client_for(Some(&id))
                .map(|client| (Some(id), client))
                .into_iter()
                .collect(),
            _ => self
                .connection
                .clone()
                .map(|c| (None, c))
                .into_iter()
                .collect(),
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(350))
                .await;
            if this
                .update(cx, |this, _| this.finder_gen != generation)
                .unwrap_or(true)
            {
                return;
            }
            // A deadline each, so that one account cannot hold up the others.
            let executor = cx.background_executor().clone();
            let mut pending: futures::stream::FuturesUnordered<_> = asked
                .iter()
                .cloned()
                .map(|(account, client)| {
                    let q = query.clone();
                    let page = within(&executor, async move {
                        crate::checking::searching(View::Search, || {
                            client.threads_page(View::Search, Some(&q), PANEL_PAGE, None)
                        })
                    });
                    async move { (account, page.await) }
                })
                .collect();
            // What every account has answered after a moment (all of them, if they are in by
            // then), together; then each slower account's results as they come.
            let mut answers = crate::checking::answered_within(
                &executor,
                &mut pending,
                crate::checking::SEARCH_GRACE,
            )
            .await;
            loop {
                let more = !pending.is_empty();
                let beyond = has_more(&answers, PANEL_PAGE);
                // Gmail's results do not say whether they have files: asked apart, after.
                let runs: Vec<(Option<String>, Vec<String>, i64)> = answers
                    .iter()
                    .filter_map(|(account, result)| {
                        let (summaries, _) = result.as_ref().ok()?;
                        summaries
                            .iter()
                            .any(|s| s.has_attachments.is_none())
                            .then(|| {
                                let ids = summaries.iter().map(|s| s.id.clone()).collect();
                                let newest =
                                    summaries.iter().map(|s| s.timestamp_ms).max().unwrap_or(0);
                                (account.clone(), ids, newest)
                            })
                    })
                    .collect();
                let mails = found_mails(std::mem::take(&mut answers));
                let wanted = this
                    .update(cx, |this, cx| {
                        if this.finder_gen != generation {
                            return false;
                        }
                        // Searching until the last account has answered (or failed).
                        this.finder_coming.server = more;
                        this.finder_more |= beyond;
                        this.add_hits(mails.iter().map(Hit::from_mail).collect());
                        for (account, ids, newest) in runs.iter().cloned() {
                            let account = account.unwrap_or_else(|| this.account_id.clone());
                            let label = Some(query.clone());
                            this.ask_files(account, View::Search, label, ids, newest, cx);
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !wanted {
                    return;
                }
                let Some(answer) = pending.next().await else {
                    break;
                };
                answers = vec![answer];
            }
            // Then how many results each account has in all, asked once every page is in so
            // that counting never holds the results back (an IMAP account answers from the
            // search it has just run). The row's words change once, with every count in.
            let counts = futures::future::join_all(asked.into_iter().map(|(_, client)| {
                let q = query.clone();
                within(&executor, async move { client.search_count(&q) })
            }))
            .await;
            let counts: Vec<Option<mail::SearchCount>> = counts
                .into_iter()
                .map(|count| count.ok().flatten())
                .collect();
            let total = total_count(&counts);
            this.update(cx, |this, cx| {
                if this.finder_gen == generation {
                    this.finder_count = total;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The words of the "See all" row that ends the results, if they end in one: when the
    /// search found more than the panel shows (an account had more, or the panel is full).
    /// While the last search's results are held, their row stays as it was.
    fn see_all_row(&self) -> Option<String> {
        see_all_words(
            self.finder_held.as_ref(),
            self.finder_more,
            self.finder_hits.len(),
            &self.finder_query,
            self.finder_count,
        )
    }

    /// Some of this search's results, from any source: while the last search's are held,
    /// gathered with this search's others, and shown in their place once they fill the
    /// panel or nothing more is coming; otherwise put in the list on screen at their dates.
    /// Whoever calls it has marked its source as answered (`finder_coming`) first.
    /// Sets whether results have files attached, as `attachment_flags` found, on those of
    /// `account` that do not know, shown or held.
    pub(super) fn take_hit_flags(&mut self, account: &str, found: &HashMap<&str, bool>) {
        let shown = self.account_id.clone();
        let held = self.finder_held.as_mut().map(|held| &mut held.pending);
        for hit in self
            .finder_hits
            .iter_mut()
            .chain(held.into_iter().flatten())
        {
            let mail = &mut hit.mail;
            if mail.account.as_deref().unwrap_or(&shown) == account
                && mail.has_attachments.is_none()
                && let Some(has) = mail.id.as_deref().and_then(|id| found.get(id))
            {
                mail.has_attachments = Some(*has);
            }
        }
    }

    pub(super) fn add_hits(&mut self, found: Vec<Hit>) {
        let Some(mut held) = self.finder_held.take() else {
            self.add_shown(found);
            return;
        };
        add_new(
            &mut held.pending,
            found,
            |hit| self.hit_key(hit),
            |hit| hit.mail.timestamp_ms,
            FINDER_HITS,
        );
        if holds(held.pending.len(), self.finder_coming.any()) {
            self.finder_held = Some(held);
        } else {
            self.show_gathered(held.pending);
        }
    }

    /// Shows this search's own results, from the top, in place of whatever was shown.
    fn show_gathered(&mut self, hits: Vec<Hit>) {
        self.finder_hits = hits;
        self.finder_sel =
            usize::from(!self.finder_hits.is_empty() || !self.finder_people.is_empty());
        // At once rather than at the next layout, so that results coming before it see the
        // list at its top (`finder_anchor`).
        self.finder_scroll.set_offset(gpui::point(px(0.), px(0.)));
    }

    /// Results put in the list on screen at their dates, newest first and at most
    /// `FINDER_HITS`. The highlight stays on its result; scrolled down, the row held in
    /// place (`finder_anchor`) stays where it is on screen.
    fn add_shown(&mut self, found: Vec<Hit>) {
        if found.is_empty() {
            return;
        }
        let anchor = self.finder_anchor();
        let before: Vec<HitKey> = self.finder_hits.iter().map(|h| self.hit_key(h)).collect();
        let previews: Vec<bool> = self.finder_hits.iter().map(Hit::has_preview).collect();
        let mut hits = std::mem::take(&mut self.finder_hits);
        add_new(
            &mut hits,
            found,
            |hit| self.hit_key(hit),
            |hit| hit.mail.timestamp_ms,
            FINDER_HITS,
        );
        let after: Vec<HitKey> = hits.iter().map(|h| self.hit_key(h)).collect();
        let people = self.finder_people.len();
        self.finder_sel = selection_with_people(self.finder_sel, people, &before, &after);
        // Rows that are new above the one held move it down by their heights; each is as
        // tall as a row drawn before with a preview line, or without one, like it.
        if let Some((key, height)) = anchor
            && let Some(now) = after.iter().position(|k| *k == key)
        {
            let drawn = |preview: bool| {
                let k = previews.iter().position(|p| *p == preview)?;
                self.finder_scroll
                    .bounds_for_item(k + self.first_hit_child())
            };
            let moved: f32 = inserted_above(&before, &after, now)
                .into_iter()
                .map(|k| {
                    drawn(hits[k].has_preview()).map_or(height, |b| from_screen(b.size.height))
                })
                .sum();
            if moved > 0. {
                let offset = self.finder_scroll.offset();
                self.finder_scroll
                    .set_offset(gpui::point(offset.x, offset.y - to_screen(moved)));
            }
        }
        self.finder_hits = hits;
    }

    /// The people offered for what is typed, best first, at most `PEOPLE`, never the user's
    /// own addresses: Apple Contacts while it is on, then those the accounts learnt from
    /// mail (`match_contacts`, as the composer suggests them). The one place the panel's
    /// people come from. From memory alone: no network.
    fn people_for(&self, query: &str) -> Vec<Person> {
        if !offers_people(query) {
            return Vec::new();
        }
        let mut people: Vec<Person> = self
            .match_contacts(query.trim(), &[])
            .into_iter()
            .filter(|p| nimbra_core::mail::people_search_query(&p.address).is_some())
            .take(PEOPLE)
            .map(|p| Person {
                address: p.address.to_lowercase(),
                name: p.name,
                authenticity: mail::Authenticity::Unknown,
            })
            .collect();
        for person in &mut people {
            person.authenticity = self.vouched(&person.address);
        }
        people
    }

    /// `Pass` when mail on this Mac from `address` passed DMARC, else `Unknown`: someone
    /// known only from mail that did not wears no picture that needs a pass.
    fn vouched(&self, address: &str) -> mail::Authenticity {
        let passed = self
            .mails
            .iter()
            .chain(self.cache.values().flatten())
            .flat_map(|mail| {
                std::iter::once(&mail.header).chain(mail.earlier.iter().map(|e| &e.header))
            })
            .any(|header| {
                header.authenticity == mail::Authenticity::Pass
                    && header.from.address.eq_ignore_ascii_case(address)
            });
        if passed {
            mail::Authenticity::Pass
        } else {
            mail::Authenticity::Unknown
        }
    }

    /// The panel's child that is the first conversation: after "All results", the people
    /// (with their title) and the Conversations title.
    fn first_hit_child(&self) -> usize {
        let people = self.finder_people.len();
        2 + if people > 0 { 1 + people } else { 0 }
    }

    /// What tells a result apart: its thread and its account.
    fn hit_key(&self, hit: &Hit) -> HitKey {
        (
            identity(&hit.mail).to_string(),
            self.account_of(&hit.mail).to_string(),
        )
    }

    /// The result to hold in place on screen while more go in above it, and its height:
    /// the highlighted one if it is in view, otherwise the first in view. None at the top of
    /// the results (those that go in above show there), when that is "All results"
    /// (nothing ever goes in above it), or before the panel is laid out.
    fn finder_anchor(&self) -> Option<(HitKey, f32)> {
        let scroll = &self.finder_scroll;
        let view = scroll.bounds();
        if view.size.height <= px(0.)
            || !super::list::scrolled_down(-from_screen(scroll.offset().y))
        {
            return None;
        }
        // The results' rows come after "All results", the people and the Conversations title.
        let first = self.first_hit_child();
        let in_view = |k: usize| {
            scroll
                .bounds_for_item(k + first)
                .filter(|b| b.bottom() > view.top() && b.top() < view.bottom())
        };
        let highlighted = self.finder_sel.checked_sub(1 + self.finder_people.len());
        if self.finder_sel == 0
            && scroll
                .bounds_for_item(0)
                .is_some_and(|b| b.bottom() > view.top())
        {
            return None;
        }
        let (k, bounds) = highlighted
            .and_then(|k| Some((k, in_view(k)?)))
            .or_else(|| (0..self.finder_hits.len()).find_map(|k| Some((k, in_view(k)?))))?;
        let hit = self.finder_hits.get(k)?;
        Some((self.hit_key(hit), from_screen(bounds.size.height)))
    }

    /// Mail on this Mac matching every word typed (Gmail operators like `from:` are left to
    /// Gmail), newest first. A small corpus is searched at once; a large one off the main
    /// thread (`finder_coming`), its hits put in when they come if nothing was typed since.
    fn local_hits(&mut self, query: &str, generation: u64, cx: &mut Context<Self>) -> Vec<Hit> {
        let terms = Terms::of(query);
        if terms.is_empty() {
            return Vec::new();
        }
        let index = match &self.finder_index {
            Some(index) => index.clone(),
            None => {
                let index: Arc<[Searchable]> = self.searchables().into();
                self.finder_index = Some(index.clone());
                index
            }
        };
        if index.len() <= SEARCH_INLINE {
            return self.hits_at(&index, &matching(&index, &terms, LOCAL_HITS));
        }
        self.finder_coming.local = true;
        cx.spawn(async move |this, cx| {
            let found = {
                let index = index.clone();
                cx.background_spawn(async move { matching(&index, &terms, LOCAL_HITS) })
                    .await
            };
            this.update(cx, |this, cx| {
                if this.finder_gen != generation {
                    return;
                }
                this.finder_coming.local = false;
                let hits = this.hits_at(&index, &found);
                this.add_hits(hits);
                cx.notify();
            })
            .ok();
        })
        .detach();
        Vec::new()
    }

    /// Every mail on this Mac once, with its text to search.
    fn searchables(&self) -> Vec<Searchable> {
        let (shown, anywhere) = (self.mailbox, self.search_anywhere);
        let listed = self
            .mails
            .iter()
            .enumerate()
            .filter(move |(_, mail)| anywhere || !hidden_from_search(shown, mail))
            .map(|(row, mail)| (None, row, mail));
        let kept = self.cache.iter().flat_map(|(view, mails)| {
            mails
                .iter()
                .enumerate()
                .filter(move |(_, mail)| anywhere || !hidden_from_search(*view, mail))
                .map(move |(row, mail)| (Some(*view), row, mail))
        });
        let mut seen = HashSet::new();
        listed
            .chain(kept)
            .filter(|(_, _, mail)| seen.insert(identity(mail)))
            .map(|(view, row, mail)| Searchable {
                text: search_text(mail),
                addresses: search_addresses(mail),
                view,
                row,
                identity: identity(mail).to_string(),
                timestamp_ms: mail.timestamp_ms,
            })
            .collect()
    }

    /// The hits for these entries, leaving out any whose mail has moved since.
    fn hits_at(&self, index: &[Searchable], found: &[usize]) -> Vec<Hit> {
        let scope = self.scope();
        found
            .iter()
            .filter_map(|&k| {
                let entry = &index[k];
                let mail = match entry.view {
                    None => self.mails.get(entry.row),
                    Some(view) => self.cache.get(&view)?.get(entry.row),
                }?;
                (identity(mail) == entry.identity && self.in_scope(&scope, mail))
                    .then(|| Hit::from_mail(mail))
            })
            .collect()
    }

    /// Removes one search from the recent ones.
    fn forget_search(&mut self, query: &str, cx: &mut Context<Self>) {
        self.settings.recent_searches.retain(|q| q != query);
        let rows = self.settings.recent_searches.len() + SEARCH_TIPS.len();
        self.finder_sel = self.finder_sel.min(rows.saturating_sub(1));
        self.save_settings(cx);
        cx.notify();
    }

    pub(super) fn finder_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let empty = self.finder.read(cx).text().trim().is_empty();
        let rows = if empty {
            self.settings.recent_searches.len() + SEARCH_TIPS.len()
        } else {
            self.finder_hits.len()
                + self.finder_people.len()
                + 1
                + usize::from(self.see_all_row().is_some())
        };
        if rows == 0 {
            return;
        }
        self.finder_sel = (self.finder_sel as isize + delta).rem_euclid(rows as isize) as usize;
        // Keep the highlighted row in view. Its place among the panel's children counts the
        // section titles above it.
        let child = if empty {
            let recent = self.settings.recent_searches.len();
            let recent_title = usize::from(recent > 0);
            if self.finder_sel < recent {
                recent_title + self.finder_sel
            } else {
                recent_title + recent + 1 + (self.finder_sel - recent)
            }
        } else {
            finder_child(self.finder_sel, self.finder_people.len())
        };
        self.reveal_finder_row(child);
        cx.notify();
    }

    /// Scrolls the results just enough to show row `child` with the list's own space around
    /// it (`reveal_row`).
    fn reveal_finder_row(&self, child: usize) {
        reveal_row(&self.finder_scroll, child, FINDER_PAD);
    }

    /// Return: open the highlighted result, or all results for what was typed.
    pub(super) fn finder_open_selected(&mut self, cx: &mut Context<Self>) {
        let query = self.finder.read(cx).text().trim().to_string();
        if query.is_empty() {
            // A recent search or a tip.
            let recent = self.settings.recent_searches.clone();
            if let Some(text) = recent.get(self.finder_sel) {
                let text = text.clone();
                self.finder
                    .update(cx, |input, cx| input.set(text, usize::MAX, cx));
                self.finder_changed(cx);
            } else if let Some((tip, _)) = SEARCH_TIPS.get(self.finder_sel - recent.len()) {
                let text = tip.to_string();
                let text = if text.ends_with(':') {
                    text
                } else {
                    format!("{text} ")
                };
                self.finder
                    .update(cx, |input, cx| input.set(text, usize::MAX, cx));
                self.finder_changed(cx);
            }
            return;
        }
        // A person: all mail exchanged with them.
        if let Some(person) = self
            .finder_sel
            .checked_sub(1)
            .and_then(|i| self.finder_people.get(i))
        {
            let query = person_query(&person.address);
            self.search_for(&query, None, cx);
            return;
        }
        // "See all results", after the last result, is "All results" again.
        let hit = self
            .finder_sel
            .checked_sub(1 + self.finder_people.len())
            .and_then(|i| self.finder_hits.get(i))
            .cloned();
        self.open_hit(&query, hit.map(|h| *h.mail), cx);
    }

    /// Return or a click on a result: opens it in the results for `query`. While the last
    /// search's results are held, they are not this search's: all results for `query`.
    fn open_hit(&mut self, query: &str, mail: Option<Mail>, cx: &mut Context<Self>) {
        let mail = mail.filter(|_| self.finder_held.is_none());
        self.search_for(query, mail, cx);
    }

    /// Right-click › Mail from…, All mail with… or Mail with this subject, and their
    /// commands: searches for what is related to the thread at `row` (`related_query`).
    pub(super) fn find_related(&mut self, row: usize, related: Related, cx: &mut Context<Self>) {
        if let Some(query) = self.related_query_at(row, related) {
            self.search_for(&query, None, cx);
        }
    }

    /// The search `related` makes for the thread at `row`, if it has what it needs.
    pub(super) fn related_query_at(&self, row: usize, related: Related) -> Option<String> {
        let mail = self.mails.get(row)?;
        let own = self.own_addresses(self.account_of(mail));
        related_query(related, &mail.row, &own)
    }

    /// Runs a search: the results list, opening `open` in it if given. `open` is shown at
    /// once, and stays in the list even if Gmail's results do not include it.
    pub(super) fn search_for(&mut self, query: &str, open: Option<Mail>, cx: &mut Context<Self>) {
        let open_mail = open;
        let open = open_mail.as_ref().and_then(|m| m.id.clone());
        let recent = &mut self.settings.recent_searches;
        recent.retain(|q| !q.eq_ignore_ascii_case(query));
        recent.insert(0, query.to_string());
        recent.truncate(6);
        self.save_settings(cx);
        self.close_finder(cx);
        let text = query.to_string();
        self.search
            .update(cx, |input, cx| input.set(text, usize::MAX, cx));
        // Already in the list on screen: just open it.
        if let Some(id) = &open
            && self.mailbox.base() == View::Search
            && self.query == sent_query(query, self.search_anywhere)
            && let Some(index) = self.mails.iter().position(|m| m.id.as_ref() == Some(id))
        {
            self.open(index);
            self.open_selected(cx);
            return;
        }
        // Looked for in the first listing of the results only.
        self.open_when_listed =
            open_mail
                .as_ref()
                .zip(open)
                .map(|(mail, id)| super::mailbox::Wanted {
                    account: self.account_of(mail).to_string(),
                    id,
                    listings: 1,
                });
        self.search_opened = open_mail.clone();
        self.run_search(cx);
        // Sample mail is searched on the spot (and has no ids: matched by subject).
        if self.is_demo() {
            self.open_when_listed = None;
            if let Some(mail) = self.search_opened.take()
                && let Some(index) = self.mails.iter().position(|m| m.subject == mail.subject)
            {
                self.open(index);
                self.open_selected(cx);
            }
        }
        // Opened straight away (run_search listed it), while the rest of the results load.
        if open_mail.is_some() && !self.is_demo() && self.search_opened.is_some() {
            self.open(0);
            self.open_selected(cx);
            cx.notify();
        }
    }

    /// The search panel.
    pub(super) fn finder_view(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.finder.read(cx).text().trim().to_string();
        let empty = query.is_empty();
        let hover = t.hover;
        let row_base = move |id: usize, active: bool| {
            div()
                .id(("finder-row", id))
                .flex()
                .items_center()
                .gap(dp(ROW_GAP))
                .px(dp(ROW_PAD))
                .py(dp(8.))
                .rounded(dp(10.))
                .cursor_pointer()
                .when(active, |d| d.bg(t.selected))
                .when(!active, |d| d.hover(move |s| s.bg(hover)))
                .press(t)
        };
        let section = |label: &str| {
            div()
                .pl(dp(12.))
                .pt(dp(10.))
                .pb(dp(6.))
                .child(overline(label.to_string(), t.faint))
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        if empty {
            let recent = &self.settings.recent_searches;
            if !recent.is_empty() {
                rows.push(
                    div()
                        .flex()
                        .items_end()
                        .pr(dp(6.))
                        .child(section(&t!("search-recent")).flex_1())
                        .child(
                            div()
                                .id("finder-clear-recent")
                                .mb(dp(3.))
                                .px(dp(6.))
                                .py(dp(2.))
                                .rounded(dp(6.))
                                .cursor_pointer()
                                .text_size(dp(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text3)
                                .hover(move |s| s.bg(hover).text_color(t.text))
                                .press(t)
                                .child(t!("search-clear-recent"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.settings.recent_searches.clear();
                                    this.finder_sel = 0;
                                    this.save_settings(cx);
                                    cx.notify();
                                })),
                        )
                        .into_any_element(),
                );
            }
            for (i, text) in recent.iter().enumerate() {
                let value = text.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .group("finder-recent")
                        .child(icon("clock", 15., t.text3))
                        .child(div().flex_1().min_w(dp(0.)).child(short(text, 70)))
                        .child({
                            // Removes just this search.
                            let gone = text.clone();
                            div()
                                .id(("finder-forget", i))
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(dp(22.))
                                .rounded(dp(6.))
                                .when(self.finder_sel != i, |d| {
                                    d.invisible().group_hover("finder-recent", |s| s.visible())
                                })
                                .hover(move |s| s.bg(hover))
                                .press(t)
                                .child(icon("x", 13., t.text3))
                                .tooltip(tip(t.dark, t!("search-forget-recent"), ""))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.forget_search(&gone, cx);
                                }))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let v = value.clone();
                            this.finder
                                .update(cx, |input, cx| input.set(v, usize::MAX, cx));
                            this.finder_changed(cx);
                            this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
                        }))
                        .into_any_element(),
                );
            }
            rows.push(section(&t!("search-tips")).into_any_element());
            for (k, (tip, what)) in SEARCH_TIPS.iter().enumerate() {
                let i = recent.len() + k;
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(icon("zap", 15., t.text3))
                        .child(
                            div()
                                .font_family(crate::theme::MONO)
                                .text_size(dp(12.5))
                                .child(*tip),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .text_color(t.text3)
                                .child(crate::i18n::lookup(what, None)),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let text = if tip.ends_with(':') {
                                tip.to_string()
                            } else {
                                format!("{tip} ")
                            };
                            this.finder
                                .update(cx, |input, cx| input.set(text, usize::MAX, cx));
                            this.finder_changed(cx);
                            this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
                        }))
                        .into_any_element(),
                );
            }
        } else {
            let q = query.clone();
            rows.push(
                row_base(0, self.finder_sel == 0)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(dp(ROW_AVATAR))
                            .rounded(dp(8.))
                            .bg(gradient(
                                135.,
                                c(crate::theme::primary().0, 1.),
                                c(crate::theme::primary().1, 1.),
                            ))
                            .child(icon("search", 15., gpui::white())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .child(t!("search-all-results", query = short(&query, 50))),
                    )
                    .when(self.finder_sel == 0, |d| d.child(kbd(t, "↵")))
                    .on_click(cx.listener(move |this, _, _, cx| this.search_for(&q, None, cx)))
                    .into_any_element(),
            );
            if !self.finder_people.is_empty() {
                rows.push(section(&t!("search-people")).into_any_element());
            }
            for (k, person) in self.finder_people.iter().enumerate() {
                let i = k + 1;
                let label = if person.name.is_empty() {
                    &person.address
                } else {
                    &person.name
                };
                let address = person.address.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(self.face(
                            &person.address,
                            person.authenticity,
                            crate::data::tone_for(label),
                            &crate::data::initials(label),
                            ROW_AVATAR,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .child(
                                    div()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(short(label, 60)),
                                )
                                .when(!person.name.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .truncate()
                                            .text_size(dp(12.))
                                            .text_color(t.text3)
                                            .child(short(&person.address, 70)),
                                    )
                                }),
                        )
                        .when(self.finder_sel == i, |d| d.child(kbd(t, "↵")))
                        .tooltip(tip(t.dark, t!("search-person-tip"), ""))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.search_for(&person_query(&address), None, cx)
                        }))
                        .into_any_element(),
                );
            }
            if !self.finder_hits.is_empty() {
                rows.push(section(&t!("search-conversations")).into_any_element());
            }
            let people = self.finder_people.len();
            let lines = super::list::RowText::of(crate::settings::TextSize::Default);
            for (k, hit) in self.finder_hits.iter().enumerate() {
                let i = k + 1 + people;
                let (q, mail) = (query.clone(), Some((*hit.mail).clone()));
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(self.sender_avatar(&hit.mail, false, ROW_AVATAR))
                        .child(
                            // The list's lines: its sender, subject and preview heights at
                            // the default text size, with its gap between them.
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .flex()
                                .flex_col()
                                .gap(dp(super::list::LINE_GAP))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .h(dp(lines.first))
                                        .gap(dp(8.))
                                        .child(
                                            div()
                                                .font_weight(if hit.unread {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::MEDIUM
                                                })
                                                .child(short(&hit.sender, 30)),
                                        )
                                        .when(hit.unread, |d| {
                                            d.child(div().size(dp(6.)).rounded_full().bg(t.mint))
                                        })
                                        // Where it is, as in the full results: its mailbox,
                                        // then its label (any open one included: results
                                        // come from everywhere).
                                        .children(super::list::mailbox_of(&hit.mail.labels).map(
                                            |(icon_name, name)| {
                                                super::list::place_chip(t, icon_name, &name)
                                            },
                                        ))
                                        .children(
                                            super::list::row_tag(
                                                t,
                                                &hit.mail,
                                                self.labels_on(&hit.mail).next().map(
                                                    |(index, label)| {
                                                        let account = self.account_of(&hit.mail);
                                                        (label, self.label_tint(t, account, index))
                                                    },
                                                ),
                                            )
                                            .map(|(label, tint)| pill(t, &label, tint)),
                                        )
                                        .child(div().flex_1())
                                        .child(mono(hit.time.clone(), t.text3)),
                                )
                                // Subject and preview on a line each, cut at the edge, so
                                // every result is the same height.
                                // Cut with "…" by measure: GPUI's own truncation crops instead.
                                // Files attached: a paperclip right after the subject, which
                                // is cut shorter to make room for it.
                                .map(|d| {
                                    let files = hit.mail.has_attachments == Some(true);
                                    let room = if files {
                                        ATTACHMENT_PILL_WIDTH + HIT_PILL_GAP
                                    } else {
                                        0.
                                    };
                                    d.child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .h(dp(lines.second))
                                            .line_height(dp(lines.line))
                                            .gap(dp(HIT_PILL_GAP))
                                            .child(
                                                div()
                                                    .min_w(dp(0.))
                                                    .truncate()
                                                    .text_color(t.text2)
                                                    .child(fit_at(
                                                        &hit.subject,
                                                        HIT_TEXT - room,
                                                        13.,
                                                        cx,
                                                    )),
                                            )
                                            // The line keeps its height: the pill is
                                            // centred on it and stands out of it a little,
                                            // as the list's does.
                                            .when(files, |d| {
                                                d.child(
                                                    div()
                                                        .flex()
                                                        .flex_none()
                                                        .items_center()
                                                        .h(dp(0.))
                                                        .child(attachment_pill(t)),
                                                )
                                            }),
                                    )
                                })
                                .when(hit.has_preview(), |d| {
                                    d.child(
                                        div()
                                            .h(dp(lines.second))
                                            .line_height(dp(lines.line))
                                            .truncate()
                                            .text_size(dp(12.))
                                            .text_color(t.text3)
                                            .child(fit_at(&hit.snippet, HIT_TEXT, 12., cx)),
                                    )
                                }),
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_hit(&q, mail.clone(), cx)),
                        )
                        .into_any_element(),
                );
            }
            // The panel shows the newest few; the rest are in the full results.
            if let Some(label) = self.see_all_row() {
                let i = self.finder_hits.len() + 1 + people;
                let q = query.clone();
                rows.push(
                    row_base(i, self.finder_sel == i)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(dp(ROW_AVATAR))
                                .child(icon("search", 15., t.text3)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .text_color(t.text2)
                                .child(label),
                        )
                        .when(self.finder_sel == i, |d| d.child(kbd(t, "↵")))
                        .on_click(cx.listener(move |this, _, _, cx| this.search_for(&q, None, cx)))
                        .into_any_element(),
                );
            }
            if self.finder_hits.is_empty() && people == 0 && !self.finder_coming.any() {
                rows.push(
                    div()
                        .px(dp(12.))
                        .py(dp(14.))
                        .text_color(t.text3)
                        .child(t!("search-nothing-yet"))
                        .into_any_element(),
                );
            }
        }
        // With several accounts: which ones are searched, All accounts or one, as chips.
        let several = self.several_accounts();
        let scope_row = several.then(|| {
            let picked = self.scope();
            let chip = |id: usize, scope: Scope, face: AnyElement, label: SharedString| {
                account_pill(t, ("finder-scope", id), picked == scope, face, label).on_click(
                    cx.listener(move |this, _, _, cx| {
                        // Let go after dragging the row: that picked nothing.
                        if this.pill_dragged {
                            return;
                        }
                        this.set_scope(scope.clone(), cx);
                        this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
                        cx.notify();
                    }),
                )
            };
            let all = every_accounts_face(t);
            let mut chips = vec![chip(0, Scope::All, all, t!("search-all-accounts"))];
            for (i, account) in self.settings.accounts.iter().enumerate() {
                chips.push(chip(
                    i + 1,
                    Scope::Account(account.id.clone()),
                    account_face(&account.email, self.photos.get(&account.id), 18.),
                    short(&account.email, 32),
                ));
            }
            div().pb(dp(12.)).child(self.account_pill_row(
                t,
                "finder-scopes",
                &self.finder_scope_scroll,
                16.,
                chips,
                cx,
            ))
        });
        let hint = |keys: &[&str], label: &str| panel_hint(t, keys, label);
        div()
            .id("finder-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(dp(PANEL_TOP))
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_finder(cx)),
            )
            .child(
                panel(t)
                    .id("finder")
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(12.))
                            .pl(dp(20.))
                            .pr(dp(16.))
                            .py(dp(16.))
                            .child(icon("search", 18., t.text3))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .text_size(dp(17.))
                                    .child(self.finder.clone()),
                            )
                            .when(self.finder_coming.server, |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(dp(6.))
                                        .child(icon("reload", 13., t.violet).with_animation(
                                            "finder-busy",
                                            Animation::new(Duration::from_millis(900)).repeat(),
                                            |svg, delta| {
                                                svg.with_transformation(Transformation::rotate(
                                                    percentage(delta),
                                                ))
                                            },
                                        ))
                                        .child(meta(t!("search-searching"), t.text3)),
                                )
                            })
                            .child(self.anywhere_pill(t, cx))
                            // Something typed: ✕ empties the field, keeping it ready to type.
                            .when(!empty, |d| {
                                d.child(
                                    div()
                                        .id("finder-clear")
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .size(dp(24.))
                                        .rounded(dp(6.))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(hover))
                                        .tooltip(tip(t.dark, t!("search-clear"), ""))
                                        .child(icon("x", 15., t.text3))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.finder.update(cx, |input, cx| {
                                                input.set(String::new(), 0, cx)
                                            });
                                            this.finder_changed(cx);
                                            this.pending_focus =
                                                Some(this.finder.read(cx).focus_handle(cx));
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .children(scope_row)
                    // The line under the accounts; while the server search runs, the loading
                    // line the list and the reader have glides along it.
                    .child(div().flex_none().h(dp(1.)).bg(t.border))
                    .child(self.finder_line.view(t, "finder-loading"))
                    .child(
                        div()
                            .id("finder-rows")
                            .flex()
                            .flex_col()
                            .max_h(dp(420.))
                            .overflow_y_scroll()
                            .track_scroll(&self.finder_scroll)
                            .p(dp(FINDER_PAD))
                            .children(rows),
                    )
                    .child(
                        panel_footer(t)
                            .child(hint(&["↑", "↓"], &t!("search-hint-navigate")))
                            .child(hint(&["↵"], &t!("search-hint-open")))
                            .when(several, |d| {
                                d.child(hint(&["tab"], &t!("search-hint-account")))
                            })
                            .child(hint(
                                &[&crate::shortcuts::shown(ANYWHERE_KEY)],
                                &t!("search-trash-and-spam"),
                            ))
                            .child(hint(&["esc"], &t!("search-hint-close")))
                            .child(div().flex_1())
                            .child(panel_brand(t)),
                    ),
            )
    }

    /// Runs the typed query: against Gmail (its full search syntax works), or locally
    /// on the sample data.
    pub(super) fn run_search(&mut self, cx: &mut Context<Self>) {
        let query = self.search.read(cx).text().trim().to_string();
        if query.is_empty() {
            self.clear_search(cx);
            return;
        }
        if matches!(self.status, Status::SignedOut | Status::SigningIn) {
            return;
        }
        // The account shown is searched as its own mailbox; every account, or another one,
        // as every account's mailbox, whose rows carry their account.
        let scope = self.scope();
        let view = match &scope {
            Scope::Account(id) if *id == self.account_id => View::Search,
            _ if self.several_accounts() => View::every(View::Search),
            _ => View::Search,
        };
        self.search_scope = scope;
        self.finder_scope = None;
        self.remember_mailbox();
        self.picked.clear();
        // Results are never cached: every search is fetched fresh.
        for search in [View::Search, View::every(View::Search)] {
            self.cache.remove(&search);
            self.next_pages.remove(&search);
            self.all_next.remove(&search);
            self.more_failed.remove(&search);
        }
        self.query = sent_query(&query, self.search_anywhere);
        self.mailbox = view;
        self.back.clear();
        self.forward.clear();
        self.palette = false;
        self.unread_only = false;
        self.pending_focus = Some(self.focus.clone());
        if self.is_demo() {
            self.selected = self.visible().first().copied().unwrap_or(0);
        } else {
            self.mails.clear();
            self.done.clear();
            self.history.clear();
            self.history_groups.clear();
            self.selected = 0;
            // A result clicked in the search panel is listed (and opened) straight away, so
            // only the reading pane loads instead of the whole window.
            if let Some(mail) = self.search_opened.clone() {
                self.mails.push(mail);
                self.done.push(false);
            }
            self.fetch_inbox(cx);
        }
        cx.notify();
    }

    /// The search on screen as it was typed: without the `in:anywhere` the "Trash and Spam"
    /// switch adds to it (`sent_query`).
    pub(super) fn typed_query(&self) -> String {
        let suffix = format!(" {}", mail::ANYWHERE);
        match self.query.strip_suffix(&suffix) {
            Some(typed) if self.search_anywhere => typed.to_string(),
            _ => self.query.clone(),
        }
    }

    /// The search panel's "Trash and Spam" switch: on, the search looks there too.
    fn anywhere_pill(&self, t: &Theme, cx: &mut Context<Self>) -> Stateful<Div> {
        let face = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(18.))
            .child(icon("trash", 13., t.text2))
            .into_any_element();
        account_pill(
            t,
            "finder-anywhere",
            self.search_anywhere,
            face,
            t!("search-trash-and-spam"),
        )
        .tooltip(tip(t.dark, t!("search-trash-and-spam-tip"), ANYWHERE_KEY))
        .on_click(cx.listener(|this, _, _, cx| {
            this.toggle_anywhere(cx);
            this.pending_focus = Some(this.finder.read(cx).focus_handle(cx));
        }))
    }

    /// Turns the search panel's Trash and Spam switch on or off (a click, or Option-Tab
    /// in the panel's field), and searches again.
    pub(super) fn toggle_anywhere(&mut self, cx: &mut Context<Self>) {
        self.search_anywhere = !self.search_anywhere;
        // The mail in memory is looked through again, with or without them.
        self.finder_index = None;
        self.finder_changed(cx);
        cx.notify();
    }

    /// Empties the search field and goes back to the inbox (All inboxes, from a search of
    /// every account).
    pub(super) fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.search
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.query.clear();
        self.search_anywhere = false;
        self.pending_focus = Some(self.focus.clone());
        match self.mailbox {
            View::Search => self.select_mailbox(View::Inbox, cx),
            view if view.base() == View::Search => self.select_mailbox(View::ALL_INBOXES, cx),
            _ => {}
        }
        cx.notify();
    }
}

/// Scrolls a list just enough to show row `child` with the list's own `pad` of space around
/// it, as the first row has before any scrolling: the first row goes back to the very top,
/// and the last stops with that space under it (GPUI's `scroll_to_item` puts a row flush
/// against the edge, leaving the padding out of view). The search panel and the command
/// palette both scroll this way.
pub(super) fn reveal_row(scroll: &gpui::ScrollHandle, child: usize, pad: f32) {
    let offset = scroll.offset();
    if child == 0 {
        scroll.set_offset(gpui::point(offset.x, px(0.)));
        return;
    }
    let view = scroll.bounds();
    let (Some(first), Some(row)) = (scroll.bounds_for_item(0), scroll.bounds_for_item(child))
    else {
        scroll.scroll_to_item(child);
        return;
    };
    // Where the row sits in the list, not on screen: both bounds come from the same layout,
    // so this holds however far the list has been scrolled since (several key presses can
    // land before it is drawn again). The first row starts after the padding.
    let pad = to_screen(pad);
    let top = row.top() - first.top() + pad;
    let bottom = top + row.size.height;
    let (shown_top, shown_bottom) = (-offset.y, -offset.y + view.size.height);
    let y = if top - pad < shown_top {
        -(top - pad)
    } else if bottom + pad > shown_bottom {
        -(bottom + pad - view.size.height)
    } else {
        return;
    };
    // Never past the ends: 0 at the top, the last row and its space at the bottom.
    let most = -scroll.max_offset().y;
    scroll.set_offset(gpui::point(offset.x, y.clamp(most, px(0.))));
}

/// How far below the window's top the search panel and the command palette open.
pub(super) const PANEL_TOP: f32 = 140.;

/// The search panel's and the command palette's card: the same size, place and look, so the
/// two read as one kind of thing.
pub(super) fn panel(t: &Theme) -> gpui::Div {
    div()
        .w(dp(FINDER_WIDTH))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(dp(18.))
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        .shadow(vec![
            shadow(c(crate::theme::primary().0, 0.22), 0., 120., 10.),
            shadow(c(0x000000, if t.dark { 0.6 } else { 0.2 }), 30., 80., -10.),
        ])
}

/// A key hint in a panel's footer: its keys, then what they do.
pub(super) fn panel_hint(t: &Theme, keys: &[&str], label: &str) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(5.))
        .children(keys.iter().map(|k| kbd(t, k)))
        .child(meta(label.to_string(), t.text3))
}

/// A panel's footer: its key hints, then the app's icon and name at the right.
pub(super) fn panel_footer(t: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(16.))
        .px(dp(20.))
        .py(dp(12.))
        .border_t_1()
        .border_color(t.border)
        .bg(t.hover)
        // Its own background: rounded with the panel, whose clip is square (17pt, the
        // panel's 18 inside its border).
        .rounded_b(dp(17.))
}

/// The app's icon beside its name, in the theme's appearance, at the right of a footer.
pub(super) fn panel_brand(t: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(dp(6.))
        .child(
            gpui::img(if t.dark {
                SMALL_ICON_DARK.clone()
            } else {
                SMALL_ICON.clone()
            })
            .flex_none()
            .size(dp(18.))
            // Centred on the wordmark's capitals, not its line box: the serif sits low in
            // its line.
            .mb(dp(1.5)),
        )
        .child(serif("Nimbra", 18., t.text2))
}

/// What a thread's related mail is found by (Outlook's Find Related).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Related {
    /// Mail the other person sent.
    From,
    /// Everything exchanged with them, both ways (`with:`).
    With,
    /// Mail whose subject has the same words, Re: and Fwd: aside.
    Subject,
}

/// The person a thread's related mail is about: whoever sent its newest message, or when
/// that was the user (`own`, their addresses), the first other person it went to.
pub(super) fn related_person<'a>(row: &'a listing::Row, own: &[String]) -> Option<&'a str> {
    let mine = |address: &str| own.iter().any(|o| o.eq_ignore_ascii_case(address));
    let sender = row.sender_address.trim();
    if !sender.is_empty() && !mine(sender) {
        return Some(sender);
    }
    row.header
        .to
        .iter()
        .chain(&row.header.cc)
        .map(|person| person.address.trim())
        .find(|address| !address.is_empty() && !mine(address))
}

/// The longest address a Find Related item shows whole, in characters.
const SHOWN_ADDRESS: usize = 32;

/// `address` as a menu item shows it: whole up to `SHOWN_ADDRESS` characters, else cut
/// with "…", from the end of the name before "@" so the domain stays (and from the end of
/// a domain that is too long by itself). The search always takes the whole address.
pub(super) fn shown_address(address: &str) -> String {
    let chars = address.chars().count();
    if chars <= SHOWN_ADDRESS {
        return address.to_string();
    }
    let cut =
        |text: &str, keep: usize| -> String { text.chars().take(keep).collect::<String>() + "…" };
    match address.rsplit_once('@') {
        Some((name, domain)) if domain.chars().count() + 4 < SHOWN_ADDRESS => {
            // At least a few characters of the name, then "…@" and the domain.
            let keep = SHOWN_ADDRESS - 2 - domain.chars().count();
            format!("{}@{domain}", cut(name, keep))
        }
        _ => cut(address, SHOWN_ADDRESS - 1),
    }
}

/// The search for `related` (see `Related`), or `None` when the thread has no one else or
/// no subject to go by.
pub(super) fn related_query(
    related: Related,
    row: &listing::Row,
    own: &[String],
) -> Option<String> {
    match related {
        Related::From => related_person(row, own).map(|address| format!("from:{address}")),
        Related::With => related_person(row, own).map(|address| format!("with:{address}")),
        Related::Subject => {
            // Each word as a `subject:` of its own: every provider takes those (IMAP and
            // JMAP split a search at its spaces), and a reply's subject with words around
            // the original's is still found.
            let words: Vec<String> = topic(&row.subject)
                .split_whitespace()
                .map(|word| {
                    word.chars()
                        .filter(|c| *c != '"')
                        .collect::<String>()
                        .trim_matches(|c: char| !c.is_alphanumeric())
                        .to_string()
                })
                .filter(|word| !word.is_empty())
                .take(MAX_SUBJECT_WORDS)
                .collect();
            (!words.is_empty()).then(|| {
                words
                    .iter()
                    .map(|word| format!("subject:{word}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
        }
    }
}

/// The most words of a subject a subject search takes: enough to find the conversation,
/// short of a search providers refuse.
const MAX_SUBJECT_WORDS: usize = 8;

/// A subject without the reply and forward marks before it, in the languages mail
/// commonly has them ("Re:", "Fwd:", "AW:", "SV:", "RE[2]:", repeated).
pub(super) fn topic(subject: &str) -> &str {
    const MARKS: &[&str] = &[
        "re", "fw", "fwd", "aw", "wg", "sv", "vs", "vb", "tr", "rv", "antw", "odp", "res", "enc",
        "ynt", "ilt", "rif", "doorst",
    ];
    let mut rest = subject.trim();
    loop {
        let Some((head, tail)) = rest.split_once(':') else {
            return rest;
        };
        // "RE[2]" and "Re(3)" count, as some clients number replies.
        let mark = head
            .trim()
            .trim_end_matches(|c: char| c.is_ascii_digit() || "[]()".contains(c))
            .to_ascii_lowercase();
        if !MARKS.contains(&mark.as_str()) {
            return rest;
        }
        rest = tail.trim_start();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row_from(sender: &str, to: &[&str], subject: &str) -> listing::Row {
        let mut row = listing::Row {
            sender_address: sender.to_string(),
            subject: subject.to_string(),
            ..Default::default()
        };
        row.header.to = to
            .iter()
            .map(|address| mail::Person {
                name: String::new(),
                address: address.to_string(),
            })
            .collect();
        row
    }

    #[test]
    fn related_mail_is_found_by_the_sender() {
        let row = row_from("ana@example.com", &["me@example.com"], "Lunch");
        let own = ["me@example.com".to_string()];
        assert_eq!(
            related_query(Related::From, &row, &own).as_deref(),
            Some("from:ana@example.com")
        );
        assert_eq!(
            related_query(Related::With, &row, &own).as_deref(),
            Some("with:ana@example.com")
        );
    }

    #[test]
    fn a_thread_the_user_wrote_last_is_about_whom_it_went_to() {
        let row = row_from(
            "Me@Example.com",
            &["me@example.com", "bo@example.com"],
            "Hi",
        );
        let own = ["me@example.com".to_string()];
        assert_eq!(related_person(&row, &own), Some("bo@example.com"));
        let alone = row_from("me@example.com", &["me@example.com"], "Note to self");
        assert_eq!(related_query(Related::From, &alone, &own), None);
    }

    #[test]
    fn a_long_address_is_cut_in_its_name_and_keeps_its_domain() {
        assert_eq!(shown_address("ana@example.com"), "ana@example.com");
        let long = "notifications+very-long-tracking-tag@github.com";
        let shown = shown_address(long);
        assert_eq!(shown, "notifications+very-l…@github.com");
        assert_eq!(shown.chars().count(), SHOWN_ADDRESS);
        let domain = "a@mail.an-extraordinarily-long-company-domain.example";
        assert_eq!(shown_address(domain).chars().count(), SHOWN_ADDRESS);
        assert!(shown_address(domain).ends_with('…'));
    }

    #[test]
    fn sample_mail_is_found_by_subject_words() {
        let mail = crate::data::inbox()
            .into_iter()
            .find(|m| m.subject.contains("launch"))
            .unwrap();
        let query = related_query(Related::Subject, &mail.row, &[]).unwrap();
        assert!(sample_found(&mail, &query));
        assert!(!sample_found(&mail, "subject:nowhere"));
    }

    #[test]
    fn a_subject_search_leaves_out_reply_marks_and_takes_each_word() {
        let row = row_from(
            "ana@example.com",
            &[],
            "RE: Fwd: AW: Q4 launch plan, \"final\"",
        );
        assert_eq!(
            related_query(Related::Subject, &row, &[]).as_deref(),
            Some("subject:Q4 subject:launch subject:plan subject:final")
        );
        assert_eq!(topic("Re[2]: Plan: Q3/Q4"), "Plan: Q3/Q4");
        assert_eq!(topic("Meeting: Tuesday"), "Meeting: Tuesday");
        assert_eq!(
            related_query(Related::Subject, &row_from("", &[], "Re: "), &[]),
            None
        );
    }

    #[test]
    fn a_person_picked_is_searched_for_mail_from_to_or_copied_to_them() {
        assert_eq!(person_query("ana@example.com"), "with:ana@example.com");
        assert_eq!(person_query("not an address"), "not an address");
    }

    #[test]
    fn people_are_offered_for_plain_words_only() {
        assert!(offers_people("ana"));
        assert!(offers_people("ana petrović"));
        assert!(!offers_people("  "));
        assert!(!offers_people("from:ana"));
        assert!(!offers_people("ana has:attachment"));
    }

    #[test]
    fn sample_mail_is_found_with_a_person_from_to_or_cc() {
        let inbox = crate::data::inbox();
        let found = |query: &str| {
            inbox
                .iter()
                .filter(|m| sample_found(m, query))
                .map(|m| m.subject.as_str())
                .collect::<Vec<_>>()
        };
        let launch = inbox[0].subject.as_str();
        // From, To and Cc of the same thread, in any case.
        for query in [
            "with:mira@northwind.studio",
            "with:jonah@northwind.studio",
            "WITH:Launch@Northwind.Studio",
        ] {
            assert!(found(query).contains(&launch), "{query}");
        }
        assert!(found("with:nobody@example.com").is_empty());
        // With other words, both must match.
        assert_eq!(found("with:mira@northwind.studio Q4"), [launch]);
        assert!(found("with:mira@northwind.studio payout").is_empty());
        // A plain word is still text.
        assert_eq!(found("q4 launch"), [launch]);
    }

    #[test]
    fn people_put_in_keep_the_row_picked() {
        let (before, after) = (["a", "b"], ["n", "a", "b"]);
        // All results and the people stay as they were.
        assert_eq!(selection_with_people(0, 3, &before, &after), 0);
        assert_eq!(selection_with_people(2, 3, &before, &after), 2);
        // A conversation picked stays on it as others go in above it.
        assert_eq!(selection_with_people(4, 3, &before, &after), 5);
        // With no people, as before: the first conversation once they come.
        assert_eq!(selection_with_people(0, 0, &[] as &[&str], &after), 1);
    }

    #[test]
    fn the_highlighted_row_is_found_past_the_people() {
        // No people: All results, then the Conversations title and the results.
        assert_eq!(finder_child(0, 0), 0);
        assert_eq!(finder_child(1, 0), 0);
        assert_eq!(finder_child(2, 0), 3);
        // Two people: their title, the people, then the Conversations title.
        assert_eq!(finder_child(1, 2), 0);
        assert_eq!(finder_child(2, 2), 3);
        assert_eq!(finder_child(3, 2), 4);
        assert_eq!(finder_child(4, 2), 6);
    }

    #[test]
    fn the_total_adds_the_accounts_and_is_exact_only_if_all_are() {
        let c = |results, exact| Some(mail::SearchCount { results, exact });
        assert_eq!(total_count(&[c(3, true), c(4, true)]), Some((7, true)));
        assert_eq!(total_count(&[c(3, true), c(40, false)]), Some((43, false)));
        assert_eq!(total_count(&[c(3, true), None]), None);
        assert_eq!(total_count(&[]), Some((0, true)));
    }

    #[test]
    fn results_wait_only_while_too_few_and_more_is_coming() {
        assert!(holds(0, true));
        assert!(holds(FINDER_FILL - 1, true));
        assert!(!holds(FINDER_FILL, true));
        // Everything is in (or nothing was ever coming): shown, however few.
        assert!(!holds(0, false));
        assert!(!holds(1, false));
        let coming = |local, kept, server| Coming {
            local,
            kept,
            server,
        };
        assert!(!coming(false, false, false).any());
        assert!(coming(false, true, false).any());
        assert!(coming(true, false, false).any());
        assert!(coming(false, false, true).any());
    }

    #[test]
    fn results_go_in_by_date_once_each_and_the_highlight_follows_its_result() {
        // (key, date)
        let mut list = vec![("a", 30), ("b", 20), ("c", 10)];
        let before: Vec<&str> = list.iter().map(|r| r.0).collect();
        add_new(
            &mut list,
            vec![("y", 25), ("b", 20), ("x", 40), ("z", 5), ("y", 25)],
            |r| r.0,
            |r| r.1,
            5,
        );
        let after: Vec<&str> = list.iter().map(|r| r.0).collect();
        // Newest first, b and y once, z (the oldest) past the cap.
        assert_eq!(after, ["x", "a", "y", "b", "c"]);
        // b was highlighted (row 2): it still is, at row 4.
        assert_eq!(selection_after(2, &before, &after), 4);
        // "All results" stays highlighted once there are results.
        assert_eq!(selection_after(0, &before, &after), 0);
        // "See all", after the last result, stays the last row.
        assert_eq!(selection_after(4, &before, &after), 6);
        // The first results to come are highlighted.
        assert_eq!(selection_after(0, &[], &after), 1);
        assert_eq!(selection_after(0, &[], &[] as &[&str]), 0);
        // A highlighted result pushed past the cap: the highlight goes to the last one.
        assert_eq!(selection_after(3, &before, &["x", "y"]), 2);
    }

    #[test]
    fn held_results_keep_their_see_all_row_as_it_was() {
        let held = Held {
            pending: Vec::new(),
            see_all: Some(see_all_label("verc", Some((37, true)))),
        };
        // Typing on to "vercel" while held: the row still says what it said.
        assert_eq!(
            see_all_words(Some(&held), false, 0, "vercel", None).as_deref(),
            Some("See all 37 results for “verc”")
        );
        let none = Held {
            pending: Vec::new(),
            see_all: None,
        };
        assert_eq!(
            see_all_words(Some(&none), true, FINDER_HITS, "vercel", None),
            None
        );
        // Not held: this search's own row, when it has more than it shows.
        assert_eq!(see_all_words(None, false, 3, "vercel", None), None);
        assert_eq!(
            see_all_words(None, true, 3, "vercel", Some((4120, false))).as_deref(),
            Some("See all about 4,120 results for “vercel”")
        );
        assert_eq!(
            see_all_words(None, false, FINDER_HITS, "vercel", None).as_deref(),
            Some("See all results for “vercel”")
        );
    }

    #[test]
    fn the_last_row_says_how_many_and_whether_it_is_an_estimate() {
        assert_eq!(
            see_all_label("vercel", None),
            "See all results for “vercel”"
        );
        assert_eq!(
            see_all_label("vercel", Some((37, true))),
            "See all 37 results for “vercel”"
        );
        assert_eq!(
            see_all_label("vercel", Some((4120, false))),
            "See all about 4,120 results for “vercel”"
        );
    }

    fn entry(text: &str, timestamp_ms: i64) -> Searchable {
        Searchable {
            text: text.to_lowercase(),
            addresses: String::from(" "),
            view: None,
            row: 0,
            identity: String::new(),
            timestamp_ms,
        }
    }

    #[test]
    fn only_the_new_rows_above_a_row_are_counted_as_put_in_above_it() {
        let before = ["a", "b", "c"];
        let after = ["n", "a", "m", "b", "c", "z"];
        // b, held, is row 3 now: n and m went in above it, z below.
        assert_eq!(inserted_above(&before, &after, 3), [0, 2]);
        assert!(inserted_above(&before, &after, 1).len() == 1);
        assert!(inserted_above(&before, &before, 2).is_empty());
    }

    #[test]
    fn the_accounts_answers_are_merged_newest_first_leaving_out_the_failed() {
        let summary = |id: &str, timestamp_ms: i64| mail::Summary {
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
        };
        let mails = found_mails(vec![
            (
                Some("one".into()),
                Ok((vec![summary("a", 10), summary("b", 30)], None)),
            ),
            (Some("two".into()), Err(anyhow::anyhow!("offline"))),
            (None, Ok((vec![summary("c", 20)], None))),
        ]);
        let ids: Vec<_> = mails.iter().map(|m| m.id.clone().unwrap()).collect();
        assert_eq!(ids, ["b", "c", "a"]);
        assert_eq!(mails[0].account.as_deref(), Some("one"));
        assert_eq!(mails[1].account, None);
    }

    #[test]
    fn a_query_keeps_its_words_lowercased_and_leaves_operators_to_gmail() {
        assert_eq!(Terms::of("  Mira  from:ana DECK ").words, ["mira", "deck"]);
        assert!(Terms::of("is:unread").is_empty());
        let terms = Terms::of("WITH:\"Ana@Example.com\" deck with:bo@example.com");
        assert_eq!(terms.words, ["deck"]);
        assert_eq!(terms.with, ["ana@example.com", "bo@example.com"]);
    }

    #[test]
    fn a_with_word_finds_the_threads_its_address_was_in_as_a_whole_address() {
        let with = |text: &str, addresses: &str, timestamp_ms: i64| Searchable {
            addresses: format!(" {addresses} "),
            ..entry(text, timestamp_ms)
        };
        let index = [
            with("Q4 deck", "me@example.com kristina@riangle.com", 10),
            with("Lunch", "kristina@riangle.com", 30),
            with("Deck again", "ana@kristina@riangle.com", 40),
            with("Deck", "nina@riangle.com", 20),
        ];
        let find = |query: &str| matching(&index, &Terms::of(query), 8);
        assert_eq!(find("with:kristina@riangle.com"), [1, 0]);
        assert_eq!(find("with:Kristina@Riangle.com deck"), [0]);
        assert!(find("with:riangle.com").is_empty());
    }

    #[test]
    fn a_mail_s_addresses_are_every_header_s_from_to_and_cc() {
        let mut mail = crate::data::inbox().remove(0);
        mail.header.cc = vec![nimbra_core::mail::Person {
            name: "Cy".into(),
            address: "Cy@Example.com".into(),
        }];
        let addresses = search_addresses(&mail);
        assert!(addresses.contains(" cy@example.com "));
        assert!(addresses.starts_with(' ') && addresses.ends_with(' '));
        let entry = Searchable {
            addresses,
            ..entry(&search_text(&mail), 1)
        };
        assert_eq!(
            matching(&[entry], &Terms::of("with:cy@example.com"), 8),
            [0]
        );
    }

    #[test]
    fn every_word_must_match_and_the_newest_come_first_up_to_the_limit() {
        let index = [
            entry("Mira Q4 launch plan deck", 10),
            entry("Stripe payout", 30),
            entry("mira deck review", 20),
            entry("deck only", 40),
        ];
        let terms = Terms::of("DECK mira");
        assert_eq!(matching(&index, &terms, 8), [2, 0]);
        assert_eq!(matching(&index, &Terms::of("deck"), 2), [3, 2]);
        assert!(matching(&index, &Terms::of("nothing"), 8).is_empty());
    }

    #[test]
    fn a_word_is_found_where_a_word_starts_never_inside_one() {
        let index = [
            entry("linux/x11: menus open on the wrong monitor", 10),
            entry("bump x11rb to 0.13", 20),
            entry("libx11 and wayland-client in the release", 30),
            entry("x11 at the start", 40),
        ];
        let find = |query: &str| matching(&index, &Terms::of(query), 8);
        assert_eq!(find("x11"), [3, 1, 0]);
        assert_eq!(find("X11 menus"), [0]);
        assert_eq!(find("client"), [2]);
        assert!(find("ayland").is_empty());
    }

    #[test]
    fn the_trash_and_spam_switch_adds_in_anywhere_once() {
        assert_eq!(sent_query("x11", false), "x11");
        assert_eq!(sent_query("x11", true), "x11 in:anywhere");
        assert_eq!(sent_query("x11 IN:anywhere", true), "x11 IN:anywhere");
    }

    #[test]
    fn trash_and_spam_are_left_out_of_the_search() {
        let mut mail = crate::data::inbox().remove(0);
        assert!(!hidden_from_search(View::Inbox, &mail));
        assert!(hidden_from_search(View::Trash, &mail));
        assert!(hidden_from_search(View::every(View::Spam), &mail));
        mail.labels = vec!["INBOX".into(), "TRASH".into()];
        assert!(hidden_from_search(View::Inbox, &mail));
    }

    #[test]
    fn a_mail_is_found_by_sender_address_subject_snippet_and_participants() {
        let mut mail = crate::data::inbox().remove(0);
        mail.header.from.address = "Someone@Example.org".into();
        let text = search_text(&mail);
        assert!(text.contains("someone@example.org"));
        assert!(text.contains(&mail.subject.to_lowercase()));
        assert_eq!(text, text.to_lowercase());
    }
}
