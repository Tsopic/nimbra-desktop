use super::*;
use crate::jmap::{Delegation, SharedMailbox};
use crate::settings::AccountRef;

pub(super) struct Listing {
    owner: String,
    result: Option<Result<Vec<SharedMailbox>, ()>>,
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
        if !self.upgrades.contains_key(&domain) {
            self.upgrades.insert(domain.clone(), None);
            let address = account.email.clone();
            cx.spawn(async move |this, cx| {
                let found = cx
                    .background_executor()
                    .spawn(async move { crate::jmap::discover(&address).ok().flatten() })
                    .await;
                this.update(cx, |this, cx| {
                    this.upgrades.insert(domain, found);
                    cx.notify();
                })
                .ok();
            })
            .detach();
            return None;
        }
        let found = self.upgrades.get(&domain)?.clone()?;
        let selected = account.clone();
        Some(
            icon_button(theme, "upgrade")
                .id(("convert-jmap", index))
                .stop(self.stops.get(("convert-jmap", index), cx), theme)
                .tooltip(tip(theme.dark, t!("accounts-convert-jmap"), ""))
                .on_click(cx.listener(move |this, _, _, cx| {
                    let window = cx.entity_id();
                    this.owner.update(cx, |owner, cx| {
                        owner.open_jmap_conversion(&selected, found.clone(), window, cx)
                    });
                    cx.notify();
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

    pub(super) fn jmap_settings(
        &self,
        theme: &Theme,
        account: &AccountRef,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut rows = Vec::new();
        for (key, title, action) in [
            ("jmap-contacts", t!("jmap-contacts"), Some(false)),
            ("jmap-calendar", t!("jmap-calendar"), Some(true)),
            ("jmap-server", t!("jmap-server"), None),
        ] {
            let selected = account.clone();
            rows.push(row(
                theme,
                &title,
                "",
                button(theme, ButtonKind::Secondary, &t!("jmap-open"), None)
                    .id(key)
                    .stop(self.stops.get(key, cx), theme)
                    .on_click(cx.listener(move |_, _, _, cx| match action {
                        Some(calendar) => {
                            super::super::jmap_people::open(selected.clone(), calendar, cx)
                        }
                        None => super::super::jmap_rules::open(selected.clone(), cx),
                    })),
            ));
        }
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
        group(theme, Some("JMAP"), rows)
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
        self.start_first_sync(&id, cx);
        self.switch_account(id, cx);
    }
}
