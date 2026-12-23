//! OpenPGP in the app, beside S/MIME (`certificates`): each account's own key (read from
//! the keychain once, off the main thread), the people's public keys Nimbra has (the
//! engine's key book), which standard new mail uses for an account that has both a
//! certificate and a key, and what the reader and the composer show of them.
//!
//! Nothing here shows for anyone without a key: an account without one keeps S/MIME's
//! behaviour exactly, and plain mail gets no new markings.

use std::collections::HashMap;

use gpui::{AnyElement, Context, SharedString, prelude::*};

use super::Nimbra;
use crate::a11y::Accessible;
use crate::openpgp::{self, Fingerprint, KeyInfo, KeyOrigin, KnownKey, Trust};
use crate::smime::{Protection, Scheme, Security};
use crate::theme::Theme;

/// The app's OpenPGP state.
#[derive(Default)]
pub(super) struct OpenPgp {
    /// Each account's own key on this device, by account id.
    keys: HashMap<String, KeyInfo>,
    /// People's public keys (`openpgp::book`), read off the main thread and again after
    /// each change.
    book: Vec<KnownKey>,
    /// Sample mail (`NIMBRA_DEMO`): nothing goes to the keychain or the book.
    sample: bool,
    /// Keys attached to messages (`reading::attachment_key`) being added, or added, this
    /// run: their Add key is gone.
    adding: std::collections::HashSet<(String, String)>,
}

impl OpenPgp {
    /// The sample account's key and a few people's, so Settings, the composer and the
    /// sample threads show OpenPGP the way a real account with a key would.
    pub(super) fn sample(account: &str) -> Self {
        let (key, book) = crate::data::sample_openpgp();
        Self {
            keys: HashMap::from([(account.to_string(), key)]),
            book,
            sample: true,
            adding: Default::default(),
        }
    }
}

impl Nimbra {
    /// What `read_openpgp` found, now shown.
    pub(super) fn openpgp_read(&mut self, (keys, book): Read) {
        self.openpgp.keys = keys;
        self.openpgp.book = book;
    }

    /// Reads the key book again, after it changed.
    pub(super) fn reload_openpgp_book(&mut self, cx: &mut Context<Self>) {
        if self.openpgp.sample {
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            let book = cx
                .background_executor()
                .spawn(async move { openpgp::book::list() })
                .await;
            this.update(cx, |this, cx| {
                this.openpgp.book = book;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Sample mail: nothing is written to the keychain or the book.
    pub(super) fn openpgp_is_sample(&self) -> bool {
        self.openpgp.sample
    }

    /// `account`'s OpenPGP key, when it has one on this device.
    pub(super) fn openpgp_key_of(&self, account: &str) -> Option<&KeyInfo> {
        self.openpgp.keys.get(account)
    }

    /// Whether any account has an OpenPGP key here, or the book has a key: then Settings
    /// lists people's keys.
    pub(super) fn uses_openpgp(&self) -> bool {
        !self.openpgp.keys.is_empty() || !self.openpgp.book.is_empty()
    }

    /// Whether a key is one of the accounts' own (its public half is in the book too).
    pub(super) fn is_own_key(&self, fingerprint: &Fingerprint) -> bool {
        self.openpgp
            .keys
            .values()
            .any(|key| key.fingerprint == *fingerprint)
    }

    /// People's public keys, as the book had them when last read.
    pub(super) fn openpgp_book(&self) -> &[KnownKey] {
        &self.openpgp.book
    }

    /// `account` has a new key (imported or made here).
    pub(super) fn openpgp_key_set(
        &mut self,
        account: String,
        key: KeyInfo,
        cx: &mut Context<Self>,
    ) {
        self.openpgp.keys.insert(account, key);
        // Its public half went in the book, as verified.
        self.reload_openpgp_book(cx);
        cx.notify();
    }

    /// Forgets `account`'s key (in the background: the keychain), and its defaults with it.
    pub(super) fn remove_openpgp_key(&mut self, account: &str, cx: &mut Context<Self>) {
        if !self.openpgp.sample {
            let gone = account.to_string();
            cx.background_executor()
                .spawn(async move { openpgp::remove(&gone) })
                .detach();
        }
        self.openpgp.keys.remove(account);
        // With one standard left, there is nothing to choose between.
        let forgot = self.settings.set_scheme_of(account, None);
        if self.settings.set_openpgp_of(account, Protection::default()) || forgot {
            self.save_settings(cx);
        }
        cx.notify();
    }

    /// The account was removed: the engine forgot its key (and its choice) with it.
    pub(super) fn forget_openpgp_of(&mut self, account: &str) {
        self.openpgp.keys.remove(account);
    }

    /// The standard new mail from `account` is signed and encrypted with: the only one it
    /// has, or, with both, the one picked in Settings (`Settings::scheme_of`), else the one
    /// whose defaults ask for something (OpenPGP's first), as the engine's `protection_of`
    /// decides, else S/MIME (which an account that had a certificate used before). `None`
    /// with neither.
    pub(super) fn scheme_for(&self, account: &str) -> Option<Scheme> {
        let pgp = self.openpgp_key_of(account).is_some();
        let smime = self.certificate_of(account).is_some();
        match (pgp, smime) {
            (false, false) => None,
            (true, false) => Some(Scheme::OpenPgp),
            (false, true) => Some(Scheme::Smime),
            (true, true) => Some(self.settings.scheme_of(account).unwrap_or(
                if self.settings.openpgp_of(account).any() {
                    Scheme::OpenPgp
                } else {
                    Scheme::Smime
                },
            )),
        }
    }

    /// Whether `account` can sign and decrypt with `scheme` on this device.
    pub(super) fn has_scheme(&self, account: &str, scheme: Scheme) -> bool {
        match scheme {
            Scheme::Smime => self.certificate_of(account).is_some(),
            Scheme::OpenPgp => self.openpgp_key_of(account).is_some(),
        }
    }

    /// What new mail from `account` asks for by default, in its standard (`scheme_for`).
    pub(super) fn default_protection(&self, account: &str) -> Protection {
        match self.scheme_for(account) {
            Some(Scheme::OpenPgp) => self.settings.openpgp_of(account),
            Some(Scheme::Smime) => self.settings.smime_of(account),
            None => Protection::default(),
        }
    }

    /// Picks the standard new mail from `account` uses, when it has both: its defaults
    /// (Sign, Encrypt) move with it, so it asks for the same in the other one.
    pub(super) fn pick_scheme(&mut self, account: &str, scheme: Scheme, cx: &mut Context<Self>) {
        let asked = self.default_protection(account);
        let picked = self.settings.set_scheme_of(account, Some(scheme));
        let moved = Protection { scheme, ..asked };
        let (to, from) = match scheme {
            Scheme::OpenPgp => (
                self.settings.set_openpgp_of(account, moved),
                self.settings.set_smime_of(account, Protection::default()),
            ),
            Scheme::Smime => (
                self.settings.set_smime_of(account, moved),
                self.settings.set_openpgp_of(account, Protection::default()),
            ),
        };
        if picked || to || from {
            self.save_settings(cx);
        }
        cx.notify();
    }

    /// The book's entry for the key that signed a message (`Certificate::fingerprint`,
    /// grouped hex as the engine writes it).
    pub(super) fn known_signer(&self, fingerprint: &str) -> Option<&KnownKey> {
        let fingerprint = Fingerprint::from_hex(fingerprint)?;
        self.openpgp
            .book
            .iter()
            .find(|known| known.info.fingerprint == fingerprint)
    }

    /// For a key the book marks `Changed`: the key it had before for the same address, the
    /// one the user verified or wrote to.
    pub(super) fn key_before<'a>(&'a self, changed: &KnownKey) -> Option<&'a KnownKey> {
        self.openpgp.book.iter().find(|known| {
            known.info.fingerprint != changed.info.fingerprint
                && known.trust != Trust::Changed
                && changed.info.addresses.iter().any(|a| known.info.is_for(a))
        })
    }

    /// The user compared a key's fingerprint with its owner's.
    pub(super) fn mark_key_verified(&mut self, fingerprint: Fingerprint, cx: &mut Context<Self>) {
        if self.openpgp.sample {
            if let Some(known) = self
                .openpgp
                .book
                .iter_mut()
                .find(|known| known.info.fingerprint == fingerprint)
            {
                known.trust = Trust::Verified;
            }
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { openpgp::book::mark_verified(&fingerprint) })
                .await
                // The list read again shows whether it took.
                .ok();
            this.update(cx, |this, cx| this.reload_openpgp_book(cx))
                .ok();
        })
        .detach();
    }

    /// Takes a key out of the book.
    pub(super) fn remove_known_key(&mut self, fingerprint: Fingerprint, cx: &mut Context<Self>) {
        self.openpgp
            .book
            .retain(|known| known.info.fingerprint != fingerprint);
        cx.notify();
        if self.openpgp.sample {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move { openpgp::book::remove(&fingerprint) })
                .await;
            this.update(cx, |this, cx| this.reload_openpgp_book(cx))
                .ok();
        })
        .detach();
    }

    /// Adds the public keys in `bytes` (a file, an attachment, a lookup's answer) to the
    /// book, from `origin`, off the main thread; `done` gets what was added, or why not.
    pub(super) fn add_public_keys(
        &mut self,
        bytes: Vec<u8>,
        origin: KeyOrigin,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Result<Vec<KeyInfo>, openpgp::ImportError>, &mut Context<Self>)
        + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            let added = cx
                .background_executor()
                .spawn(async move { openpgp::book::add(&bytes, origin) })
                .await;
            this.update(cx, |this, cx| {
                this.reload_openpgp_book(cx);
                done(this, added, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Sample mail: a key "added" from a sample message goes in the sample book.
    pub(super) fn add_sample_key(&mut self, address: &str, cx: &mut Context<Self>) -> bool {
        let Some(known) = crate::data::sample_attached_key(address) else {
            return false;
        };
        if !self
            .openpgp
            .book
            .iter()
            .any(|k| k.info.fingerprint == known.info.fingerprint)
        {
            self.openpgp.book.push(known);
        }
        cx.notify();
        true
    }

    /// The warning under a message signed with a key the book marks `Changed`: a calm
    /// note with the key before and the one now, to compare with the sender.
    pub(super) fn changed_key_note(
        &self,
        t: &Theme,
        security: &Security,
        index: usize,
    ) -> Option<AnyElement> {
        if security.scheme != Scheme::OpenPgp {
            return None;
        }
        let signer = security.signature.as_ref()?.signer.as_ref()?;
        let known = self.known_signer(&signer.fingerprint)?;
        if known.trust != Trust::Changed {
            return None;
        }
        let address = known
            .info
            .addresses
            .first()
            .cloned()
            .unwrap_or_else(|| signer.name.clone());
        let said = changed_words(&address, self.key_before(known), known);
        Some(
            gpui::div()
                .id(("openpgp-changed", index))
                .role(gpui::Role::Note)
                .aria_label(said.clone())
                .child(crate::ui::warning_callout(t, &said, None))
                .into_any_element(),
        )
    }
}

impl Nimbra {
    /// Under a message with an OpenPGP key attached (`application/pgp-keys`): a note
    /// saying so, with Add key, which puts it in the book (`KeyOrigin::Attached`), so mail
    /// to its owner can be encrypted. Only for an account with a key, as nothing else of
    /// OpenPGP shows before one.
    pub(super) fn attached_key_note(
        &self,
        t: &Theme,
        mail: &crate::data::Mail,
        header: &crate::data::Header,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let account = mail.account.clone();
        self.openpgp_key_of(account.as_deref().unwrap_or(&self.account_id))?;
        let att = header
            .attachments
            .iter()
            .find(|att| is_key_file(&att.mime))?
            .clone();
        if self
            .openpgp
            .adding
            .contains(&super::reading::attachment_key(&att))
        {
            return None;
        }
        use crate::ui::{ButtonKind, button};
        let said = t!("reading-openpgp-attached-key");
        let label = t!("reading-openpgp-add-key");
        let from = header.from.address.clone();
        let add = button(t, ButtonKind::Secondary, &label, None)
            .id(("openpgp-add-key", index))
            .a11y_button(label.clone())
            .aria_description(said.clone())
            .on_click(cx.listener(move |this, _, window, cx| {
                let shown_in = super::reading::message_window_of(window);
                this.add_attached_key(att.clone(), account.clone(), &from, shown_in, cx);
            }));
        Some(
            gpui::div()
                .id(("openpgp-attached", index))
                .role(gpui::Role::Note)
                .aria_label(said.clone())
                .child(crate::ui::callout(
                    t,
                    t.violet,
                    said,
                    Some(
                        gpui::div()
                            .pt(crate::ui::dp(8.))
                            .child(add)
                            .into_any_element(),
                    ),
                ))
                .into_any_element(),
        )
    }

    /// Add key: downloads the attached key and adds it to the book; what happened is said
    /// where it was asked (`shown_in`).
    fn add_attached_key(
        &mut self,
        att: crate::mail::Attachment,
        account: Option<String>,
        from: &str,
        shown_in: Option<gpui::AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        let key = super::reading::attachment_key(&att);
        if self.openpgp.sample {
            if self.add_sample_key(from, cx) {
                self.openpgp.adding.insert(key);
                self.say_in(shown_in, t!("reading-openpgp-key-added", address = from));
            }
            return;
        }
        let Some(client) = self.client_for(account.as_deref()) else {
            self.say_in(shown_in, t!("reading-attachments-need-account"));
            cx.notify();
            return;
        };
        if !self.openpgp.adding.insert(key.clone()) {
            return;
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            let added = cx
                .background_executor()
                .spawn(async move {
                    let bytes = super::reading::download_attachment(&*client, &att)?;
                    if bytes.len() > openpgp::MAX_KEY_BYTES {
                        anyhow::bail!("{}", openpgp::ImportError::Unreadable);
                    }
                    openpgp::autocrypt::add_attached(&bytes).map_err(anyhow::Error::new)
                })
                .await;
            this.update(cx, |this, cx| {
                match added {
                    Ok(keys) => {
                        let address = keys
                            .iter()
                            .flat_map(|k| k.addresses.first())
                            .next()
                            .cloned()
                            .unwrap_or_default();
                        this.say_in(shown_in, t!("reading-openpgp-key-added", address = address));
                        this.reload_openpgp_book(cx);
                    }
                    Err(_) => {
                        // Offered again: the next try may work (the network).
                        this.openpgp.adding.remove(&key);
                        this.say_failure_in(shown_in, t!("reading-openpgp-key-not-added"));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// Each account's own key, and people's keys.
pub(super) type Read = (HashMap<String, KeyInfo>, Vec<KnownKey>);

/// Reads every account's OpenPGP key from the keychain and, once one has a key, the key
/// book: an app where no account has a key never opens the book. Blocking (keychain,
/// disk): `load_certificates` runs it in the background with S/MIME's.
pub(super) fn read_openpgp(accounts: &[String]) -> Read {
    let keys: HashMap<String, KeyInfo> = accounts
        .iter()
        .filter_map(|id| Some((id.clone(), openpgp::info(id).ok()??)))
        .collect();
    let book = if keys.is_empty() {
        Vec::new()
    } else {
        openpgp::book::list()
    };
    (keys, book)
}

/// "The key for … changed", with the key before (when the book still has it) and now.
pub(super) fn changed_words(
    address: &str,
    before: Option<&KnownKey>,
    now: &KnownKey,
) -> SharedString {
    let mut said = t!("reading-openpgp-changed", address = address).to_string();
    if let Some(before) = before {
        said.push('\n');
        said.push_str(&t!(
            "reading-openpgp-changed-before",
            fingerprint = before.info.fingerprint.to_string()
        ));
    }
    said.push('\n');
    said.push_str(&t!(
        "reading-openpgp-changed-now",
        fingerprint = now.info.fingerprint.to_string()
    ));
    said.into()
}

/// The file "Attach my public key" adds: named after the key, as other mail apps name it.
pub(super) fn public_key_file(key: &KeyInfo, armored: String) -> crate::mail::OutgoingFile {
    crate::mail::OutgoingFile {
        name: public_key_file_name(key),
        mime: "application/pgp-keys".into(),
        bytes: armored.into_bytes(),
    }
}

/// `OpenPGP_0x` and the key's last 16 hex digits (its long key id), `.asc`.
pub(super) fn public_key_file_name(key: &KeyInfo) -> String {
    let hex = key.fingerprint.hex();
    let id = &hex[hex.len().saturating_sub(16)..];
    format!("OpenPGP_0x{id}.asc")
}

/// Whether an attachment is an OpenPGP public key someone sent (`application/pgp-keys`).
pub(super) fn is_key_file(mime: &str) -> bool {
    mime.eq_ignore_ascii_case("application/pgp-keys")
}

/// The recipients a message can't be encrypted to yet, as the composer's error names them,
/// and how far finding their keys has gone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct WantedKeys {
    pub(super) addresses: Vec<String>,
    pub(super) looking: bool,
    /// Their own domains were asked (WKD) and had none: the key server is offered next.
    pub(super) asked_domains: bool,
}

impl Nimbra {
    /// Why an OpenPGP message can't go as it asks: no key for its account here, or
    /// recipients without one (named, with Find key under them). Blocking (disk; small).
    pub(super) fn openpgp_problem(
        &mut self,
        account: &str,
        outgoing: &crate::mail::Outgoing,
    ) -> Option<SharedString> {
        if self.openpgp_key_of(account).is_none() {
            return Some(t!("compose-openpgp-no-key"));
        }
        if !outgoing.protection.encrypt {
            return None;
        }
        let (to, cc, bcc) = outgoing.recipients().ok()?;
        let recipients: Vec<String> = to.into_iter().chain(cc).chain(bcc).collect();
        let missing = if self.openpgp.sample {
            crate::data::sample_missing_keys(&recipients, &self.openpgp.book)
        } else {
            openpgp::missing_keys(&recipients)
        };
        if missing.is_empty() {
            return None;
        }
        let said = missing_words(&missing);
        if let Some(composer) = &mut self.compose {
            composer.missing_keys = WantedKeys {
                addresses: missing,
                ..Default::default()
            };
        }
        Some(said)
    }

    /// The buttons under the composer's error when recipients have no OpenPGP key: Find
    /// key (their own domain), then, only if that found none, keys.openpgp.org.
    pub(super) fn missing_keys_buttons(
        &self,
        t: &Theme,
        wanted: &WantedKeys,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if wanted.addresses.is_empty() {
            return None;
        }
        use crate::ui::{ButtonKind, button};
        let count = wanted.addresses.len();
        let (id, label): (&'static str, SharedString) = if wanted.looking {
            (
                "compose-find-keys",
                t!("compose-openpgp-finding", count = count),
            )
        } else if wanted.asked_domains {
            (
                "compose-search-keyserver",
                t!("compose-openpgp-search-server"),
            )
        } else {
            (
                "compose-find-keys",
                t!("compose-openpgp-find", count = count),
            )
        };
        let looking = wanted.looking;
        let on_server = wanted.asked_domains;
        Some(
            gpui::div()
                .flex()
                .gap(crate::ui::dp(8.))
                .pt(crate::ui::dp(8.))
                .child(
                    button(t, ButtonKind::Secondary, &label, None)
                        .id(id)
                        .a11y_button(label.clone())
                        .when(looking, |b| b.opacity(0.6))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !looking {
                                this.find_keys(on_server, cx);
                            }
                        })),
                )
                .into_any_element(),
        )
    }

    /// Looks for the missing recipients' keys: on their own domains (WKD), or, when
    /// `on_server`, on keys.openpgp.org (only ever when asked: it learns whom the user is
    /// writing to). Keys found go in the book; the error then names who is still missing,
    /// or goes.
    pub(super) fn find_keys(&mut self, on_server: bool, cx: &mut Context<Self>) {
        let sample = self.openpgp.sample;
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        let Some(composer) = &mut self.compose else {
            return;
        };
        let addresses = composer.missing_keys.addresses.clone();
        if addresses.is_empty() {
            return;
        }
        composer.missing_keys.looking = true;
        let serial = composer.serial;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let mut missing = Vec::new();
                    let mut failed = None;
                    for address in addresses {
                        let found = if sample {
                            Ok(None)
                        } else if on_server {
                            openpgp::wkd::search_keyserver(&address)
                        } else {
                            openpgp::wkd::discover(&account, &address)
                        };
                        match found {
                            Ok(Some(_)) => {}
                            Ok(None) => missing.push(address),
                            Err(error) => {
                                failed.get_or_insert(error.to_string());
                                missing.push(address);
                            }
                        }
                    }
                    (missing, failed)
                })
                .await;
            this.update(cx, |this, cx| {
                let (missing, failed) = found;
                this.reload_openpgp_book(cx);
                let Some(composer) = this.compose.as_mut().filter(|c| c.serial == serial) else {
                    return;
                };
                if missing.is_empty() {
                    composer.error = None;
                    composer.missing_keys = WantedKeys::default();
                    this.notice = Some(t!("compose-openpgp-found"));
                } else {
                    let mut said = missing_words(&missing).to_string();
                    if let Some(error) = failed {
                        said.push('\n');
                        said.push_str(&t!("compose-openpgp-search-failed", error = error));
                    } else {
                        said.push('\n');
                        said.push_str(&if on_server {
                            t!("compose-openpgp-none-on-server", count = missing.len())
                        } else {
                            t!("compose-openpgp-none-on-domain", count = missing.len())
                        });
                    }
                    composer.error = Some(said.into());
                    composer.missing_keys = WantedKeys {
                        addresses: missing,
                        looking: false,
                        asked_domains: true,
                    };
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the composer's message carries the account's public key.
    pub(super) fn public_key_attached(&self) -> bool {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        let (Some(composer), Some(key)) = (&self.compose, self.openpgp_key_of(&account)) else {
            return false;
        };
        let name = public_key_file_name(key);
        composer.files.iter().any(|file| file.name == name)
    }

    /// Attach my public key: adds the account's public key to the message as a file, or
    /// takes it off again.
    pub(super) fn toggle_public_key(&mut self, cx: &mut Context<Self>) {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        let Some(key) = self.openpgp_key_of(&account).cloned() else {
            return;
        };
        let name = public_key_file_name(&key);
        let Some(composer) = &mut self.compose else {
            return;
        };
        let before = composer.files.len();
        composer.files.retain(|file| file.name != name);
        if composer.files.len() != before {
            composer.edits += 1;
            composer.saved = false;
            cx.notify();
            return;
        }
        let serial = composer.serial;
        let sample = self.openpgp.sample;
        cx.spawn(async move |this, cx| {
            let armored = cx
                .background_executor()
                .spawn(async move {
                    if sample {
                        return Some(crate::data::SAMPLE_PUBLIC_KEY.to_string());
                    }
                    openpgp::export_public(&account).ok()?
                })
                .await;
            this.update(cx, |this, cx| {
                let Some(composer) = this.compose.as_mut().filter(|c| c.serial == serial) else {
                    return;
                };
                match armored {
                    Some(armored) => {
                        composer.files.push(public_key_file(&key, armored));
                        composer.edits += 1;
                        composer.saved = false;
                    }
                    None => composer.error = Some(t!("compose-openpgp-key-not-attached")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// "No OpenPGP key for …": who a message can't be encrypted to.
fn missing_words(missing: &[String]) -> SharedString {
    t!(
        "compose-openpgp-missing",
        addresses = missing.join(", "),
        count = missing.len()
    )
}
