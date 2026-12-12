//! Browser sign-in from the JMAP form. Closing or replacing the sheet cancels its wait.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) struct Waiting(pub Arc<AtomicBool>);

impl Drop for Waiting {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

impl Nimbra {
    pub(super) fn continue_with_jmap_oauth(&mut self, cx: &mut Context<Self>) {
        let session = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.for_account.as_deref())
            .and_then(|id| {
                self.settings
                    .accounts
                    .iter()
                    .find(|account| account.id == id)
            })
            .and_then(|account| account.jmap.as_ref())
            .map(|server| server.session_url.clone());
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.busy || !sheet.jmap || sheet.fastmail {
            return;
        }
        let email = sheet.email.read(cx).text().trim().to_string();
        if !mail::is_address(&email) {
            sheet.error = Some(t!("accounts-whole-address").into());
            cx.notify();
            return;
        }
        if sheet.for_account.is_none()
            && let Some(why) = already_here(&self.settings.accounts, &email)
        {
            sheet.error = Some(why.into());
            cx.notify();
            return;
        }
        // A public native client, registered by the administrator on this Stalwart
        // server. Its ID is not a secret. Refresh stores it with the Keychain credential.
        let Some(client_id) = crate::jmap::oauth::client_id() else {
            sheet.error = Some(t!("accounts-jmap-oauth-config-missing").into());
            cx.notify();
            return;
        };
        sheet.busy = true;
        sheet.error = None;
        sheet.attempt += 1;
        let cancelled = Arc::new(AtomicBool::new(false));
        sheet.jmap_oauth = Some(Waiting(cancelled.clone()));
        cx.notify();
        cx.spawn(async move |this, cx| {
            let address = email.clone();
            let stop = cancelled.clone();
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    let session = match session {
                        Some(session) => session,
                        None => {
                            crate::jmap::discover(&address)?
                                .ok_or_else(|| anyhow::anyhow!(t!("accounts-no-jmap").to_string()))?
                                .session_url
                        }
                    };
                    if stop.load(Ordering::Acquire) {
                        anyhow::bail!("Sign-in was cancelled.");
                    }
                    nimbra_core::jmap::oauth::SignIn::start(&session, &client_id, &address)
                })
                .await;
            this.update(cx, |this, cx| {
                let Some(sheet) = this.account_sheet.as_mut().filter(|sheet| {
                    sheet
                        .jmap_oauth
                        .as_ref()
                        .is_some_and(|wait| Arc::ptr_eq(&wait.0, &cancelled))
                }) else {
                    return;
                };
                let (pending, url) = match outcome {
                    Ok(started) => started,
                    Err(error) => {
                        sheet.busy = false;
                        sheet.jmap_oauth = None;
                        sheet.error = Some(error_text(&error).into());
                        cx.notify();
                        return;
                    }
                };
                // Replace the metadata-stage handle with the listener's own cancellation.
                let stop = pending.cancellation();
                sheet.jmap_oauth = Some(Waiting(stop.clone()));
                cx.open_url(&url);
                cx.spawn(async move |this, cx| {
                    let address = email.clone();
                    let outcome = cx
                        .background_executor()
                        .spawn(async move { pending.finish(&address) })
                        .await;
                    this.update(cx, |this, cx| {
                        let Some(sheet) = this.account_sheet.as_mut().filter(|sheet| {
                            sheet
                                .jmap_oauth
                                .as_ref()
                                .is_some_and(|wait| Arc::ptr_eq(&wait.0, &stop))
                        }) else {
                            return;
                        };
                        sheet.busy = false;
                        sheet.jmap_oauth = None;
                        let attempt = sheet.attempt;
                        let outcome = match outcome {
                            Ok((server, secret)) => JmapChecked::Works(server, secret),
                            Err(error) => JmapChecked::Failed(explain_jmap(&error)),
                        };
                        this.jmap_checked(attempt, email, outcome, cx);
                    })
                    .ok();
                })
                .detach();
            })
            .ok();
        })
        .detach();
    }
}
