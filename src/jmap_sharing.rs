//! Mailbox permissions. Network and keychain work stay on the worker.
use super::settings_keys::{self, Keyed, Stops};
use crate::{
    input::TextInput,
    jmap::{
        Client,
        shared::{MailboxSharing, RIGHTS, ShareRights},
    },
    settings::AccountRef,
    theme::Theme,
    ui::{ButtonKind, button, dp},
};
use gpui::{
    App, Context, Div, Entity, FocusHandle, FontWeight, SharedString, Stateful, Window,
    WindowBounds, WindowOptions, div, prelude::*, size,
};

pub(crate) fn open(account: AccountRef, cx: &mut App) {
    let (display, bounds) = crate::popup::over_main_window(
        size(crate::ui::to_screen(780.), crate::ui::to_screen(740.)),
        cx,
    );
    let result = cx.open_window_sync(
        WindowOptions {
            window_min_size: Some(size(crate::ui::to_screen(620.), crate::ui::to_screen(520.))),
            ..crate::ui::app_window(
                t!("jmap-sharing-title"),
                WindowBounds::Windowed(bounds),
                display,
                18.,
            )
        },
        |window, cx| {
            let view = cx.new(|cx| Sharing::new(account, cx));
            let weak = view.downgrade();
            window.on_window_should_close(cx, move |_, cx| {
                weak.update(cx, |this, _| !this.busy).unwrap_or(true)
            });
            view
        },
    );
    if result.is_err() {
        log::error!("Could not open mailbox sharing");
    }
}

#[derive(Clone)]
struct Pending {
    principal: String,
    rights: Option<ShareRights>,
}
struct Sharing {
    account: AccountRef,
    snapshot: Option<MailboxSharing>,
    mailbox: Option<String>,
    principal: Entity<TextInput>,
    rights: ShareRights,
    pending: Option<Pending>,
    busy: bool,
    note: Option<SharedString>,
    focus: FocusHandle,
    stops: Stops,
}
impl Sharing {
    fn new(account: AccountRef, cx: &mut Context<Self>) -> Self {
        let principal = cx.new(|cx| {
            let t = Theme::of(false);
            let mut input =
                TextInput::translated(cx, || t!("jmap-sharing-principal"), t.text3, t.violet);
            input.tab_moves_focus();
            input
        });
        let mut this = Self {
            account,
            snapshot: None,
            mailbox: None,
            principal,
            rights: ShareRights::new(),
            pending: None,
            busy: false,
            note: None,
            focus: cx.focus_handle(),
            stops: Stops::new(),
        };
        this.reload(cx);
        this
    }
    fn run<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(Client) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.note = None;
        let account = self.account.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { work(crate::jmap_client(&account)?) })
                .await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(value) => done(this, value, cx),
                    Err(_) => {
                        // A failed/ambiguous write must be refreshed before another edit.
                        this.snapshot = None;
                        this.pending = None;
                        this.note = Some(t!("jmap-sharing-permissions-error"));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
    fn reload(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.run(
            cx,
            |client| client.mailbox_sharing(),
            |this, snapshot, cx| {
                this.mailbox = this
                    .mailbox
                    .take()
                    .filter(|id| snapshot.mailboxes.iter().any(|m| &m.id == id))
                    .or_else(|| snapshot.mailboxes.first().map(|m| m.id.clone()));
                this.snapshot = Some(snapshot);
                this.clear(cx);
            },
        );
    }
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.rights.clear();
        self.pending = None;
        self.principal
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        cx.notify();
    }
    fn writable(&self) -> bool {
        !self.busy
            && self.snapshot.as_ref().is_some_and(|s| {
                !s.read_only
                    && s.mailboxes
                        .iter()
                        .any(|m| Some(&m.id) == self.mailbox.as_ref() && m.writable())
            })
    }
    fn propose(&mut self, revoke: bool, cx: &mut Context<Self>) {
        if !self.writable() {
            return;
        }
        let principal = self.principal.read(cx).text().trim().to_owned();
        if principal.is_empty()
            || principal.len() > 255
            || !principal
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            || (!revoke && !self.rights.values().any(|v| *v))
        {
            self.note = Some(t!("jmap-sharing-invalid"));
            cx.notify();
            return;
        }
        self.pending = Some(Pending {
            principal,
            rights: if revoke {
                None
            } else {
                Some(self.rights.clone())
            },
        });
        cx.notify();
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        if !self.writable() {
            return;
        }
        let (Some(snapshot), Some(mailbox), Some(pending)) = (
            self.snapshot.clone(),
            self.mailbox.clone(),
            self.pending.take(),
        ) else {
            return;
        };
        self.run(
            cx,
            move |client| {
                client.set_mailbox_share(
                    &snapshot,
                    &mailbox,
                    &pending.principal,
                    pending.rights.as_ref(),
                )?;
                client.mailbox_sharing()
            },
            |this, snapshot, cx| {
                this.snapshot = Some(snapshot);
                this.clear(cx);
                this.note = Some(t!("jmap-sharing-saved"));
            },
        );
    }
    fn control(
        &self,
        t: &Theme,
        id: &'static str,
        label: SharedString,
        enabled: bool,
        cx: &mut App,
    ) -> Stateful<Div> {
        let enabled = enabled && !self.busy;
        button(t, ButtonKind::Secondary, &label, None)
            .id(id)
            .when(enabled, |el| el.stop(self.stops.get(id, cx), t))
            .when(!enabled, |el| el.opacity(crate::theme::DISABLED))
    }
}
fn right_label(right: &str) -> SharedString {
    match right {
        "mayReadItems" => t!("jmap-sharing-read"),
        "mayAddItems" => t!("jmap-sharing-add"),
        "mayRemoveItems" => t!("jmap-sharing-remove"),
        "maySetSeen" => t!("jmap-sharing-seen"),
        "maySetKeywords" => t!("jmap-sharing-keywords"),
        "mayCreateChild" => t!("jmap-sharing-child"),
        "mayRename" => t!("jmap-sharing-rename"),
        "mayDelete" => t!("jmap-sharing-delete"),
        "maySubmit" => t!("jmap-sharing-submit"),
        "mayShare" => t!("jmap-sharing-share"),
        _ => t!("jmap-sharing-metadata"),
    }
}
impl Render for Sharing {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::of(
            crate::main_window(cx)
                .and_then(|w| w.read(cx).ok().map(|m| m.dark))
                .unwrap_or(false),
        );
        let writable = self.writable();
        let selected = self
            .snapshot
            .as_ref()
            .and_then(|s| {
                s.mailboxes
                    .iter()
                    .find(|m| Some(&m.id) == self.mailbox.as_ref())
            })
            .cloned();
        let mut page = div().flex().flex_col().gap(dp(12.));
        if let Some(snapshot) = &self.snapshot {
            page = page.children(snapshot.mailboxes.iter().enumerate().map(|(index, m)| {
                let id = m.id.clone();
                button(&t, ButtonKind::Ghost, &m.name, None)
                    .id(("sharing-mailbox", index))
                    .stop(self.stops.get(("sharing-mailbox", index), cx), &t)
                    .when(Some(&m.id) == self.mailbox.as_ref(), |el| el.bg(t.selected))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.busy || this.pending.is_some() {
                            return;
                        }
                        this.mailbox = Some(id.clone());
                        this.clear(cx);
                    }))
            }));
            if snapshot.mailboxes.is_empty() {
                page = page.child(t!("jmap-sharing-no-mailboxes"));
            }
        }
        if let Some(mailbox) = selected {
            page = page.child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(mailbox.name.clone()),
            );
            if !writable {
                page = page.child(t!("jmap-sharing-read-only"));
            }
            page = page.children(mailbox.share_with.iter().enumerate().map(
                |(index, (principal, rights))| {
                    let principal = principal.clone();
                    let rights = rights.clone();
                    let summary = rights
                        .iter()
                        .filter(|(k, v)| **v && RIGHTS.contains(&k.as_str()))
                        .map(|(k, _)| right_label(k).to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    button(
                        &t,
                        ButtonKind::Ghost,
                        &format!("{principal}: {summary}"),
                        None,
                    )
                    .id(("sharing-person", index))
                    .when(writable, |el| {
                        el.stop(self.stops.get(("sharing-person", index), cx), &t)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.writable() || this.pending.is_some() {
                            return;
                        }
                        this.principal
                            .update(cx, |input, cx| input.set(principal.clone(), 0, cx));
                        this.rights = RIGHTS
                            .iter()
                            .map(|r| ((*r).into(), rights.get(*r) == Some(&true)))
                            .collect();
                        cx.notify();
                    }))
                },
            ));
            if writable && self.pending.is_none() {
                page = page
                    .child(div().child(t!("jmap-sharing-principal")))
                    .child(
                        div()
                            .p(dp(10.))
                            .border_1()
                            .border_color(t.border)
                            .rounded(dp(8.))
                            .child(self.principal.clone()),
                    )
                    .children(RIGHTS.iter().enumerate().map(|(index, right)| {
                        let right = *right;
                        let enabled = mailbox.my_rights.get(right) == Some(&true);
                        let checked = self.rights.get(right) == Some(&true);
                        button(
                            &t,
                            ButtonKind::Ghost,
                            &format!("{} {}", if checked { "☑" } else { "☐" }, right_label(right)),
                            None,
                        )
                        .id(("sharing-right", index))
                        .when(enabled, |el| {
                            el.stop(self.stops.get(("sharing-right", index), cx), &t)
                        })
                        .when(!enabled, |el| el.opacity(crate::theme::DISABLED))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if enabled && this.writable() && this.pending.is_none() {
                                let v = this.rights.entry(right.into()).or_default();
                                *v = !*v;
                                cx.notify();
                            }
                        }))
                    }))
                    .child(
                        div()
                            .flex()
                            .gap(dp(8.))
                            .child(
                                self.control(&t, "sharing-save", t!("jmap-sharing-save"), true, cx)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.propose(false, cx)),
                                    ),
                            )
                            .child(
                                self.control(
                                    &t,
                                    "sharing-revoke",
                                    t!("jmap-sharing-revoke"),
                                    true,
                                    cx,
                                )
                                .on_click(cx.listener(|this, _, _, cx| this.propose(true, cx))),
                            ),
                    );
            }
        }
        let confirmation = self.pending.clone();
        div()
            .id("jmap-sharing")
            .key_context("Settings")
            .size_full()
            .bg(t.surface)
            .text_color(t.text)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .pt(dp(52.))
            .px(dp(28.))
            .pb(dp(24.))
            .track_focus(&self.focus)
            .on_action(
                cx.listener(|this, _: &settings_keys::FocusNext, window, cx| {
                    if !this.busy {
                        crate::ui::set_keyboard_focus(true);
                        window.focus_next(cx);
                    }
                }),
            )
            .on_action(
                cx.listener(|this, _: &settings_keys::FocusPrev, window, cx| {
                    if !this.busy {
                        crate::ui::set_keyboard_focus(true);
                        window.focus_prev(cx);
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(14.))
                    .size_full()
                    .child(
                        div()
                            .text_size(dp(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("jmap-sharing-title")),
                    )
                    .when_some(self.note.clone(), |el, note| {
                        el.child(div().text_color(t.text2).child(note))
                    })
                    .when(self.busy, |el| el.child(t!("jmap-sharing-working")))
                    .child(
                        div()
                            .id("sharing-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .when(confirmation.is_none(), |el| el.child(page)),
                    )
                    .when_some(confirmation, |el, pending| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(dp(10.))
                                .child(if pending.rights.is_none() {
                                    t!(
                                        "jmap-sharing-confirm-revoke",
                                        principal = &pending.principal
                                    )
                                } else {
                                    t!("jmap-sharing-confirm-save", principal = &pending.principal)
                                })
                                .children(
                                    pending
                                        .rights
                                        .as_ref()
                                        .into_iter()
                                        .flat_map(|r| r.iter())
                                        .map(|(r, granted)| {
                                            div().child(format!(
                                                "{} {}",
                                                if *granted { "☑" } else { "☐" },
                                                right_label(r)
                                            ))
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap(dp(8.))
                                        .child(
                                            self.control(
                                                &t,
                                                "sharing-cancel",
                                                t!("jmap-sharing-cancel"),
                                                true,
                                                cx,
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    if !this.busy {
                                                        this.pending = None;
                                                        cx.notify();
                                                    }
                                                }),
                                            ),
                                        )
                                        .child(
                                            self.control(
                                                &t,
                                                "sharing-confirm",
                                                t!("jmap-sharing-confirm"),
                                                true,
                                                cx,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| this.apply(cx))),
                                        ),
                                ),
                        )
                    })
                    .child(
                        self.control(
                            &t,
                            "sharing-refresh",
                            t!("jmap-sharing-refresh"),
                            self.pending.is_none(),
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.busy && this.pending.is_none() {
                                this.reload(cx);
                            }
                        })),
                    ),
            )
            .relative()
            .when(self.busy, |el| {
                el.child(div().absolute().inset_0().occlude())
            })
    }
}
