use super::*;
use crate::jmap::{Delegation, SharedMailbox};
use crate::settings::AccountRef;

pub(super) struct Listing {
    owner: String,
    result: Option<Result<Vec<SharedMailbox>, ()>>,
}

impl SettingsWindow {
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
                let owner = account.id.clone();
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
                            this.owner
                                .update(cx, |app, cx| app.open_shared(&owner, &mailbox, cx));
                        })),
                ));
            }
        }
        group(theme, Some("JMAP"), rows)
    }
}

impl Nimbra {
    fn open_shared(&mut self, owner: &str, mailbox: &SharedMailbox, cx: &mut Context<Self>) {
        let shared = Delegation {
            owner: owner.into(),
            account_id: mailbox.id.clone(),
        };
        if let Some(existing) = self.settings.accounts.iter().find(|entry| {
            entry
                .jmap
                .as_ref()
                .and_then(|server| server.shared.as_ref())
                == Some(&shared)
        }) {
            self.switch_account(existing.id.clone(), cx);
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
            email: mailbox.name.clone(),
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
