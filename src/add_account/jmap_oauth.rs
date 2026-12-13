//! Browser sign-in from the JMAP form. Closing or replacing the sheet cancels its wait.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) struct Waiting {
    attempt: u64,
    stop: Arc<AtomicBool>,
}

impl Waiting {
    fn matches(&self, attempt: u64, stop: &Arc<AtomicBool>) -> bool {
        self.attempt == attempt && Arc::ptr_eq(&self.stop, stop) && !stop.load(Ordering::Acquire)
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

impl Nimbra {
    pub(super) fn continue_with_jmap_oauth(&mut self, cx: &mut Context<Self>) {
        let session = self
            .account_sheet
            .as_ref()
            .and_then(|sheet| sheet.jmap_session(&self.settings.accounts))
            .map(|(url, _)| url);
        let Some(sheet) = &mut self.account_sheet else {
            return;
        };
        if sheet.busy {
            return;
        }
        let Some(client_id) = sheet.browser_client().map(str::to_owned) else {
            return;
        };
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
        sheet.busy = true;
        sheet.error = None;
        sheet.attempt = next_attempt();
        let attempt = sheet.attempt;
        let cancelled = Arc::new(AtomicBool::new(false));
        sheet.jmap_oauth = Some(Waiting {
            attempt,
            stop: cancelled.clone(),
        });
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
                        .is_some_and(|wait| wait.matches(sheet.attempt, &cancelled))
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
                sheet.jmap_oauth = Some(Waiting {
                    attempt,
                    stop: stop.clone(),
                });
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
                                .is_some_and(|wait| wait.matches(sheet.attempt, &stop))
                        }) else {
                            return;
                        };
                        sheet.busy = false;
                        sheet.jmap_oauth = None;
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

impl AccountSheet {
    // Rendering, keyboard traversal and activation all use the same registration.
    pub(super) fn browser_client(&self) -> Option<&str> {
        browser_client(
            self.jmap_client_id.as_deref(),
            self.jmap,
            self.fastmail,
            self.conversion.is_some(),
        )
    }
}

fn browser_client(id: Option<&str>, jmap: bool, fastmail: bool, converting: bool) -> Option<&str> {
    id.map(str::trim)
        .filter(|id| !id.is_empty() && jmap && !fastmail && !converting)
}

#[cfg(test)]
mod tests {
    use super::{Arc, AtomicBool, Ordering, Waiting};

    #[test]
    fn browser_sign_in_requires_a_registered_client_and_a_compatible_form() {
        for id in [None, Some(""), Some("  "), Some("desktop")] {
            for jmap in [false, true] {
                for fastmail in [false, true] {
                    for converting in [false, true] {
                        let visible = id == Some("desktop") && jmap && !fastmail && !converting;
                        assert_eq!(
                            super::browser_client(id, jmap, fastmail, converting),
                            visible.then_some("desktop")
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn browser_callback_must_match_the_unedited_form_and_current_stage() {
        let stop = Arc::new(AtomicBool::new(false));
        let pending = Waiting {
            attempt: 1,
            stop: stop.clone(),
        };
        assert!(pending.matches(1, &stop));
        assert!(!pending.matches(2, &stop));
        let replacement = Arc::new(AtomicBool::new(false));
        assert!(!pending.matches(1, &replacement));
        drop(pending);
        assert!(stop.load(Ordering::Acquire));
        assert!(!replacement.load(Ordering::Acquire));
    }
}
