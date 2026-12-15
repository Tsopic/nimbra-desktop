//! S/MIME in the app: which accounts have a certificate (read from the keychain once, off
//! the main thread), what a new message starts asking for, importing and removing one, and
//! what a message's signature and encryption look like in the reader.

use gpui::{AnyElement, Context, SharedString, prelude::*};

use super::Nimbra;
use crate::smime::{self, Certificate, Encryption, Protection, Security, Verdict};
use crate::theme::Theme;
use crate::ui::{Press, icon_button, tip};

impl Nimbra {
    /// Reads every account's certificate in the background (the keychain may be slow to
    /// answer the first time), then shows what depends on it.
    pub(super) fn load_certificates(&mut self, cx: &mut Context<Self>) {
        let accounts: Vec<String> = self
            .settings
            .accounts
            .iter()
            .map(|a| a.id.clone())
            .collect();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    accounts
                        .into_iter()
                        .filter_map(|id| Some((id.clone(), smime::certificate(&id).ok()??)))
                        .collect::<Vec<_>>()
                })
                .await;
            this.update(cx, |this, cx| {
                this.certificates = found.into_iter().collect();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `account`'s certificate, when it has one on this device.
    pub(super) fn certificate_of(&self, account: &str) -> Option<&Certificate> {
        self.certificates.get(account)
    }

    /// What a new message from `account` starts asking for: its defaults, while it has a
    /// certificate.
    pub(super) fn new_protection(&self, account: &str) -> Protection {
        match self.certificate_of(account) {
            Some(_) => self.settings.smime_of(account),
            None => Protection::default(),
        }
    }

    /// `account` has a new certificate (`smime::import` took it).
    pub(super) fn certificate_imported(
        &mut self,
        account: String,
        certificate: Certificate,
        cx: &mut Context<Self>,
    ) {
        self.certificates.insert(account, certificate);
        cx.notify();
    }

    /// Forgets `account`'s certificate (in the background: the keychain), and its
    /// defaults with it.
    pub(super) fn remove_certificate(&mut self, account: &str, cx: &mut Context<Self>) {
        let gone = account.to_string();
        cx.background_executor()
            .spawn(async move { smime::remove(&gone) })
            .detach();
        self.certificates.remove(account);
        if self.settings.set_smime_of(account, Protection::default()) {
            self.save_settings(cx);
        }
        cx.notify();
    }
}

impl Nimbra {
    /// The composer's S/MIME switches, beside the paperclip: Sign and Encrypt, while its
    /// account has a certificate here (or the draft asks for either, so it can be turned
    /// off).
    pub(super) fn protection_switches(
        &self,
        t: &Theme,
        protection: Protection,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        if self.certificate_of(&account).is_none() && !protection.any() {
            return Vec::new();
        }
        let switch = |id: &'static str, glyph: &str, on: bool, tooltip: SharedString| {
            icon_button(t, glyph)
                .id(id)
                .press(t)
                .when(on, |d| d.bg(t.selected))
                .tooltip(tip(t.dark, tooltip, ""))
        };
        vec![
            switch(
                "compose-sign",
                "badge-check",
                protection.sign,
                if protection.sign {
                    t!("compose-smime-signed")
                } else {
                    t!("compose-smime-sign")
                },
            )
            .on_click(cx.listener(|this, _, _, cx| this.toggle_protection(|p| p.sign ^= true, cx)))
            .into_any_element(),
            switch(
                "compose-encrypt",
                "lock",
                protection.encrypt,
                if protection.encrypt {
                    t!("compose-smime-encrypted")
                } else {
                    t!("compose-smime-encrypt")
                },
            )
            .on_click(
                cx.listener(|this, _, _, cx| this.toggle_protection(|p| p.encrypt ^= true, cx)),
            )
            .into_any_element(),
        ]
    }

    /// Turns one of the composer's S/MIME switches; the draft is saved again with it.
    fn toggle_protection(&mut self, change: impl FnOnce(&mut Protection), cx: &mut Context<Self>) {
        let Some(composer) = &mut self.compose else {
            return;
        };
        change(&mut composer.protection);
        composer.error = None;
        composer.edits += 1;
        composer.saved = false;
        cx.notify();
    }

    /// Why the composer's message cannot go as it asks, before it is queued: no
    /// certificate for its account here, or a recipient with none to encrypt to. Blocking
    /// (keychain, disk; small).
    pub(super) fn protection_problem(
        &self,
        account: &str,
        outgoing: &crate::mail::Outgoing,
    ) -> Option<SharedString> {
        let protection = outgoing.protection;
        if !protection.any() {
            return None;
        }
        if self.certificate_of(account).is_none() {
            return Some(t!("compose-smime-no-certificate"));
        }
        if !protection.encrypt {
            return None;
        }
        let (to, cc, bcc) = outgoing.recipients().ok()?;
        let recipients: Vec<String> = to.into_iter().chain(cc).chain(bcc).collect();
        let missing = smime::missing_certificates(&recipients);
        (!missing.is_empty()).then(|| {
            t!(
                "compose-smime-missing",
                addresses = missing.join(", "),
                count = missing.len()
            )
        })
    }
}

/// A message's S/MIME seal, right after its sender's name (which it never pushes out of
/// the line): a badge for a signature, a lock for encryption alone, in the verdict's
/// colour, with what it means and whose certificate it is in its tooltip. `None` for mail
/// without either.
pub(super) fn security_seal(t: &Theme, security: &Security, index: usize) -> Option<AnyElement> {
    let shown = shown(security, t)?;
    let glyph = if security.signature.is_some() {
        "badge-check"
    } else {
        "lock"
    };
    Some(
        gpui::div()
            .id(("smime", index))
            .flex()
            .flex_none()
            .items_center()
            .child(crate::ui::icon(glyph, 15., shown.tone))
            .tooltip(tip(
                t.dark,
                format!("{}\n{}", shown.label, shown.detail),
                "",
            ))
            .into_any_element(),
    )
}

/// How a message's S/MIME status is shown: a word, its colour, and what it means.
struct Shown {
    label: SharedString,
    tone: gpui::Hsla,
    detail: SharedString,
}

/// What a message's header shows of its signature and encryption, if it had any: the
/// signature's verdict first (it says who), else the encryption.
fn shown(security: &Security, t: &Theme) -> Option<Shown> {
    let encrypted = security.encryption == Encryption::Decrypted;
    if let Some(signature) = &security.signature {
        let signer = signature.signer.as_ref();
        let (label, tone) = match (signature.verdict, encrypted) {
            (Verdict::Trusted, true) => (t!("reading-smime-signed-encrypted"), t.mint),
            (Verdict::Trusted, false) => (t!("reading-smime-signed"), t.mint),
            (Verdict::Untrusted, _) => (t!("reading-smime-unverified"), t.amber),
            (Verdict::Mismatch, _) => (t!("reading-smime-mismatch"), t.rose),
            (Verdict::Invalid, _) => (t!("reading-smime-invalid"), t.rose),
        };
        let why = match signature.verdict {
            Verdict::Trusted => t!("reading-smime-trusted-detail"),
            Verdict::Untrusted => t!("reading-smime-unverified-detail"),
            Verdict::Mismatch => t!("reading-smime-mismatch-detail"),
            Verdict::Invalid => t!("reading-smime-invalid-detail"),
        };
        let detail = match signer {
            Some(signer) => format!("{why}\n{}", described(signer)),
            None => why.to_string(),
        };
        return Some(Shown {
            label,
            tone,
            detail: detail.into(),
        });
    }
    match security.encryption {
        Encryption::Decrypted => Some(Shown {
            label: t!("reading-smime-encrypted"),
            tone: t.violet,
            detail: t!("reading-smime-encrypted-detail"),
        }),
        Encryption::Locked => Some(Shown {
            label: t!("reading-smime-locked"),
            tone: t.amber,
            detail: t!("reading-smime-locked-detail"),
        }),
        Encryption::None => None,
    }
}

/// A certificate in a few lines: whose, for which address, from whom, until when.
pub(super) fn described(certificate: &Certificate) -> String {
    let addresses = certificate.addresses.join(", ");
    let who = match (certificate.name.is_empty(), addresses.is_empty()) {
        (false, false) => format!("{} <{addresses}>", certificate.name),
        (false, true) => certificate.name.clone(),
        (true, _) => addresses,
    };
    let expires = crate::when::millis(certificate.expires_ms, crate::when::DAY_MONTH_YEAR);
    format!(
        "{who}\n{}",
        t!(
            "settings-smime-issued",
            issuer = certificate.issuer.as_str(),
            date = expires.as_str()
        )
    )
}

/// A locked message's body: it is encrypted, and why it does not open here.
pub(super) fn locked_note(t: &Theme) -> gpui::AnyElement {
    crate::ui::warning_callout(t, &t!("reading-smime-locked-detail"), None)
}
