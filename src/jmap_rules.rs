//! Account-scoped server rules. Keychain access and JMAP calls stay on the worker.
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, FontWeight, SharedString, Stateful, Window,
    WindowAppearance, WindowBounds, WindowOptions, div, prelude::*, size,
};

use super::settings_keys::{self, Keyed, Stops};
use crate::input::TextInput;
use crate::jmap::{
    Client,
    settings::{Quota, VacationResponse},
    sieve::SieveScript,
};
use crate::settings::AccountRef;
use crate::theme::Theme;
use crate::ui::{ButtonKind, button, dp};

#[path = "jmap_rules/builder.rs"]
mod builder;
#[path = "jmap_rules/editor.rs"]
mod editor;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Scripts,
    Vacation,
    Quota,
}

pub(crate) fn open(account: AccountRef, cx: &mut App) {
    let (display, bounds) = crate::popup::over_main_window(
        size(crate::ui::to_screen(780.), crate::ui::to_screen(690.)),
        cx,
    );
    let opened = cx.open_window_sync(
        WindowOptions {
            window_min_size: Some(size(crate::ui::to_screen(580.), crate::ui::to_screen(470.))),
            ..crate::ui::app_window(
                t!("jmap-rules-title"),
                WindowBounds::Windowed(bounds),
                display,
                18.,
            )
        },
        |window, cx| {
            let rules = cx.new(|cx| Rules::new(account, cx));
            let weak = rules.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |this, cx| {
                    if this.busy {
                        return false;
                    }
                    if this.dirty(cx) {
                        this.confirm_discard = true;
                        this.close_after_discard = true;
                        window.focus(&this.stops.handle("rules-cancel", cx), cx);
                        cx.notify();
                        false
                    } else {
                        true
                    }
                })
                .unwrap_or(true)
            });
            rules
        },
    );
    if opened.is_err() {
        log::error!("Could not open JMAP server settings");
    }
}

enum ScriptSave {
    Saved(SieveScript, String),
    Invalid,
    Conflict,
}

struct Rules {
    account: AccountRef,
    page: Page,
    busy: bool,
    capabilities: Option<crate::jmap::Capabilities>,
    builder: Option<Entity<builder::Builder>>,
    note: Option<SharedString>,
    failed: bool,
    scripts: Vec<SieveScript>,
    selected: Option<SieveScript>,
    editing: bool,
    original_name: String,
    original_source: String,
    name: Entity<TextInput>,
    source: Entity<editor::Editor>,
    vacation: Option<VacationResponse>,
    original_message: String,
    enabled: bool,
    message: Entity<editor::Editor>,
    quotas: Vec<Quota>,
    confirm_delete: bool,
    confirm_discard: bool,
    close_after_discard: bool,
    busy_focus: FocusHandle,
    stops: Stops,
}

impl Rules {
    fn new(account: AccountRef, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            let t = Theme::of(false);
            let mut input = TextInput::translated(cx, || t!("jmap-rules-name"), t.text3, t.violet);
            input.tab_moves_focus();
            input
        });
        let mut this = Self {
            account,
            page: Page::Scripts,
            busy: false,
            capabilities: None,
            builder: None,
            note: None,
            failed: false,
            scripts: Vec::new(),
            selected: None,
            editing: false,
            original_name: String::new(),
            original_source: String::new(),
            name,
            source: cx.new(|cx| editor::Editor::new(true, cx)),
            vacation: None,
            original_message: String::new(),
            enabled: false,
            message: cx.new(|cx| editor::Editor::new(false, cx)),
            quotas: Vec::new(),
            confirm_delete: false,
            confirm_discard: false,
            close_after_discard: false,
            busy_focus: cx.focus_handle(),
            stops: Stops::new(),
        };
        this.load_capabilities(cx);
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
        self.failed = false;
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
                        // Server errors may contain private script or response text.
                        this.failed = true;
                        this.note = Some(t!("jmap-rules-error"));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn supported(&self, page: Page) -> bool {
        self.capabilities.as_ref().is_some_and(|c| match page {
            Page::Scripts => c.sieve,
            Page::Vacation => c.vacation,
            Page::Quota => c.quota,
        })
    }

    fn load_capabilities(&mut self, cx: &mut Context<Self>) {
        self.run(
            cx,
            |client| {
                let capabilities = client.capabilities()?;
                let quotas = if capabilities.quota {
                    client.quotas().unwrap_or_default()
                } else {
                    Vec::new()
                };
                Ok((capabilities, quotas))
            },
            |this, (capabilities, quotas), cx| {
                this.capabilities = Some(capabilities);
                this.quotas = quotas;
                if this.supported(this.page) {
                    this.reload(cx);
                }
            },
        );
    }

    fn script_source(&mut self, cx: &mut Context<Self>) -> Option<String> {
        if let Some(builder) = &self.builder {
            match builder.read(cx).source(cx) {
                Ok(source) => Some(source),
                Err(note) => {
                    self.note = Some(note);
                    self.failed = true;
                    cx.notify();
                    None
                }
            }
        } else {
            Some(self.source.read(cx).text(cx))
        }
    }

    fn new_visual(&mut self, cx: &mut Context<Self>) {
        self.edit(None, String::new(), cx);
        let extensions = self
            .capabilities
            .as_ref()
            .map(|c| c.sieve_extensions.clone())
            .unwrap_or_default();
        self.builder = Some(cx.new(|cx| builder::Builder::new(extensions, cx)));
        cx.notify();
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if self.capabilities.is_none() {
            self.load_capabilities(cx);
            return;
        }
        if !self.supported(self.page) {
            return;
        }
        match self.page {
            Page::Scripts => self.run(
                cx,
                |client| client.sieve_scripts(),
                |this, scripts, _| this.scripts = scripts,
            ),
            Page::Vacation => self.run(
                cx,
                |client| {
                    let vacation = client.vacation_response()?;
                    let message = vacation.text_body.clone().unwrap_or_else(|| {
                        nimbra_core::signature::to_text(vacation.html_body.as_deref().unwrap_or(""))
                    });
                    Ok((vacation, message))
                },
                |this, (vacation, message), cx| {
                    if !editor::fits(&message, 1) {
                        this.failed = true;
                        this.note = Some(t!("jmap-rules-too-large"));
                        this.vacation = None;
                        return;
                    }
                    this.enabled = vacation.is_enabled;
                    this.message
                        .update(cx, |editor, cx| editor.set(&message, cx));
                    this.original_message = message;
                    this.vacation = Some(vacation);
                },
            ),
            Page::Quota => self.run(
                cx,
                |client| client.quotas(),
                |this, quotas, _| this.quotas = quotas,
            ),
        }
    }

    fn dirty(&self, cx: &App) -> bool {
        match self.page {
            Page::Scripts => {
                self.editing
                    && (self.name.read(cx).text() != self.original_name
                        || self.builder.as_ref().map_or_else(
                            || self.source.read(cx).text(cx) != self.original_source,
                            |builder| builder.read(cx).dirty(cx),
                        ))
            }
            Page::Vacation => self.vacation.as_ref().is_some_and(|v| {
                v.is_enabled != self.enabled
                    || self.original_message != self.message.read(cx).text(cx)
            }),
            Page::Quota => false,
        }
    }

    fn edit(&mut self, script: Option<SieveScript>, source: String, cx: &mut Context<Self>) {
        self.builder = None;
        self.original_name = script.as_ref().map(|s| s.name.clone()).unwrap_or_default();
        self.original_source = source.clone();
        self.name
            .update(cx, |input, cx| input.set(self.original_name.clone(), 0, cx));
        self.source.update(cx, |editor, cx| editor.set(&source, cx));
        self.selected = script;
        self.editing = true;
        self.note = None;
        cx.notify();
    }

    fn save_script(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).text();
        if name.trim().is_empty() {
            self.note = Some(t!("jmap-rules-name-required"));
            self.failed = true;
            cx.notify();
            return;
        }
        let Some(source) = self.script_source(cx) else {
            return;
        };
        if !editor::fits(&source, 1) {
            self.note = Some(t!("jmap-rules-too-large"));
            self.failed = true;
            cx.notify();
            return;
        }
        let selected = self.selected.clone();
        let original_source = self.original_source.clone();
        let original_name = self.original_name.clone();
        self.run(
            cx,
            move |client| {
                if let Some(script) = &selected {
                    let current = client.sieve_script(&script.id)?;
                    if current.source != original_source || current.script.name != original_name {
                        return Ok(ScriptSave::Conflict);
                    }
                }
                let valid = client.validate_sieve(&source)?;
                if !valid.is_valid() {
                    return Ok(ScriptSave::Invalid);
                }
                let script = if let Some(mut script) = selected {
                    client.update_sieve(&script.id, &name, &source)?;
                    script.name = name;
                    script
                } else {
                    client.create_sieve(&name, &source)?
                };
                Ok(ScriptSave::Saved(script, source))
            },
            |this, saved, cx| {
                if let ScriptSave::Saved(script, source) = saved {
                    this.scripts.retain(|s| s.id != script.id);
                    this.scripts.push(script.clone());
                    // Preserve any input that arrived while the request was in flight.
                    if let Some(builder) = &this.builder
                        && builder.read(cx).source(cx).as_ref() == Ok(&source)
                    {
                        builder.update(cx, |builder, cx| builder.mark_saved(cx));
                    }
                    this.original_name = script.name.clone();
                    this.original_source = source;
                    this.selected = Some(script);
                    this.note = Some(t!("jmap-rules-saved"));
                } else {
                    this.failed = true;
                    this.note = Some(match saved {
                        ScriptSave::Conflict => t!("jmap-rules-conflict"),
                        _ => t!("jmap-rules-invalid"),
                    });
                }
            },
        );
    }

    fn save_vacation(&mut self, cx: &mut Context<Self>) {
        let Some(vacation) = self.vacation.clone() else {
            return;
        };
        let text = self.message.read(cx).text(cx);
        let original_message = self.original_message.clone();
        let enabled = self.enabled;
        self.run(
            cx,
            move |client| {
                if client.vacation_response()? != vacation {
                    return Ok(None);
                }
                let vacation = vacation_draft(vacation, enabled, &text, &original_message);
                client.set_vacation_response(&vacation)?;
                Ok(Some((vacation, text)))
            },
            |this, saved, _| {
                let Some((vacation, text)) = saved else {
                    this.failed = true;
                    this.note = Some(t!("jmap-rules-conflict"));
                    return;
                };
                this.vacation = Some(vacation);
                this.original_message = text;
                this.note = Some(t!("jmap-rules-saved"));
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

    fn scripts(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if !self.editing {
            return div()
                .flex()
                .flex_col()
                .gap(dp(12.))
                .child(
                    self.control(
                        t,
                        "script-new",
                        t!("jmap-rules-new"),
                        self.supported(Page::Scripts),
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.busy {
                            this.new_visual(cx);
                        }
                    })),
                )
                .child(
                    self.control(
                        t,
                        "script-new-source",
                        t!("jmap-rules-new-source"),
                        self.supported(Page::Scripts),
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.busy {
                            this.edit(None, String::new(), cx);
                        }
                    })),
                )
                .when(
                    self.scripts.is_empty() && !self.busy && !self.failed,
                    |el| el.child(t!("jmap-rules-empty")),
                )
                .children(self.scripts.iter().enumerate().map(|(index, script)| {
                    let script = script.clone();
                    button(t, ButtonKind::Ghost, &script.name, None)
                        .id(("script", index))
                        .stop(self.stops.get(("script", index), cx), t)
                        .w_full()
                        .justify_between()
                        .when(script.is_active, |el| {
                            el.child(crate::ui::meta(t!("jmap-rules-active"), t.mint))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.busy {
                                return;
                            }
                            let id = script.id.clone();
                            this.run(
                                cx,
                                move |client| client.sieve_script(&id),
                                |this, content, cx| {
                                    if !editor::fits(&content.source, 1) {
                                        this.failed = true;
                                        this.note = Some(t!("jmap-rules-too-large"));
                                        return;
                                    }
                                    this.edit(Some(content.script), content.source, cx)
                                },
                            );
                        }))
                }))
                .into_any_element();
        }
        let selected = self.selected.clone();
        let active = selected.as_ref().is_some_and(|s| s.is_active);
        div()
            .flex()
            .flex_col()
            .gap(dp(12.))
            .child(
                div()
                    .p(dp(10.))
                    .border_1()
                    .border_color(t.border)
                    .rounded(dp(8.))
                    .child(self.name.clone()),
            )
            .when(!active && self.scripts.iter().any(|s| s.is_active), |el| {
                el.child(crate::ui::meta(t!("jmap-rules-replaces-active"), t.rose))
            })
            .when(active, |el| {
                el.child(crate::ui::meta(t!("jmap-rules-active-save"), t.text2))
            })
            .when_some(self.builder.clone(), |el, builder| el.child(builder))
            .when(self.builder.is_none(), |el| {
                el.child(
                    div()
                        .h(dp(265.))
                        .border_1()
                        .border_color(t.border)
                        .rounded(dp(8.))
                        .child(self.source.clone()),
                )
            })
            .when(self.builder.is_some(), |el| {
                el.child(
                    self.control(t, "script-source", t!("jmap-rules-edit-source"), true, cx)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.busy {
                                return;
                            }
                            if let Some(source) = this.script_source(cx) {
                                this.source.update(cx, |editor, cx| editor.set(&source, cx));
                                this.builder = None;
                                cx.notify();
                            }
                        })),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(dp(8.))
                    .child(
                        self.control(t, "script-save", t!("jmap-rules-save"), true, cx)
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.busy {
                                    this.save_script(cx);
                                }
                            })),
                    )
                    .child(
                        self.control(t, "script-validate", t!("jmap-rules-validate"), true, cx)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let Some(source) = this.script_source(cx) else {
                                    return;
                                };
                                this.run(
                                    cx,
                                    move |client| client.validate_sieve(&source),
                                    |this, result, _| {
                                        this.failed = !result.is_valid();
                                        this.note = Some(if result.is_valid() {
                                            t!("jmap-rules-valid")
                                        } else {
                                            t!("jmap-rules-invalid")
                                        });
                                    },
                                );
                            })),
                    )
                    .child(
                        self.control(
                            t,
                            "script-activate",
                            if active {
                                t!("jmap-rules-deactivate")
                            } else {
                                t!("jmap-rules-activate")
                            },
                            selected.is_some(),
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let Some(script) = this.selected.clone() else {
                                return;
                            };
                            if this.dirty(cx) {
                                this.note = Some(t!("jmap-rules-save-first"));
                                this.failed = true;
                                cx.notify();
                                return;
                            }
                            this.run(
                                cx,
                                move |client| {
                                    if active {
                                        client.deactivate_sieve()?;
                                    } else {
                                        client.activate_sieve(&script.id)?;
                                    }
                                    Ok(script.id)
                                },
                                move |this, id, _| {
                                    for script in &mut this.scripts {
                                        script.is_active = !active && script.id == id;
                                    }
                                    if let Some(script) = &mut this.selected {
                                        script.is_active = !active;
                                    }
                                    this.note = Some(t!("jmap-rules-saved"));
                                },
                            );
                        })),
                    )
                    .child(
                        self.control(
                            t,
                            "script-delete",
                            t!("jmap-rules-delete"),
                            selected.is_some() && !active,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            if !this.busy && this.selected.as_ref().is_some_and(|s| !s.is_active) {
                                this.confirm_delete = true;
                                window.focus(&this.stops.handle("rules-cancel", cx), cx);
                                cx.notify();
                            }
                        })),
                    )
                    .child(
                        self.control(t, "script-back", t!("jmap-rules-back"), true, cx)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this.busy {
                                    return;
                                }
                                if this.dirty(cx) {
                                    this.confirm_discard = true;
                                    window.focus(&this.stops.handle("rules-cancel", cx), cx);
                                } else {
                                    this.editing = false;
                                    this.note = None;
                                }
                                cx.notify();
                            })),
                    ),
            )
            .when(active, |el| {
                el.child(crate::ui::meta(t!("jmap-rules-active-delete"), t.text2))
            })
            .into_any_element()
    }
}

fn quota_warning(quota: &Quota) -> bool {
    quota.used >= quota.hard_limit
        || quota.warn_limit.is_some_and(|limit| quota.used >= limit)
        || quota.soft_limit.is_some_and(|limit| quota.used >= limit)
        || (quota.hard_limit > 0
            && u128::from(quota.used) * 100 >= u128::from(quota.hard_limit) * 90)
}

fn vacation_draft(
    mut response: VacationResponse,
    enabled: bool,
    message: &str,
    original_message: &str,
) -> VacationResponse {
    response.is_enabled = enabled;
    if message != original_message {
        response.text_body = Some(message.to_string());
        if response.html_body.is_some() {
            response.html_body = Some(nimbra_core::rich::text_to_html(message));
        }
    }
    response
}

impl Render for Rules {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        if self.busy {
            window.focus(&self.busy_focus, cx);
        }
        let t = Theme::of(matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        self.name.update(cx, |input, _| {
            input.muted = t.text3;
            input.accent = t.violet;
        });
        let mut page = div().flex().flex_col().gap(dp(16.));
        match self.page {
            Page::Scripts => page = page.child(self.scripts(&t, cx)),
            Page::Vacation => {
                page = page
                    .child(
                        self.control(
                            &t,
                            "vacation-enabled",
                            if self.enabled {
                                t!("jmap-rules-vacation-on")
                            } else {
                                t!("jmap-rules-vacation-off")
                            },
                            self.vacation.is_some(),
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.busy && this.vacation.is_some() {
                                this.enabled = !this.enabled;
                                cx.notify();
                            }
                        })),
                    )
                    .child(div().child(t!("jmap-rules-message")))
                    .when(self.vacation.is_some(), |el| {
                        el.child(
                            div()
                                .h(dp(280.))
                                .border_1()
                                .border_color(t.border)
                                .rounded(dp(8.))
                                .child(self.message.clone()),
                        )
                    })
                    .child(
                        self.control(
                            &t,
                            "vacation-save",
                            t!("jmap-rules-save"),
                            self.vacation.is_some(),
                            cx,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if !this.busy {
                                this.save_vacation(cx);
                            }
                        })),
                    );
            }
            Page::Quota => {
                page = page
                    .when(self.quotas.is_empty() && !self.busy && !self.failed, |el| {
                        el.child(t!("jmap-rules-quota-empty"))
                    })
                    .children(self.quotas.iter().map(|quota| {
                        div()
                            .flex()
                            .flex_col()
                            .gap(dp(8.))
                            .pb(dp(16.))
                            .border_b_1()
                            .border_color(t.border)
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(quota.name.clone()),
                            )
                            .child(t!(
                                "jmap-rules-quota-usage",
                                used = quota.used.to_string(),
                                limit = quota.hard_limit.to_string(),
                                unit = &quota.resource_type
                            ))
                            .child(crate::ui::meta(
                                t!("jmap-rules-quota-scope", scope = &quota.scope),
                                t.text2,
                            ))
                    }));
            }
        }
        if self.capabilities.is_some() && !self.supported(self.page) {
            page = div().child(t!("jmap-rules-unsupported"));
        }
        div()
            .id("jmap-rules")
            .key_context("Settings")
            .size_full()
            .bg(t.surface)
            .text_color(t.text)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .pt(dp(52.))
            .px(dp(28.))
            .pb(dp(24.))
            .track_focus(&self.busy_focus)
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
                    .gap(dp(18.))
                    .size_full()
                    .child(
                        div()
                            .text_size(dp(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("jmap-rules-title")),
                    )
                    .child(crate::ui::meta(self.account.email.clone(), t.text2))
                    .child(
                        div().flex().flex_wrap().gap(dp(8.)).children(
                            [
                                (Page::Scripts, "rules-scripts", t!("jmap-rules-scripts")),
                                (Page::Vacation, "rules-vacation", t!("jmap-rules-vacation")),
                                (Page::Quota, "rules-quota", t!("jmap-rules-quota")),
                            ]
                            .into_iter()
                            .map(|(page, id, label)| {
                                self.control(&t, id, label, !self.busy, cx)
                                    .when(self.page == page, |el| el.bg(t.selected))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.busy
                                            || this.confirm_delete
                                            || this.confirm_discard
                                            || this.page == page
                                        {
                                            return;
                                        }
                                        if this.dirty(cx) {
                                            this.note = Some(t!("jmap-rules-unsaved"));
                                            this.failed = true;
                                            cx.notify();
                                            return;
                                        }
                                        this.page = page;
                                        this.editing = false;
                                        this.reload(cx);
                                    }))
                            }),
                        ),
                    )
                    .when(self.busy, |el| {
                        el.child(crate::ui::meta(t!("jmap-rules-working"), t.text2))
                    })
                    .when_some(self.note.clone(), |el, note| {
                        el.child(
                            div()
                                .text_color(if self.failed { t.rose } else { t.text2 })
                                .child(note),
                        )
                    })
                    .children(self.quotas.iter().filter(|quota| quota_warning(quota)).map(
                        |quota| {
                            div().text_color(t.rose).child(t!(
                                "jmap-rules-quota-warning",
                                name = &quota.name,
                                remaining = quota.hard_limit.saturating_sub(quota.used).to_string(),
                                unit = &quota.resource_type
                            ))
                        },
                    ))
                    .child(
                        div()
                            .id("rules-page")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .when(!self.confirm_delete && !self.confirm_discard, |el| {
                                el.child(page)
                            }),
                    )
                    .when(self.confirm_delete || self.confirm_discard, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(dp(10.))
                                .p(dp(12.))
                                .bg(t.raised)
                                .rounded(dp(8.))
                                .child(if self.confirm_delete {
                                    t!(
                                        "jmap-rules-delete-question",
                                        name = self
                                            .selected
                                            .as_ref()
                                            .map(|s| s.name.as_str())
                                            .unwrap_or("")
                                    )
                                } else {
                                    t!("jmap-rules-discard-question")
                                })
                                .child(
                                    div()
                                        .flex()
                                        .gap(dp(8.))
                                        .child(
                                            self.control(
                                                &t,
                                                "rules-cancel",
                                                t!("jmap-rules-cancel"),
                                                true,
                                                cx,
                                            )
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.confirm_delete = false;
                                                    this.confirm_discard = false;
                                                    this.close_after_discard = false;
                                                    cx.notify();
                                                }),
                                            ),
                                        )
                                        .child(
                                            self.control(
                                                &t,
                                                "rules-confirm",
                                                if self.confirm_delete {
                                                    t!("jmap-rules-delete")
                                                } else {
                                                    t!("jmap-rules-discard")
                                                },
                                                true,
                                                cx,
                                            )
                                            .on_click(
                                                cx.listener(|this, _, window, cx| {
                                                    if this.busy {
                                                        return;
                                                    }
                                                    if this.confirm_delete {
                                                        let Some(script) = this.selected.clone()
                                                        else {
                                                            return;
                                                        };
                                                        this.confirm_delete = false;
                                                        this.run(
                                                            cx,
                                                            move |client| {
                                                                client.delete_sieve(&script.id)?;
                                                                Ok(script.id)
                                                            },
                                                            |this, id, _| {
                                                                this.scripts.retain(|s| s.id != id);
                                                                this.selected = None;
                                                                this.editing = false;
                                                            },
                                                        );
                                                    } else {
                                                        this.confirm_discard = false;
                                                        this.editing = false;
                                                        this.note = None;
                                                        cx.notify();
                                                        if this.close_after_discard {
                                                            window.remove_window();
                                                        }
                                                    }
                                                }),
                                            ),
                                        ),
                                ),
                        )
                    })
                    .when(!self.editing, |el| {
                        el.child(
                            self.control(&t, "rules-refresh", t!("jmap-rules-refresh"), true, cx)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if this.busy
                                        || this.editing
                                        || this.confirm_delete
                                        || this.confirm_discard
                                    {
                                        return;
                                    }
                                    if this.dirty(cx) {
                                        this.note = Some(t!("jmap-rules-unsaved"));
                                        this.failed = true;
                                        cx.notify();
                                    } else {
                                        this.reload(cx);
                                    }
                                })),
                        )
                    }),
            )
            .relative()
            .when(self.busy, |el| {
                el.child(div().absolute().inset_0().occlude())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{VacationResponse, vacation_draft};

    #[test]
    fn editor_bounds_include_existing_lines_and_the_trailing_line() {
        assert!(super::editor::fits(&"\n".repeat(4095), 1));
        assert!(!super::editor::fits(&"\n".repeat(4096), 1));
        assert!(!super::editor::fits("one\ntwo", 4096));
        assert!(!super::editor::fits(&"a".repeat(1024 * 1024 + 1), 1));
    }

    #[test]
    fn quota_thresholds_are_safe_at_zero_and_u64_limits() {
        let mut quota = super::Quota {
            id: "q".into(),
            name: "Storage".into(),
            resource_type: "octets".into(),
            scope: "account".into(),
            types: Vec::new(),
            used: 89,
            hard_limit: 100,
            warn_limit: None,
            soft_limit: None,
            description: None,
        };
        assert!(!super::quota_warning(&quota));
        quota.used = 90;
        assert!(super::quota_warning(&quota));
        quota.hard_limit = u64::MAX;
        quota.used = u64::MAX - 1;
        assert!(super::quota_warning(&quota));
        quota.hard_limit = 0;
        quota.used = 0;
        assert!(super::quota_warning(&quota));
        quota.hard_limit = 100;
        quota.used = 50;
        quota.warn_limit = Some(50);
        assert!(super::quota_warning(&quota));
        quota.warn_limit = None;
        quota.soft_limit = Some(49);
        assert!(super::quota_warning(&quota));
    }

    #[test]
    fn toggling_preserves_html_only_response_and_schedule() {
        let original = VacationResponse {
            from_date: Some("2026-12-20T00:00:00Z".into()),
            to_date: Some("2026-12-30T00:00:00Z".into()),
            subject: Some("Away".into()),
            html_body: Some("<p><b>Away</b></p>".into()),
            ..Default::default()
        };
        let mut expected = original.clone();
        expected.is_enabled = true;
        assert_eq!(vacation_draft(original, true, "Away", "Away"), expected);
    }

    #[test]
    fn message_changes_replace_both_alternatives_and_preserve_schedule() {
        let original = VacationResponse {
            from_date: Some("2026-12-20T00:00:00Z".into()),
            subject: Some("Away".into()),
            text_body: Some("Old".into()),
            html_body: Some("<p>Old</p>".into()),
            ..Default::default()
        };
        let updated = vacation_draft(original.clone(), true, "<new> & safe\nSecond line", "Old");
        assert_eq!(updated.from_date, original.from_date);
        assert_eq!(updated.subject, original.subject);
        assert_eq!(
            updated.text_body.as_deref(),
            Some("<new> & safe\nSecond line")
        );
        assert_eq!(
            updated.html_body.as_deref(),
            Some("<div>&lt;new&gt; &amp; safe</div><div>Second line</div>")
        );
    }

    #[test]
    fn unchanged_empty_response_does_not_create_body_fields() {
        assert_eq!(
            vacation_draft(VacationResponse::default(), false, "", ""),
            VacationResponse::default()
        );
    }
}
