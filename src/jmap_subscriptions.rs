//! Explicit, account-scoped management of an external HTTPS notification bridge.
use crate::jmap::{
    Client,
    subscriptions::{EncryptionKeys, Installation, Subscription},
};
use crate::{
    app::settings_keys::{self, Keyed, Stops},
    input::TextInput,
    settings::AccountRef,
    theme::Theme,
    ui::{ButtonKind, button, dp},
};
use gpui::{
    App, Div, Entity, FocusHandle, SharedString, Stateful, Window, WindowAppearance, WindowBounds,
    WindowOptions, div, prelude::*, size,
};

pub(crate) fn open(account: AccountRef, cx: &mut App) {
    let (display, bounds) = crate::popup::over_main_window(
        size(crate::ui::to_screen(740.), crate::ui::to_screen(780.)),
        cx,
    );
    if cx
        .open_window_sync(
            WindowOptions {
                window_min_size: Some(size(crate::ui::to_screen(560.), crate::ui::to_screen(540.))),
                ..crate::ui::app_window(
                    t!("jmap-push-title"),
                    WindowBounds::Windowed(bounds),
                    display,
                    18.,
                )
            },
            |_, cx| cx.new(|cx| Bridge::new(account, cx)),
        )
        .is_err()
    {
        log::error!("Could not open push subscriptions");
    }
}

struct Bridge {
    account: AccountRef,
    endpoint: Entity<TextInput>,
    public_key: Entity<TextInput>,
    auth: Entity<TextInput>,
    code: Entity<TextInput>,
    consent: bool,
    busy: bool,
    failed: bool,
    rows: Vec<Subscription>,
    selected: Option<String>,
    revoke: bool,
    note: Option<SharedString>,
    stops: Stops,
    focus: FocusHandle,
}

impl Bridge {
    fn new(account: AccountRef, cx: &mut Context<Self>) -> Self {
        let mut input = |placeholder: fn() -> SharedString, secret| {
            cx.new(|cx| {
                let t = Theme::of(false);
                let mut field = TextInput::translated(cx, placeholder, t.text3, t.violet);
                field.tab_moves_focus();
                field.set_secret(secret);
                field
            })
        };
        let mut this = Self {
            account,
            endpoint: input(|| t!("jmap-push-url"), true),
            public_key: input(|| t!("jmap-push-public"), false),
            auth: input(|| t!("jmap-push-auth"), true),
            code: input(|| t!("jmap-push-code"), true),
            consent: false,
            busy: false,
            failed: false,
            rows: vec![],
            selected: None,
            revoke: false,
            note: None,
            stops: Stops::new(),
            focus: cx.focus_handle(),
        };
        this.reload(cx);
        this
    }

    fn run<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(Client, Installation) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.note = None;
        self.failed = false;
        let account = self.account.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let client = crate::jmap_client(&account)?;
                    let store = nimbra_core::store::Store::open(&account.id)?;
                    let installation = Installation::load(&store)?;
                    work(client, installation)
                })
                .await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(value) => done(this, value, cx),
                    Err(_) => {
                        // Never display/log remote descriptions: they may echo secrets.
                        this.failed = true;
                        this.note = Some(t!("jmap-push-error"));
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
        self.run(
            cx,
            |client, installation| client.push_subscriptions(&installation),
            |this, rows, _| {
                this.rows = rows;
                if !this
                    .rows
                    .iter()
                    .any(|r| Some(&r.id) == this.selected.as_ref())
                {
                    this.selected = None;
                }
            },
        );
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        if self.busy || !self.consent {
            return;
        }
        let endpoint = self.endpoint.read(cx).text();
        let public = self.public_key.read(cx).text();
        let auth = self.auth.read(cx).text();
        let keys = if public.is_empty() && auth.is_empty() {
            Ok(None)
        } else {
            EncryptionKeys::new(public, auth).map(Some)
        };
        let Ok(keys) = keys else {
            self.failed = true;
            self.note = Some(t!("jmap-push-invalid-keys"));
            cx.notify();
            return;
        };
        // Clear consent immediately; a failed/ambiguous request cannot be retried accidentally.
        self.consent = false;
        self.endpoint
            .update(cx, |field, cx| field.set(String::new(), 0, cx));
        self.auth
            .update(cx, |field, cx| field.set(String::new(), 0, cx));
        self.run(
            cx,
            move |client, installation| {
                client.create_push_subscription(&installation, &endpoint, keys.as_ref(), true)
            },
            |this, id, cx| {
                this.selected = Some(id);
                this.reload(cx);
                this.note = Some(t!("jmap-push-created"));
            },
        );
    }

    fn control(
        &self,
        t: &Theme,
        id: &'static str,
        text: SharedString,
        cx: &mut App,
    ) -> Stateful<Div> {
        button(t, ButtonKind::Secondary, &text, None)
            .id(id)
            .when(!self.busy, |el| el.stop(self.stops.get(id, cx), t))
    }
}

impl Render for Bridge {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        let t = Theme::of(matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        if self.busy {
            window.focus(&self.focus, cx);
        }
        for input in [&self.endpoint, &self.public_key, &self.auth, &self.code] {
            input.update(cx, |field, _| {
                field.muted = t.text3;
                field.accent = t.violet;
            });
        }
        div()
            .id("jmap-push")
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
                    .id("push-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(dp(12.))
                    .child(div().text_size(dp(22.)).child(t!("jmap-push-title")))
                    .child(self.account.email.clone())
                    .child(t!("jmap-push-prerequisites"))
                    .when_some(self.note.clone(), |el, note| {
                        el.child(
                            div()
                                .text_color(if self.failed { t.rose } else { t.text2 })
                                .child(note),
                        )
                    })
                    .when(self.busy, |el| el.child(t!("jmap-push-working")))
                    .child(
                        self.control(&t, "push-refresh", t!("jmap-push-refresh"), cx)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.busy {
                                    this.reload(cx);
                                }
                            })),
                    )
                    .when(self.rows.is_empty(), |el| el.child(t!("jmap-push-empty")))
                    .children(self.rows.iter().enumerate().map(|(index, row)| {
                        let id = row.id.clone();
                        button(
                            &t,
                            ButtonKind::Ghost,
                            &t!(
                                "jmap-push-row",
                                id = &row.id,
                                expires = row
                                    .expires
                                    .clone()
                                    .map(SharedString::from)
                                    .unwrap_or_else(|| t!("jmap-push-no-expiry"))
                            ),
                            None,
                        )
                        .id(("push-row", index))
                        .stop(self.stops.get(("push-row", index), cx), &t)
                        .when(self.selected.as_ref() == Some(&row.id), |el| {
                            el.bg(t.selected)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.busy {
                                this.selected = Some(id.clone());
                                this.revoke = false;
                                this.code
                                    .update(cx, |field, cx| field.set(String::new(), 0, cx));
                                cx.notify();
                            }
                        }))
                    }))
                    .when(self.selected.is_some(), |el| {
                        el.child(t!("jmap-push-code"))
                            .child(div().h(dp(36.)).child(self.code.clone()))
                            .child(
                                self.control(&t, "push-verify", t!("jmap-push-verify"), cx)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if this.busy {
                                            return;
                                        }
                                        let Some(id) = this.selected.clone() else {
                                            return;
                                        };
                                        let code = this.code.read(cx).text();
                                        this.code.update(cx, |field, cx| {
                                            field.set(String::new(), 0, cx)
                                        });
                                        this.run(
                                            cx,
                                            move |client, installation| {
                                                client.verify_push_subscription(
                                                    &installation,
                                                    &id,
                                                    &code,
                                                )
                                            },
                                            |this, _, _| this.note = Some(t!("jmap-push-verified")),
                                        );
                                    })),
                            )
                            .child(
                                self.control(&t, "push-revoke", t!("jmap-push-revoke"), cx)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if !this.busy {
                                            this.revoke = true;
                                            cx.notify();
                                        }
                                    })),
                            )
                    })
                    .when(self.revoke, |el| {
                        el.child(t!("jmap-push-revoke-question"))
                            .child(
                                self.control(&t, "push-cancel", t!("jmap-push-cancel"), cx)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.revoke = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                self.control(
                                    &t,
                                    "push-confirm",
                                    t!("jmap-push-confirm-revoke"),
                                    cx,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if this.busy {
                                            return;
                                        }
                                        let Some(id) = this.selected.clone() else {
                                            return;
                                        };
                                        this.revoke = false;
                                        this.run(
                                            cx,
                                            move |client, installation| {
                                                client.revoke_push_subscription(&installation, &id)
                                            },
                                            |this, _, cx| {
                                                this.selected = None;
                                                this.reload(cx);
                                            },
                                        );
                                    },
                                )),
                            )
                    })
                    .child(div().mt(dp(12.)).child(t!("jmap-push-register")))
                    .child(t!("jmap-push-url"))
                    .child(div().h(dp(36.)).child(self.endpoint.clone()))
                    .child(t!("jmap-push-encryption"))
                    .child(t!("jmap-push-public"))
                    .child(div().h(dp(36.)).child(self.public_key.clone()))
                    .child(t!("jmap-push-auth"))
                    .child(div().h(dp(36.)).child(self.auth.clone()))
                    .child(
                        self.control(
                            &t,
                            "push-consent",
                            if self.consent {
                                t!("jmap-push-consented")
                            } else {
                                t!("jmap-push-consent")
                            },
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.busy {
                                this.consent = !this.consent;
                                cx.notify();
                            }
                        })),
                    )
                    .child(
                        self.control(&t, "push-create", t!("jmap-push-create"), cx)
                            .when(!self.consent, |el| el.opacity(crate::theme::DISABLED))
                            .on_click(cx.listener(|this, _, _, cx| this.create(cx))),
                    ),
            )
            .relative()
            .when(self.busy, |el| {
                el.child(div().absolute().inset_0().occlude())
            })
    }
}
