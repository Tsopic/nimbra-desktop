use super::*;
use crate::jmap::settings::Quota;
use crate::jmap::{Capabilities, Delegation, SharedMailbox};
use crate::settings::AccountRef;
use std::time::SystemTime;

pub(super) struct Listing {
    owner: String,
    result: Option<Result<Vec<SharedMailbox>, ()>>,
}

/// What an account's page asked the server: `None` while asking.
pub(super) struct Probe {
    owner: String,
    capabilities: Option<Result<Capabilities, ()>>,
    /// Asked only where the server offers quotas.
    quota: Option<Result<Option<QuotaUse>, ()>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QuotaUse {
    used: u64,
    limit: u64,
    low: bool,
}

/// The storage quota closest to full, preferring one past its warning level. Only byte
/// quotas with a limit; counts of messages are not storage.
fn quota_use(quotas: &[Quota]) -> Option<QuotaUse> {
    quotas
        .iter()
        .filter(|quota| quota.resource_type.eq_ignore_ascii_case("octets") && quota.hard_limit > 0)
        .map(|quota| {
            let warn = quota
                .warn_limit
                .or(quota.soft_limit)
                .filter(|&warn| warn > 0)
                .unwrap_or(quota.hard_limit - quota.hard_limit / 10);
            QuotaUse {
                used: quota.used,
                limit: quota.hard_limit,
                low: quota.used >= warn,
            }
        })
        .max_by(|a, b| {
            a.low.cmp(&b.low).then_with(|| {
                (u128::from(a.used) * u128::from(b.limit))
                    .cmp(&(u128::from(b.used) * u128::from(a.limit)))
            })
        })
}

fn quota_text(quota: QuotaUse) -> String {
    let used = crate::storage::size(quota.used);
    let limit = crate::storage::size(quota.limit);
    if quota.low {
        t!("jmap-quota-low", used = used, limit = limit).to_string()
    } else {
        t!("jmap-quota-used", used = used, limit = limit).to_string()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Feature {
    Contacts,
    Calendar,
    Server,
    Sharing,
    Push,
}

/// Only what this account's session offers. Push subscriptions are core JMAP (RFC 8620),
/// so they have no capability of their own.
fn features(capabilities: &Capabilities) -> Vec<Feature> {
    [
        (capabilities.contacts, Feature::Contacts),
        (capabilities.calendars, Feature::Calendar),
        (
            capabilities.sieve || capabilities.vacation || capabilities.quota,
            Feature::Server,
        ),
        (capabilities.sharing, Feature::Sharing),
        (true, Feature::Push),
    ]
    .into_iter()
    .filter_map(|(offered, feature)| offered.then_some(feature))
    .collect()
}

fn ago(at: SystemTime) -> String {
    let millis = chrono::DateTime::<chrono::Utc>::from(at).timestamp_millis();
    crate::when::sent(millis, chrono::Local::now())
}

/// How the account hears of new mail, and when it last synced.
fn connection_detail(push: Option<Option<mail::PushStatus>>, synced: Option<SystemTime>) -> String {
    use mail::{PushStatus::*, PushTransport};
    let mut parts = Vec::new();
    match push {
        None => parts.push(t!("jmap-not-connected").to_string()),
        Some(None) => {}
        Some(Some(Polling)) => parts.push(t!("sidebar-polling").to_string()),
        Some(Some(Connecting)) => parts.push(t!("sidebar-push-connecting").to_string()),
        Some(Some(Retrying)) => parts.push(t!("sidebar-push-retrying").to_string()),
        Some(Some(Listening { via, last_inbox })) => {
            parts.push(
                match via {
                    PushTransport::WebSocket => t!("sidebar-ws-listening"),
                    PushTransport::EventSource => t!("sidebar-sse-listening"),
                }
                .to_string(),
            );
            if let Some(at) = last_inbox {
                parts.push(t!("sidebar-last-inbox-push", time = ago(at)).to_string());
            }
        }
    }
    if let Some(at) = synced {
        parts.push(t!("jmap-last-sync", time = ago(at)).to_string());
    }
    parts.join(" · ")
}

impl SettingsWindow {
    pub(super) fn jmap_upgrade(
        &mut self,
        account: &AccountRef,
        index: usize,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let domain = super::super::add_account::upgrade_domain(account)?;
        let owner = self.owner.read(cx);
        if owner.is_demo() || owner.store_of(&account.id).is_none() {
            return None;
        }
        let found = match self.jmap_checks.get(&domain) {
            Some(JmapCheck::Found(found)) => found.clone(),
            Some(_) => return None,
            None => {
                self.check_jmap(account, cx);
                return None;
            }
        };
        let selected = account.clone();
        Some(
            icon_button(theme, "upgrade")
                .id(("convert-jmap", index))
                .stop(self.stops.get(("convert-jmap", index), cx), theme)
                .tooltip(tip(theme.dark, t!("accounts-convert-jmap"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_jmap_conversion(&selected, found.clone(), cx);
                }))
                .into_any_element(),
        )
    }

    fn load_shared(&mut self, account: AccountRef, cx: &mut Context<Self>) {
        let owner = account.id.clone();
        self.shared = Some(Listing {
            owner: owner.clone(),
            result: None,
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::jmap_client(&account)
                        .and_then(|client| client.shared_mailboxes())
                        .map_err(|_| ())
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(listing) = &mut this.shared
                    && listing.owner == owner
                {
                    listing.result = Some(result);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Ask an existing client for server features and storage use in the background.
    fn probe_jmap(&mut self, account: &AccountRef, cx: &mut Context<Self>) {
        let live = self.owner.read(cx).client_for(Some(&account.id));
        let owner = account.id.clone();
        self.jmap_probe = Some(Probe {
            owner: owner.clone(),
            capabilities: None,
            quota: None,
        });
        cx.notify();
        cx.spawn(async move |this, cx| {
            let (capabilities, quota) = cx
                .background_executor()
                .spawn(async move {
                    // Rendering Settings must never read the Keychain or retry
                    // a refused sign-in. Only an existing account can be probed.
                    let Some(client) = live.as_ref().and_then(|c| c.as_jmap()) else {
                        return (Err(()), None);
                    };
                    let capabilities = client.capabilities().map_err(|_| ());
                    let quota = capabilities.as_ref().ok().filter(|c| c.quota).map(|_| {
                        client
                            .quotas()
                            .map(|quotas| quota_use(&quotas))
                            .map_err(|_| ())
                    });
                    (capabilities, quota)
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(probe) = &mut this.jmap_probe
                    && probe.owner == owner
                {
                    probe.capabilities = Some(capabilities);
                    probe.quota = quota;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn jmap_settings(
        &mut self,
        theme: &Theme,
        account: &AccountRef,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self
            .jmap_probe
            .as_ref()
            .is_some_and(|probe| probe.owner == account.id)
        {
            self.probe_jmap(account, cx);
        }
        let live = self.owner.read(cx).client_for(Some(&account.id));
        let probe = self
            .jmap_probe
            .as_ref()
            .filter(|probe| probe.owner == account.id);
        let checking = probe.is_some_and(|probe| probe.capabilities.is_none());
        // The connection's session is the truth once it has one; the probe only fills in.
        let capabilities = live
            .as_ref()
            .and_then(|client| client.jmap_capabilities())
            .or_else(|| probe.and_then(|probe| probe.capabilities.clone()?.ok()));
        let quota = probe.and_then(|probe| probe.quota);
        let mut rows = Vec::new();
        let mut connection = connection_detail(
            live.as_ref().map(|client| client.push_status()),
            live.as_ref().and_then(|client| client.last_sync()),
        );
        if live.is_some() && capabilities.is_none() {
            connection = if checking {
                t!("jmap-features-checking").to_string()
            } else {
                t!("jmap-features-error").to_string()
            };
        }
        rows.push(row(
            theme,
            &t!("jmap-connection"),
            &connection,
            if checking {
                div().into_any_element()
            } else {
                self.refresh_button(account, cx, theme)
            },
        ));
        let id = account.id.clone();
        let enabled = self.owner.read(cx).settings.background_push.contains(&id);
        rows.push(self.toggle(
            theme,
            "jmap-background-push",
            &t!("settings-background-push"),
            "",
            enabled,
            cx,
            move |n| {
                if n.kind_of(&id) == Some(AccountKind::Jmap)
                    && !n.settings.background_push.remove(&id)
                {
                    n.settings.background_push.insert(id.clone());
                }
            },
        ));
        let Some(capabilities) = capabilities else {
            return group(theme, Some("JMAP"), rows);
        };
        for feature in features(&capabilities) {
            let (key, title) = match feature {
                Feature::Contacts => ("jmap-contacts", t!("jmap-contacts")),
                Feature::Calendar => ("jmap-calendar", t!("jmap-calendar")),
                Feature::Server => ("jmap-server", t!("jmap-server")),
                Feature::Sharing => ("jmap-sharing", t!("jmap-sharing-title")),
                Feature::Push => ("jmap-push", t!("jmap-push-title")),
            };
            let selected = account.clone();
            rows.push(row(
                theme,
                &title,
                "",
                button(theme, ButtonKind::Secondary, &t!("jmap-open"), None)
                    .id(key)
                    .stop(self.stops.get(key, cx), theme)
                    .on_click(cx.listener(move |_, _, _, cx| {
                        let account = selected.clone();
                        match feature {
                            Feature::Contacts => {
                                super::super::jmap_people::open(account, false, cx)
                            }
                            Feature::Calendar => super::super::jmap_people::open(account, true, cx),
                            Feature::Server => super::super::jmap_rules::open(account, cx),
                            Feature::Sharing => super::super::jmap_sharing::open(account, cx),
                            Feature::Push => super::super::jmap_subscriptions::open(account, cx),
                        }
                    })),
            ));
        }
        if capabilities.shared_mailboxes {
            self.shared_rows(theme, account, &mut rows, cx);
        }
        if capabilities.quota {
            let detail = match quota {
                None if checking => t!("jmap-quota-checking").to_string(),
                // Asked before the server's features were known: Refresh asks again.
                None | Some(Err(())) => t!("jmap-quota-error").to_string(),
                Some(Ok(None)) => t!("jmap-quota-none").to_string(),
                Some(Ok(Some(quota))) => quota_text(quota),
            };
            rows.push(row(theme, &t!("jmap-quota"), &detail, div()));
        }
        group(theme, Some("JMAP"), rows)
    }

    /// Reads server features and storage again; the connection's own state is always live.
    fn refresh_button(
        &self,
        account: &AccountRef,
        cx: &mut Context<Self>,
        theme: &Theme,
    ) -> AnyElement {
        let selected = account.clone();
        button(theme, ButtonKind::Secondary, &t!("jmap-refresh"), None)
            .id("jmap-refresh")
            .stop(self.stops.get("jmap-refresh", cx), theme)
            .on_click(cx.listener(move |this, _, _, cx| {
                if !this
                    .jmap_probe
                    .as_ref()
                    .is_some_and(|probe| probe.owner == selected.id && probe.capabilities.is_none())
                {
                    this.probe_jmap(&selected, cx);
                }
            }))
            .into_any_element()
    }

    fn shared_rows(
        &self,
        theme: &Theme,
        account: &AccountRef,
        rows: &mut Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) {
        let selected = account.clone();
        let listing = self
            .shared
            .as_ref()
            .filter(|listing| listing.owner == account.id);
        let detail = match listing.map(|listing| &listing.result) {
            Some(None) => t!("jmap-sharing-loading"),
            Some(Some(Err(()))) => t!("jmap-sharing-error"),
            Some(Some(Ok(mailboxes))) if mailboxes.is_empty() => t!("jmap-sharing-empty"),
            _ => SharedString::default(),
        };
        rows.push(row(
            theme,
            &t!("jmap-shared"),
            &detail,
            button(theme, ButtonKind::Secondary, &t!("jmap-discover"), None)
                .id("discover-shared")
                .stop(self.stops.get("discover-shared", cx), theme)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this
                        .shared
                        .as_ref()
                        .is_some_and(|item| item.owner == selected.id && item.result.is_none())
                    {
                        this.load_shared(selected.clone(), cx);
                    }
                })),
        ));
        if let Some(Some(Ok(mailboxes))) = listing.map(|listing| &listing.result) {
            for (index, mailbox) in mailboxes.iter().enumerate() {
                let owner = account.clone();
                let mailbox = mailbox.clone();
                let detail = if mailbox.read_only {
                    t!("jmap-read-only")
                } else {
                    SharedString::default()
                };
                let name = mailbox.name.clone();
                rows.push(row(
                    theme,
                    &name,
                    &detail,
                    button(theme, ButtonKind::Secondary, &t!("jmap-open"), None)
                        .id(("shared-mailbox", index))
                        .stop(self.stops.get(("shared-mailbox", index), cx), theme)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.resolve_shared(owner.clone(), mailbox.clone(), cx);
                        })),
                ));
            }
        }
    }

    fn resolve_shared(
        &mut self,
        owner: AccountRef,
        mailbox: SharedMailbox,
        cx: &mut Context<Self>,
    ) {
        let Some(listing) = &mut self.shared else {
            return;
        };
        if listing.owner != owner.id {
            return;
        }
        let Some(previous) = listing.result.take() else {
            return;
        };
        cx.notify();
        cx.spawn(async move |this, cx| {
            let account = owner.clone();
            let id = mailbox.id.clone();
            let sender = cx
                .background_executor()
                .spawn(async move { crate::jmap_client(&account)?.shared_sender(&id) })
                .await;
            this.update(cx, |this, cx| {
                let Some(listing) = &mut this.shared else {
                    return;
                };
                if listing.owner != owner.id {
                    return;
                }
                match sender {
                    Ok(address) => {
                        listing.result = Some(previous);
                        this.owner.update(cx, |app, cx| {
                            if app
                                .account_ref(&owner.id)
                                .is_some_and(|entry| entry.jmap == owner.jmap)
                            {
                                app.open_shared(
                                    &owner.id,
                                    &mailbox,
                                    address.unwrap_or_default(),
                                    cx,
                                );
                            }
                        });
                    }
                    Err(_) => listing.result = Some(Err(())),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Nimbra {
    fn open_shared(
        &mut self,
        owner: &str,
        mailbox: &SharedMailbox,
        email: String,
        cx: &mut Context<Self>,
    ) {
        let shared = Delegation {
            owner: owner.into(),
            account_id: mailbox.id.clone(),
        };
        if let Some(existing) = self.settings.accounts.iter_mut().find(|entry| {
            entry
                .jmap
                .as_ref()
                .and_then(|server| server.shared.as_ref())
                == Some(&shared)
        }) {
            let id = existing.id.clone();
            if existing.email != email {
                existing.email = email;
                existing.aliases.clear();
                self.login_reads.forget(&id);
                self.others.remove(&id);
                self.save_settings(cx);
                if self.account_id == id {
                    self.reset_account(id, cx);
                    self.connect(false, cx);
                    return;
                }
            }
            self.switch_account(id, cx);
            return;
        }
        let Some(mut server) = self
            .settings
            .accounts
            .iter()
            .find(|entry| entry.id == owner)
            .and_then(|entry| entry.jmap.clone())
            .filter(|server| server.shared.is_none())
        else {
            return;
        };
        let Ok(id) = mail::new_account_id() else {
            self.notice = Some(t!("jmap-sharing-error"));
            cx.notify();
            return;
        };
        server.shared = Some(shared);
        self.settings.accounts.push(AccountRef {
            id: id.clone(),
            email,
            nickname: mailbox.name.clone(),
            jmap: Some(server),
            servers: None,
            oauth: None,
            aliases: Vec::new(),
            name: String::new(),
            own: Default::default(),
            color: None,
        });
        self.start_first_sync(&id);
        self.switch_account(id, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quota(kind: &str, used: u64, limit: u64, warn: Option<u64>) -> Quota {
        Quota {
            id: format!("{kind}-{used}"),
            resource_type: kind.into(),
            used,
            hard_limit: limit,
            scope: "account".into(),
            name: String::new(),
            types: vec!["Mail".into()],
            warn_limit: warn,
            soft_limit: None,
            description: None,
        }
    }

    #[test]
    fn storage_takes_the_fullest_byte_quota_and_warns_near_its_limit() {
        assert_eq!(quota_use(&[]), None);
        assert_eq!(quota_use(&[quota("count", 99, 100, None)]), None);
        assert_eq!(quota_use(&[quota("octets", 5, 0, None)]), None);
        let fine = quota("octets", 400, 1000, None);
        let full = quota("octets", 95, 100, None);
        assert_eq!(
            quota_use(&[fine.clone(), full]),
            Some(QuotaUse {
                used: 95,
                limit: 100,
                low: true
            })
        );
        // Without a warning level, 90 percent of the limit warns.
        assert!(!quota_use(&[quota("octets", 89, 100, None)]).unwrap().low);
        assert!(quota_use(&[quota("octets", 90, 100, None)]).unwrap().low);
        // A server warning level wins, even on a smaller share.
        let warned = quota("OCTETS", 300, 1000, Some(200));
        assert_eq!(quota_use(&[fine, warned]).unwrap().used, 300);
    }

    #[test]
    fn only_offered_features_get_a_control() {
        assert_eq!(features(&Capabilities::default()), [Feature::Push]);
        let all = Capabilities {
            contacts: true,
            calendars: true,
            vacation: true,
            sharing: true,
            ..Default::default()
        };
        assert_eq!(
            features(&all),
            [
                Feature::Contacts,
                Feature::Calendar,
                Feature::Server,
                Feature::Sharing,
                Feature::Push
            ]
        );
        let quota_only = Capabilities {
            quota: true,
            ..Default::default()
        };
        assert!(features(&quota_only).contains(&Feature::Server));
    }

    #[test]
    fn connection_says_how_mail_arrives() {
        assert_eq!(connection_detail(None, None), "Not connected");
        assert_eq!(connection_detail(Some(None), None), "");
        assert_eq!(
            connection_detail(Some(Some(mail::PushStatus::Polling)), None),
            "Polling"
        );
        assert_eq!(
            connection_detail(
                Some(Some(mail::PushStatus::Listening {
                    via: mail::PushTransport::WebSocket,
                    last_inbox: None,
                })),
                None
            ),
            "Listening for new mail via WebSocket"
        );
    }
}
