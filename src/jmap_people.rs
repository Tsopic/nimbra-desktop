//! Account-scoped JMAP contacts and agenda. Credentials and network work stay on
//! the background executor; these windows hold no persistent plaintext cache.
#[path = "jmap_people/model.rs"]
mod model;

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent, Render,
    SharedString, Task, Window, WindowAppearance, WindowBounds, WindowOptions, div, prelude::*,
    size,
};
use serde_json::{Value, json};

use super::settings_keys::{self, Keyed, Stops};
use crate::input::TextInput;
use crate::theme::Theme;
use crate::ui::{ButtonKind, button, dp};
use model::{Folder, LIMIT, Record, first_property, text};

pub(crate) fn open(account: crate::settings::AccountRef, calendar: bool, cx: &mut App) {
    cx.defer(move |cx| {
        let title = if calendar {
            t!("jmap-people-agenda")
        } else {
            t!("jmap-people-contacts")
        };
        let (display, bounds) = crate::popup::over_main_window(
            size(crate::ui::to_screen(920.), crate::ui::to_screen(680.)),
            cx,
        );
        let _ = cx.open_window_sync(
            WindowOptions {
                window_min_size: Some(size(crate::ui::to_screen(760.), crate::ui::to_screen(520.))),
                ..crate::ui::app_window(title, WindowBounds::Windowed(bounds), display, 16.)
            },
            move |window, cx| {
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    let seen = generation(&account.id, cx);
                    let mut view = People {
                        account,
                        calendar,
                        folders: Vec::new(),
                        folder: None,
                        rows: Vec::new(),
                        selected: None,
                        editor: None,
                        confirming: false,
                        busy: false,
                        error: None,
                        notice: None,
                        limited: false,
                        loaded: false,
                        focus,
                        stops: Stops::new(),
                        list_stops: Stops::new(),
                        seen,
                        stale: false,
                        _live: watch(cx),
                    };
                    view.refresh(cx);
                    view
                })
            },
        );
    });
}

/// How often the open window looks at the main connection's collaboration generation: an
/// atomic read, no network. Changes within one look coalesce into one reload.
const LIVE_LOOK: Duration = Duration::from_secs(2);

fn connection(account: &str, cx: &App) -> Option<std::sync::Arc<crate::mail::Client>> {
    crate::main_window(cx)?
        .read(cx)
        .ok()?
        .client_for(Some(account))
}

/// Bumped by the main connection when Contacts or Calendar data changes on the server, and
/// when its push stream reconnects (changes may have been missed). `None` while the
/// account has no running connection.
fn generation(account: &str, cx: &App) -> Option<u64> {
    connection(account, cx).map(|client| client.collaboration_generation())
}

/// A new connection (after a reconnect or an account switch) restarts its count, so any
/// difference is a change. No connection says nothing.
fn live_changed(seen: Option<u64>, now: Option<u64>) -> bool {
    now.is_some() && seen != now
}

fn watch(cx: &mut Context<People>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(LIVE_LOOK).await;
            if this.update(cx, |this, cx| this.look(cx)).is_err() {
                break;
            }
        }
    })
}

fn appearance(cx: &App) -> Theme {
    let dark = crate::main_window(cx)
        .and_then(|handle| handle.read(cx).ok().map(|main| main.dark))
        .unwrap_or_else(|| {
            matches!(
                cx.window_appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            )
        });
    Theme::of(dark)
}

struct Snapshot {
    folders: Vec<Folder>,
    folder: Option<String>,
    rows: Vec<Record>,
    limited: bool,
}

fn load(
    client: &crate::jmap::Client,
    calendar: bool,
    wanted: Option<String>,
) -> anyhow::Result<Snapshot> {
    let folders: Vec<Folder> = if calendar {
        client
            .calendars()?
            .into_iter()
            .filter(|c| c.my_rights.may_read_items)
            .map(|c| Folder {
                id: c.id,
                name: c.name,
                writable: c.my_rights.may_write_all || c.my_rights.may_write_own,
            })
            .collect()
    } else {
        client
            .address_books()?
            .into_iter()
            .filter(|b| b.my_rights.may_read)
            .map(|b| Folder {
                id: b.id,
                name: b.name,
                writable: b.my_rights.may_write,
            })
            .collect()
    };
    let folder = wanted
        .filter(|id| folders.iter().any(|f| f.id == *id))
        .or_else(|| folders.first().map(|f| f.id.clone()));
    let values: Vec<Value> = if folder.is_none() {
        Vec::new()
    } else if calendar {
        let (after, before) = model::agenda_range();
        client
            .agenda_in_calendar(folder.as_deref(), &after, &before, LIMIT + 1)?
            .into_iter()
            .map(serde_json::to_value)
            .collect::<Result<_, _>>()?
    } else {
        client
            .contact_cards(folder.as_deref(), LIMIT + 1)?
            .into_iter()
            .map(serde_json::to_value)
            .collect::<Result<_, _>>()?
    };
    let limited = values.len() > LIMIT;
    let mut rows: Vec<Record> = values
        .into_iter()
        .take(LIMIT)
        .filter(|value| {
            !calendar
                || folder
                    .as_ref()
                    .is_some_and(|id| value["calendarIds"][id].as_bool() == Some(true))
        })
        .map(|value| {
            let detail = if calendar {
                event_when(&value)
            } else {
                first_property(&value, "emails", "address")
            };
            Record {
                id: text(&value, "id"),
                title: model::title(&value, calendar),
                detail,
                value,
            }
        })
        .collect();
    if !calendar {
        rows.sort_by_key(|r| r.title.to_lowercase());
    }
    Ok(Snapshot {
        folders,
        folder,
        rows,
        limited,
    })
}

fn event_when(value: &Value) -> String {
    let start = text(value, "start");
    let zone = text(value, "timeZone");
    if value["showWithoutTime"].as_bool() == Some(true) {
        return start.split('T').next().unwrap_or(&start).to_owned();
    }
    // Keep the event's zone beside its wall time; never silently treat it as local.
    format!(
        "{} · {}",
        start.replace('T', " "),
        if zone.is_empty() {
            t!("jmap-people-floating").to_string()
        } else {
            zone
        }
    )
}

struct Editor {
    original: Option<Record>,
    fields: Vec<(&'static str, Entity<TextInput>)>,
}

#[derive(Clone)]
enum Action {
    Refresh,
    Folder(String),
    Select(String),
    New,
    Edit,
    Cancel,
    Save,
    AskDelete,
    Delete,
}

enum Write {
    Create { folder: String, document: Value },
    Update { id: String, patch: Value },
    Delete(String),
}

struct People {
    account: crate::settings::AccountRef,
    calendar: bool,
    folders: Vec<Folder>,
    folder: Option<String>,
    rows: Vec<Record>,
    selected: Option<String>,
    editor: Option<Editor>,
    confirming: bool,
    busy: bool,
    error: Option<SharedString>,
    notice: Option<SharedString>,
    limited: bool,
    loaded: bool,
    focus: FocusHandle,
    stops: Stops,
    list_stops: Stops,
    /// The collaboration generation the shown list includes.
    seen: Option<u64>,
    /// The server changed while the list could not be replaced (editing, confirming a
    /// delete, or busy): it reloads once that ends, never under an open edit.
    stale: bool,
    _live: Task<()>,
}

impl People {
    fn look(&mut self, cx: &mut Context<Self>) {
        let now = generation(&self.account.id, cx);
        if live_changed(self.seen, now) {
            self.seen = now;
            self.stale = true;
            cx.notify();
        }
        if self.stale {
            self.refresh(cx);
        }
    }

    fn picked(&self) -> Option<&Record> {
        self.rows
            .iter()
            .find(|r| Some(&r.id) == self.selected.as_ref())
    }

    fn writable(&self) -> bool {
        self.folders
            .iter()
            .any(|f| Some(&f.id) == self.folder.as_ref() && f.writable)
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.editor.is_some() || self.confirming {
            return;
        }
        // Whatever changed before this load starts is in it.
        self.seen = generation(&self.account.id, cx).or(self.seen);
        self.stale = false;
        self.busy = true;
        self.error = None;
        let live = connection(&self.account.id, cx);
        let calendar = self.calendar;
        let folder = self.folder.clone();
        let task = cx.background_executor().spawn(async move {
            let client = live
                .as_ref()
                .and_then(|c| c.as_jmap())
                .ok_or_else(|| anyhow::anyhow!("Account disconnected"))?;
            load(client, calendar, folder)
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                match result {
                    Ok(snapshot) => {
                        this.folders = snapshot.folders;
                        this.folder = snapshot.folder;
                        this.rows = snapshot.rows;
                        this.limited = snapshot.limited;
                        this.loaded = true;
                        if !this
                            .rows
                            .iter()
                            .any(|r| Some(&r.id) == this.selected.as_ref())
                        {
                            this.selected = None;
                        }
                    }
                    Err(_) => this.error = Some(t!("jmap-people-load-error")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn edit(&mut self, new: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.writable() {
            return;
        }
        let original = if new { None } else { self.picked().cloned() };
        if !new && original.is_none() {
            return;
        }
        let value = original
            .as_ref()
            .map(|r| r.value.clone())
            .unwrap_or(Value::Null);
        let values = if self.calendar {
            vec![
                ("jmap-people-title", text(&value, "title")),
                (
                    "jmap-people-start",
                    if new {
                        chrono::Utc::now().format("%Y-%m-%dT%H:%M:00").to_string()
                    } else {
                        text(&value, "start")
                    },
                ),
                (
                    "jmap-people-zone",
                    if new {
                        "Etc/UTC".into()
                    } else {
                        text(&value, "timeZone")
                    },
                ),
                (
                    "jmap-people-duration",
                    if new {
                        "PT1H".into()
                    } else {
                        text(&value, "duration")
                    },
                ),
            ]
        } else {
            vec![
                ("jmap-people-name", model::title(&value, false)),
                (
                    "jmap-people-email",
                    first_property(&value, "emails", "address"),
                ),
                (
                    "jmap-people-phone",
                    first_property(&value, "phones", "number"),
                ),
            ]
        };
        let t = appearance(cx);
        let fields: Vec<_> = values
            .into_iter()
            .map(|(key, value)| {
                let field = cx.new(|cx| {
                    let mut input = TextInput::new(cx, "", t.text3, t.violet);
                    input.tab_moves_focus();
                    input.set(value.clone(), value.len(), cx);
                    input
                });
                (key, field)
            })
            .collect();
        if let Some((_, field)) = fields.first() {
            window.focus(&field.read(cx).focus_handle(cx), cx);
        }
        self.editor = Some(Editor { original, fields });
        self.error = None;
        self.notice = None;
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else {
            return;
        };
        let fields: Vec<String> = editor
            .fields
            .iter()
            .map(|(_, f)| f.read(cx).text().trim().to_owned())
            .collect();
        if fields[0].is_empty() {
            self.error = Some(t!("jmap-people-required"));
            cx.notify();
            return;
        }
        let original = editor.original.as_ref().map(|r| &r.value);
        let patch = if self.calendar {
            let time_changed = original
                .is_none_or(|v| text(v, "start") != fields[1] || text(v, "timeZone") != fields[2]);
            if time_changed && !model::valid_start(&fields[1], &fields[2]) {
                self.error = Some(t!("jmap-people-invalid-start"));
                cx.notify();
                return;
            }
            if original.is_none_or(|v| text(v, "duration") != fields[3])
                && !model::valid_duration(&fields[3])
            {
                self.error = Some(t!("jmap-people-invalid-duration"));
                cx.notify();
                return;
            }
            let mut patch = serde_json::Map::new();
            for (key, field) in [("title", 0), ("start", 1), ("timeZone", 2), ("duration", 3)] {
                if original.is_none_or(|v| text(v, key) != fields[field]) {
                    patch.insert(key.into(), json!(fields[field]));
                }
            }
            Value::Object(patch)
        } else {
            if !fields[1].is_empty()
                && (!fields[1].contains('@') || fields[1].chars().any(char::is_whitespace))
            {
                self.error = Some(t!("jmap-people-invalid-email"));
                cx.notify();
                return;
            }
            model::contact_patch(original.unwrap_or(&Value::Null), &fields)
        };
        let write = if let Some(record) = &editor.original {
            if patch.as_object().is_some_and(|p| p.is_empty()) {
                self.editor = None;
                self.error = None;
                cx.notify();
                return;
            }
            Write::Update {
                id: record.id.clone(),
                patch,
            }
        } else {
            let Some(folder) = self.folder.clone() else {
                return;
            };
            let Ok(uid) = model::uid() else {
                self.error = Some(t!("jmap-people-save-error"));
                cx.notify();
                return;
            };
            let document = if self.calendar {
                json!({"@type":"Event", "uid":uid, "title":fields[0], "start":fields[1], "timeZone":fields[2], "duration":fields[3]})
            } else {
                let mut document =
                    json!({"@type":"Card", "version":"1.0", "uid":uid, "name":{"full":fields[0]}});
                if !fields[1].is_empty() {
                    document["emails"] = json!({"nimbra":{"address":fields[1]}});
                }
                if !fields[2].is_empty() {
                    document["phones"] = json!({"nimbra":{"number":fields[2]}});
                }
                document
            };
            Write::Create { folder, document }
        };
        self.write(write, cx);
    }

    fn write(&mut self, write: Write, cx: &mut Context<Self>) {
        self.busy = true;
        self.error = None;
        let live = connection(&self.account.id, cx);
        let calendar = self.calendar;
        let deleted = matches!(write, Write::Delete(_));
        let task = cx.background_executor().spawn(async move {
            let client = live
                .as_ref()
                .and_then(|c| c.as_jmap())
                .ok_or_else(|| anyhow::anyhow!("Account disconnected"))?;
            match write {
                Write::Create { folder, document } => {
                    if calendar {
                        client
                            .create_calendar_event(&folder, &serde_json::from_value(document)?)?;
                    } else {
                        client.create_contact_card(&folder, &serde_json::from_value(document)?)?;
                    }
                }
                Write::Update { id, patch } => {
                    if calendar {
                        client.update_calendar_event(&id, patch)?;
                    } else {
                        client.update_contact_card(&id, patch)?;
                    }
                }
                Write::Delete(id) => {
                    if calendar {
                        client.delete_calendar_event(&id)?;
                    } else {
                        client.delete_contact_card(&id)?;
                    }
                }
            }
            Ok::<_, anyhow::Error>(())
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |this, cx| {
                this.busy = false;
                if result.is_ok() {
                    this.editor = None;
                    this.confirming = false;
                    if deleted {
                        this.rows.retain(|r| Some(&r.id) != this.selected.as_ref());
                        this.selected = None;
                    }
                    this.notice = Some(if deleted {
                        t!("jmap-people-deleted")
                    } else {
                        t!("jmap-people-saved")
                    });
                    this.refresh(cx);
                } else {
                    this.error = Some(if deleted {
                        t!("jmap-people-delete-error")
                    } else {
                        t!("jmap-people-save-error")
                    });
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn act(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        match action {
            Action::Refresh => self.refresh(cx),
            Action::Folder(id) if self.editor.is_none() && !self.confirming => {
                self.folder = Some(id);
                self.selected = None;
                self.rows.clear();
                self.notice = None;
                self.refresh(cx);
            }
            Action::Select(id) if self.editor.is_none() && !self.confirming => {
                self.selected = Some(id);
                self.error = None;
            }
            Action::New if self.editor.is_none() && !self.confirming => self.edit(true, window, cx),
            Action::Edit if self.editor.is_none() && !self.confirming => {
                self.edit(false, window, cx)
            }
            Action::Cancel => {
                self.editor = None;
                self.confirming = false;
                self.error = None;
                window.focus(&self.focus, cx);
                if self.stale {
                    self.refresh(cx);
                }
            }
            Action::Save if !self.confirming => self.save(cx),
            Action::AskDelete
                if self.editor.is_none() && self.writable() && self.picked().is_some() =>
            {
                self.confirming = true;
                self.error = None;
                window.focus(&self.stops.handle("cancel-delete", cx), cx);
            }
            Action::Delete if self.confirming && self.writable() => {
                if let Some(record) = self.picked() {
                    self.write(Write::Delete(record.id.clone()), cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn control(
        &self,
        id: &'static str,
        label: SharedString,
        action: Action,
        enabled: bool,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let control = button(
            t,
            if matches!(action, Action::New | Action::Save) {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            },
            &label,
            None,
        )
        .id(id);
        if !enabled || self.busy {
            return control.opacity(crate::theme::DISABLED).into_any_element();
        }
        control
            .stop(self.stops.get(id, cx), t)
            .on_click(cx.listener(move |this, _, window, cx| this.act(action.clone(), window, cx)))
            .into_any_element()
    }
}

impl Render for People {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        let t = appearance(cx);
        let editing = self.editor.is_some();
        let writable = self.writable();
        let idle = !editing && !self.confirming;
        let title = if self.calendar {
            t!("jmap-people-agenda")
        } else {
            t!("jmap-people-contacts")
        };
        let mut folders = div().flex().flex_wrap().gap(dp(6.));
        for folder in &self.folders {
            let id = folder.id.clone();
            let picked = self.folder.as_ref() == Some(&id);
            let control = button(&t, ButtonKind::Ghost, &folder.name, None)
                .id(SharedString::from(format!("folder-{id}")))
                .when(picked, |d| d.bg(t.selected))
                .when(idle && !self.busy, |d| {
                    d.stop(
                        self.stops
                            .get(SharedString::from(format!("folder-{id}")), cx),
                        &t,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.act(Action::Folder(id.clone()), window, cx)
                    }))
                });
            folders = folders.child(control);
        }
        let mut list = div()
            .id("people-list")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.list_stops.scroll)
            .flex()
            .flex_col();
        if self.rows.is_empty() {
            list = list.child(div().p(dp(24.)).text_color(t.text3).child(if self.busy {
                t!("jmap-people-loading")
            } else if self.error.is_some() && !self.loaded {
                t!("jmap-people-unavailable")
            } else if self.folders.is_empty() {
                t!("jmap-people-no-collections")
            } else if self.calendar {
                t!("jmap-people-no-events")
            } else {
                t!("jmap-people-no-contacts")
            }));
        }
        for row in &self.rows {
            let id = row.id.clone();
            let name = if row.title.is_empty() {
                t!("jmap-people-untitled").to_string()
            } else {
                row.title.clone()
            };
            let row_view = div()
                .id(SharedString::from(format!("record-{id}")))
                .flex()
                .flex_col()
                .gap(dp(4.))
                .px(dp(20.))
                .py(dp(14.))
                .border_b_1()
                .border_color(t.border)
                .when(self.selected.as_ref() == Some(&id), |d| d.bg(t.selected))
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name),
                )
                .child(
                    div()
                        .truncate()
                        .text_color(t.text3)
                        .child(row.detail.clone()),
                )
                .when(idle && !self.busy, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(t.hover))
                        .stop(
                            self.list_stops
                                .get(SharedString::from(format!("record-{id}")), cx),
                            &t,
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.act(Action::Select(id.clone()), window, cx)
                        }))
                });
            list = list.child(row_view);
        }
        let mut detail = div()
            .id("people-detail")
            .w(dp(410.))
            .flex_shrink_0()
            .min_h_0()
            .overflow_y_scroll()
            .p(dp(24.))
            .flex()
            .flex_col()
            .gap(dp(18.));
        if self.busy && editing {
            detail = detail.child(t!("jmap-people-saving"));
        } else if let Some(editor) = &self.editor {
            detail = detail.child(
                div()
                    .font_family(crate::theme::serif())
                    .text_size(dp(26.))
                    .child(if editor.original.is_some() {
                        t!("jmap-people-edit")
                    } else if self.calendar {
                        t!("jmap-people-new-event")
                    } else {
                        t!("jmap-people-new-contact")
                    }),
            );
            for (label, field) in &editor.fields {
                detail = detail.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(dp(6.))
                        .child(crate::i18n::lookup(label, None))
                        .child(
                            div()
                                .p(dp(10.))
                                .rounded(dp(8.))
                                .border_1()
                                .border_color(t.border_strong)
                                .bg(t.raised)
                                .child(field.clone()),
                        ),
                );
            }
            if self.calendar {
                detail = detail.child(
                    div()
                        .text_color(t.text3)
                        .child(t!("jmap-people-event-format")),
                );
            }
            detail = detail.child(
                div()
                    .flex()
                    .gap(dp(8.))
                    .child(self.control("save", t!("jmap-people-save"), Action::Save, true, &t, cx))
                    .child(self.control(
                        "cancel",
                        t!("jmap-people-cancel"),
                        Action::Cancel,
                        true,
                        &t,
                        cx,
                    )),
            );
        } else if let Some(row) = self.picked() {
            detail = detail
                .child(
                    div()
                        .font_family(crate::theme::serif())
                        .text_size(dp(26.))
                        .child(if row.title.is_empty() {
                            t!("jmap-people-untitled").to_string()
                        } else {
                            row.title.clone()
                        }),
                )
                .when(self.calendar, |d| d.child(row.detail.clone()));
            if self.calendar {
                let description = text(&row.value, "description");
                if !description.is_empty() {
                    detail = detail.child(description);
                }
                if !text(&row.value, "duration").is_empty() {
                    detail = detail.child(text(&row.value, "duration"));
                }
                if !text(&row.value, "baseEventId").is_empty() {
                    detail = detail.child(
                        div()
                            .text_color(t.text3)
                            .child(t!("jmap-people-occurrence")),
                    );
                }
            } else {
                for (collection, property) in [("emails", "address"), ("phones", "number")] {
                    if let Some(items) = row.value.get(collection).and_then(Value::as_object) {
                        for item in items.values() {
                            let value = text(item, property);
                            if !value.is_empty() {
                                detail = detail.child(value);
                            }
                        }
                    }
                }
            }
            if self.confirming {
                detail = detail
                    .child(div().text_color(t.rose).child(if self.calendar {
                        t!("jmap-people-confirm-event")
                    } else {
                        t!("jmap-people-confirm-contact")
                    }))
                    .child(
                        div()
                            .flex()
                            .gap(dp(8.))
                            .child(self.control(
                                "cancel-delete",
                                t!("jmap-people-cancel"),
                                Action::Cancel,
                                true,
                                &t,
                                cx,
                            ))
                            .child(self.control(
                                "confirm-delete",
                                t!("jmap-people-delete"),
                                Action::Delete,
                                true,
                                &t,
                                cx,
                            )),
                    );
            } else {
                detail = detail.child(
                    div()
                        .flex()
                        .gap(dp(8.))
                        .child(self.control(
                            "edit",
                            t!("jmap-people-edit"),
                            Action::Edit,
                            writable,
                            &t,
                            cx,
                        ))
                        .child(self.control(
                            "delete",
                            t!("jmap-people-delete"),
                            Action::AskDelete,
                            writable,
                            &t,
                            cx,
                        )),
                );
                if !writable {
                    detail =
                        detail.child(div().text_color(t.text3).child(t!("jmap-people-read-only")));
                }
            }
        } else {
            detail = detail.child(div().text_color(t.text3).child(t!("jmap-people-select")));
        }
        div()
            .id("jmap-people")
            .key_context("Settings")
            .track_focus(&self.focus)
            .on_action(
                cx.listener(|this, _: &settings_keys::FocusNext, window, cx| {
                    crate::ui::set_keyboard_focus(true);
                    window.focus_next(cx);
                    this.list_stops.reveal();
                    cx.notify();
                }),
            )
            .on_action(
                cx.listener(|this, _: &settings_keys::FocusPrev, window, cx| {
                    crate::ui::set_keyboard_focus(true);
                    window.focus_prev(cx);
                    this.list_stops.reveal();
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !this.busy {
                    if this.editor.is_some() || this.confirming {
                        this.act(Action::Cancel, window, cx);
                    } else {
                        window.remove_window();
                    }
                    cx.stop_propagation();
                }
                if event.keystroke.key == "tab" {
                    crate::ui::set_keyboard_focus(true);
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    this.list_stops.reveal();
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .bg(t.surface)
            .text_color(t.text)
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(20.))
            .child(
                div()
                    .pt(dp(48.))
                    .px(dp(24.))
                    .pb(dp(18.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(dp(16.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(dp(6.))
                            .child(
                                div()
                                    .font_family(crate::theme::serif())
                                    .text_size(dp(30.))
                                    .child(title),
                            )
                            .child(div().text_color(t.text3).child(self.account.email.clone())),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(dp(8.))
                            .child(self.control(
                                "refresh",
                                t!("jmap-people-refresh"),
                                Action::Refresh,
                                idle,
                                &t,
                                cx,
                            ))
                            .child(self.control(
                                "new",
                                if self.calendar {
                                    t!("jmap-people-new-event")
                                } else {
                                    t!("jmap-people-new-contact")
                                },
                                Action::New,
                                idle && writable,
                                &t,
                                cx,
                            )),
                    ),
            )
            .child(div().px(dp(16.)).pb(dp(12.)).child(folders))
            .when(self.calendar, |d| {
                d.child(
                    div()
                        .px(dp(24.))
                        .pb(dp(12.))
                        .text_color(t.text3)
                        .child(t!("jmap-people-range")),
                )
            })
            .children(self.error.clone().map(|error| {
                div()
                    .px(dp(24.))
                    .py(dp(10.))
                    .text_color(t.rose)
                    .child(error)
            }))
            .when(self.stale && (editing || self.confirming), |d| {
                d.child(
                    div()
                        .px(dp(24.))
                        .py(dp(6.))
                        .text_color(t.amber)
                        .child(t!("jmap-live-changed")),
                )
            })
            .children(self.notice.clone().map(|notice| {
                div()
                    .px(dp(24.))
                    .py(dp(6.))
                    .text_color(t.mint)
                    .child(notice)
            }))
            .when(self.busy && !editing, |d| {
                d.child(
                    div()
                        .px(dp(24.))
                        .pb(dp(8.))
                        .text_color(t.text3)
                        .child(t!("jmap-people-loading")),
                )
            })
            .when(self.limited, |d| {
                d.child(
                    div()
                        .px(dp(24.))
                        .pb(dp(8.))
                        .text_color(t.amber)
                        .child(t!("jmap-people-limited")),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(t.border)
                    .child(list)
                    .child(div().w(dp(1.)).bg(t.border))
                    .child(detail),
            )
    }
}

#[cfg(test)]
mod live_tests {
    use super::live_changed;

    #[test]
    fn only_a_running_connection_with_a_new_count_reloads() {
        assert!(!live_changed(Some(3), Some(3)));
        assert!(live_changed(Some(3), Some(4)));
        // Reconnected, or another connection: its count restarted.
        assert!(live_changed(Some(3), Some(0)));
        assert!(live_changed(None, Some(0)));
        // Disconnected: keep what was seen, reload once a connection reports again.
        assert!(!live_changed(Some(3), None));
        assert!(!live_changed(None, None));
    }
}
