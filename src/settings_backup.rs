//! Settings › General › Backup: everything set up in Nimbra, exported to one file and
//! imported from it (`nimbra_core::backup`). The engine keeps the settings and checks a
//! file to import; the Mac app adds what only it keeps (shortcuts, swipe actions and the
//! app icon) under `app`, and checks those itself.

use super::*;
use nimbra_core::backup::{self, Backup, Plan};

/// A file picked to import, read and checked, waiting for the dialog's answer.
pub(super) struct Import {
    backup: Backup,
    plan: Plan,
    /// The file's name, as the dialog quotes it.
    name: String,
}

const SHORTCUTS: &str = "shortcuts";
const SWIPES: &str = "swipes";
const SIDEBAR: &str = "sidebar";
const TIMESTAMPS: &str = "timestamps";
const APP_ICON: &str = "app_icon";

impl Nimbra {
    /// This Mac's backup file, as bytes.
    fn backup_file(&self) -> anyhow::Result<Vec<u8>> {
        let app = app_values(
            &crate::shortcuts::current(),
            self.swipes,
            self.sidebar_prefs,
            crate::when::precision::current(),
            crate::app_icon::current(),
        )?;
        backup::export(&self.settings, app)
    }

    /// Puts a backup in place, and in effect at once.
    fn import_backup(&mut self, backup: &Backup, cx: &mut Context<Self>) {
        let mut next = self.settings.clone();
        backup.apply(&mut next);
        // Those that do more than keep a value go through their own setters first.
        self.set_theme(next.theme, cx);
        self.settings.custom_colors = next.custom_colors.clone();
        crate::theme::set_custom(next.custom_colors.clone());
        self.set_theme_colors(next.theme_colors, cx);
        self.set_interface_zoom(next.interface_zoom, cx);
        self.set_text_size(next.reader_text, cx);
        if next.keep_mail != self.settings.keep_mail {
            self.change_history(cx, |settings| settings.keep_mail = next.keep_mail);
        }
        self.set_avatar_sources(next.avatar_sources.clone(), cx);
        self.settings = next;
        self.save_settings(cx);
        // Accounts the file added are signed out. With none shown before (a new computer),
        // the default one comes up, on its Sign in.
        if let Some(id) = account_to_open(&self.settings, &self.account_id).map(str::to_string) {
            self.reset_account(id, cx);
            self.connect(false, cx);
        }
        // The Mac app's own part, each checked as its own file is when read.
        let part = app_part(&backup.app);
        if let Some(overrides) = part.shortcuts {
            crate::shortcuts::set_current(overrides);
            cx.background_spawn(async { crate::shortcuts::save() })
                .detach();
            crate::apply_shortcuts(cx);
        }
        if let Some(swipes) = part.swipes {
            self.set_swipes(swipes, cx);
        }
        if let Some(prefs) = part.sidebar {
            self.set_sidebar_prefs(prefs, cx);
        }
        if let Some(precision) = part.precision {
            self.set_precision(precision, cx);
        }
        if let Some(icon) = part.icon {
            crate::app_icon::choose(&icon);
        }
        cx.refresh_windows();
        cx.notify();
    }
}

impl SettingsWindow {
    /// The Backup group: Export… and Import…, and what the last one did.
    pub(super) fn backup_settings(&mut self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let detail = self
            .backup_note
            .clone()
            .unwrap_or_else(|| t!("settings-backup-detail"));
        let buttons = div()
            .flex()
            .gap(dp(8.))
            .child(
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-backup-export"),
                    None,
                )
                .id("backup-export")
                .stop(self.stops.get("backup-export", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.export_settings(cx))),
            )
            .child(
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-backup-import"),
                    None,
                )
                .id("backup-import")
                .stop(self.stops.get("backup-import", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.pick_import(cx))),
            );
        group(
            t,
            Some(&t!("settings-backup")),
            vec![stacked_row(
                t,
                &t!("settings-backup-title"),
                &detail,
                buttons,
            )],
        )
    }

    fn note(&mut self, note: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.backup_note = Some(note.into());
        cx.notify();
    }

    /// Export…: the system's Save dialog, then the file.
    fn export_settings(&mut self, cx: &mut Context<Self>) {
        let bytes = match self.owner.read(cx).backup_file() {
            Ok(bytes) => bytes,
            Err(error) => {
                self.note(
                    t!("settings-backup-not-made", error = error.to_string()),
                    cx,
                );
                return;
            }
        };
        let dir = crate::folders::downloads()
            .or_else(|| std::env::var_os("HOME").map(std::path::PathBuf::from))
            .unwrap_or_default();
        let asked = cx.prompt_for_new_path(&dir, Some(backup::FILE_NAME));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = asked.await else {
                return;
            };
            let name = file_name(&path);
            let written = cx
                .background_executor()
                .spawn(async move { std::fs::write(&path, bytes) })
                .await;
            this.update(cx, |this, cx| match written {
                Ok(()) => this.note(t!("settings-backup-saved", name = &name), cx),
                Err(error) => this.note(
                    t!(
                        "settings-backup-not-saved",
                        name = &name,
                        error = error.to_string()
                    ),
                    cx,
                ),
            })
            .ok();
        })
        .detach();
    }

    /// Import…: the system's Open dialog, then the file read and checked, then the dialog.
    fn pick_import(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-backup-import-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let name = file_name(&path);
            let read = cx
                .background_executor()
                .spawn(async move { read_backup(&path) })
                .await;
            this.update(cx, |this, cx| match read {
                Ok(backup) => {
                    let plan = backup.plan(&this.owner.read(cx).settings);
                    this.confirm_import = Some(Import { backup, plan, name });
                    this.dialog_return = Some(this.stops.handle("backup-import", cx));
                    this.pending_focus = Some(this.dialog_focus.clone());
                    this.backup_note = None;
                    cx.notify();
                }
                Err(why) => this.note(why, cx),
            })
            .ok();
        })
        .detach();
    }

    fn cancel_import(&mut self, cx: &mut Context<Self>) {
        self.confirm_import = None;
        self.dialog_closed();
        cx.notify();
    }

    fn confirm_import(&mut self, cx: &mut Context<Self>) {
        let Some(import) = self.confirm_import.take() else {
            return;
        };
        self.dialog_closed();
        self.owner
            .update(cx, |n, cx| n.import_backup(&import.backup, cx));
        self.note(imported_note(&import.plan, &import.name), cx);
    }

    /// "Replace your settings?": what the file brings, Cancel and Replace.
    pub(super) fn import_dialog(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let import = self.confirm_import.as_ref()?;
        let detail = replace_detail(&import.plan, &import.name);
        let replace = div()
            .id("confirm-import")
            .flex()
            .flex_none()
            .items_center()
            .px(dp(14.))
            .py(dp(6.))
            .rounded(dp(9.))
            .bg(t.rose)
            .text_color(gpui::white())
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|s| s.opacity(0.9))
            .child(t!("settings-backup-replace"))
            .on_click(cx.listener(|this, _, _, cx| this.confirm_import(cx)));
        Some(
            div()
                .id("import-dialog-scrim")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(t.scrim)
                .occlude()
                .track_focus(&self.dialog_focus)
                // Escape is the app's Dismiss (bound before the keys get here): the dialog
                // takes it first, being deeper than the window's own.
                .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.cancel_import(cx)))
                .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                    match event.keystroke.key.as_str() {
                        // Return does the button with the focus: Cancel, or the other.
                        "enter" if this.dialog_buttons[0].is_focused(window) => {
                            this.cancel_import(cx)
                        }
                        "enter" => this.confirm_import(cx),
                        _ => {}
                    }
                }))
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.cancel_import(cx)),
                )
                .child(
                    div()
                        .id("import-dialog")
                        .w(dp(400.))
                        .flex()
                        .flex_col()
                        .gap(dp(10.))
                        .p(dp(24.))
                        .rounded(dp(16.))
                        .bg(t.raised)
                        .border_1()
                        .border_color(t.border_strong)
                        .shadow(vec![shadow(
                            c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                            24.,
                            60.,
                            -10.,
                        )])
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            div()
                                .text_size(dp(15.))
                                .line_height(dp(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(t!("settings-backup-replace-title")),
                        )
                        .child(div().text_color(t.text2).child(detail))
                        .child(
                            crate::ui::dialog_buttons(
                                None,
                                [
                                    (button(
                                        t,
                                        ButtonKind::Secondary,
                                        &t!("settings-cancel"),
                                        None,
                                    )
                                    .id("cancel-import")
                                    .map(|b| self.dialog_button(b, 0, t))
                                    .press_soft()
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.cancel_import(cx)),
                                    ))
                                    .into_any_element(),
                                    (self.dialog_button(replace, 1, t)).into_any_element(),
                                ],
                            )
                            .pt(dp(10.)),
                        ),
                )
                .into_any_element(),
        )
    }
}

/// What the app itself keeps in a backup (`Backup::app`), each part as read from a file:
/// one that is missing or not what it should be is `None`, and leaves what is set here.
#[derive(Debug, Default, PartialEq)]
struct AppPart {
    shortcuts: Option<crate::shortcuts::Overrides>,
    swipes: Option<crate::swipe::Swipes>,
    sidebar: Option<crate::sidebar_prefs::SidebarPrefs>,
    precision: Option<crate::when::precision::Precision>,
    icon: Option<String>,
}

/// The app's part of a backup, as `backup_file` writes it.
fn app_values(
    shortcuts: &crate::shortcuts::Overrides,
    swipes: crate::swipe::Swipes,
    sidebar: crate::sidebar_prefs::SidebarPrefs,
    precision: crate::when::precision::Precision,
    icon: &str,
) -> anyhow::Result<std::collections::BTreeMap<String, serde_json::Value>> {
    let mut app = std::collections::BTreeMap::new();
    app.insert(SHORTCUTS.to_string(), serde_json::to_value(shortcuts)?);
    app.insert(SWIPES.to_string(), serde_json::to_value(swipes)?);
    app.insert(SIDEBAR.to_string(), serde_json::to_value(sidebar)?);
    app.insert(TIMESTAMPS.to_string(), serde_json::to_value(precision)?);
    app.insert(APP_ICON.to_string(), icon.into());
    Ok(app)
}

/// The app's part of a backup read, each checked as its own file is when read.
fn app_part(app: &std::collections::BTreeMap<String, serde_json::Value>) -> AppPart {
    let value = |key: &str| app.get(key).cloned();
    AppPart {
        shortcuts: app
            .get(SHORTCUTS)
            .and_then(|keys| serde_json::to_vec(keys).ok())
            .and_then(|bytes| crate::shortcuts::parse(&bytes)),
        swipes: value(SWIPES).and_then(|swipes| serde_json::from_value(swipes).ok()),
        sidebar: value(SIDEBAR).and_then(|prefs| serde_json::from_value(prefs).ok()),
        precision: value(TIMESTAMPS).and_then(|v| serde_json::from_value(v).ok()),
        icon: app
            .get(APP_ICON)
            .and_then(|icon| icon.as_str())
            .map(str::to_string),
    }
}

/// The account to open once a backup is in place: none while the one `shown` is still
/// there, otherwise the default one (on a new computer, the first the file added).
fn account_to_open<'a>(
    settings: &'a nimbra_core::settings::Settings,
    shown: &str,
) -> Option<&'a str> {
    if settings.accounts.iter().any(|a| a.id == shown) {
        return None;
    }
    settings.default_account()
}

/// What the dialog says a file named `name` would replace, by its `plan`.
fn replace_detail(plan: &Plan, name: &str) -> String {
    let mut detail = match plan.accounts.as_slice() {
        [] => t!("settings-backup-replace-detail", name = name).to_string(),
        accounts => t!(
            "settings-backup-replace-detail-accounts",
            name = name,
            accounts = listed(accounts)
        )
        .to_string(),
    };
    let missing = match plan.missing.as_slice() {
        [] => None,
        [one] => Some(t!("settings-backup-replace-missing", accounts = one, n = 1)),
        more => Some(t!(
            "settings-backup-replace-missing",
            accounts = listed(more),
            n = more.len()
        )),
    };
    if let Some(missing) = missing {
        detail.push(' ');
        detail.push_str(&missing);
    }
    if !plan.added.is_empty() {
        detail.push(' ');
        detail.push_str(&t!(
            "settings-backup-replace-added",
            accounts = listed(&plan.added)
        ));
    }
    detail
}

/// What Settings says once a file named `name` is imported, by its `plan`.
fn imported_note(plan: &Plan, name: &str) -> String {
    let mut note = match plan.missing.as_slice() {
        [] => t!("settings-backup-imported", name = name),
        [one] => t!(
            "settings-backup-imported-missing",
            name = name,
            accounts = one,
            n = 1
        ),
        more => t!(
            "settings-backup-imported-missing",
            name = name,
            accounts = listed(more),
            n = more.len()
        ),
    }
    .to_string();
    if !plan.added.is_empty() {
        note.push(' ');
        note.push_str(&t!(
            "settings-backup-imported-added",
            accounts = listed(&plan.added)
        ));
    }
    note
}

/// Addresses as a sentence lists them: "a", "a and b", "a, b and c".
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => {
            let rest = rest.join(t!("settings-backup-list-separator").as_ref());
            t!("settings-backup-list", rest = rest, last = last).to_string()
        }
    }
}

fn file_name(path: &std::path::Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| backup::FILE_NAME.to_string())
}

/// The backup in a file, read no further than a backup can be long.
fn read_backup(path: &std::path::Path) -> Result<Backup, String> {
    use std::io::Read as _;
    let file = std::fs::File::open(path)
        .map_err(|error| t!("settings-backup-not-opened", error = error.to_string()).to_string())?;
    let mut bytes = Vec::new();
    file.take(backup::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| t!("settings-backup-not-read", error = error.to_string()).to_string())?;
    Backup::read(&bytes).map_err(|why| why.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of its own in the temporary folder, with `bytes` in it, gone once dropped.
    struct TempFile(std::path::PathBuf);

    impl TempFile {
        fn with(name: &str, bytes: &[u8]) -> TempFile {
            let path = std::env::temp_dir().join(format!("nbackup-{}-{name}", std::process::id()));
            std::fs::write(&path, bytes).unwrap();
            TempFile(path)
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn with_accounts(ids: &[&str]) -> nimbra_core::settings::Settings {
        nimbra_core::settings::Settings {
            accounts: ids
                .iter()
                .map(|id| {
                    serde_json::from_value(
                        serde_json::json!({"id": id, "email": format!("{id}@x.example")}),
                    )
                    .unwrap()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn the_account_shown_stays_open_after_an_import() {
        assert_eq!(account_to_open(&with_accounts(&["", "k2"]), "k2"), None);
        assert_eq!(account_to_open(&with_accounts(&["", "k2"]), ""), None);
    }

    #[test]
    fn on_a_new_computer_the_default_account_opens_after_an_import() {
        // Nothing was signed in: the file's accounts, with their own ids, are all there is.
        let mut settings = with_accounts(&["k1", "k2"]);
        assert_eq!(account_to_open(&settings, ""), Some("k1"));
        settings.default_account = Some("k2".into());
        assert_eq!(account_to_open(&settings, ""), Some("k2"));
        // Nothing to open at all.
        assert_eq!(account_to_open(&with_accounts(&[]), ""), None);
    }

    fn plan(accounts: &[&str], added: &[&str], missing: &[&str]) -> Plan {
        let owned = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        Plan {
            accounts: owned(accounts),
            added: owned(added),
            missing: owned(missing),
        }
    }

    #[test]
    fn the_dialog_says_what_the_file_replaces_and_adds() {
        let device = match crate::i18n::os() {
            "macos" => "Mac",
            "windows" => "PC",
            _ => "computer",
        };
        assert_eq!(
            replace_detail(&plan(&[], &[], &[]), "b.json"),
            "Your preferences, shortcuts and swipe actions become the ones in “b.json”."
        );
        assert_eq!(
            replace_detail(
                &plan(
                    &["a@x.example", "b@x.example"],
                    &["c@x.example"],
                    &["m@x.example"]
                ),
                "b.json"
            ),
            format!(
                "Your preferences, shortcuts and swipe actions become the ones in “b.json”, and so do \
                 the signatures, addresses and label colours of a@x.example and b@x.example. \
                 m@x.example is not on this {device}: add it, then import again to bring back its \
                 signatures. It also adds c@x.example, signed out: sign in once it is done."
            )
        );
        assert!(
            replace_detail(&plan(&[], &[], &["m@x.example", "n@x.example"]), "b.json").ends_with(
                &format!(
                    " m@x.example and n@x.example are not on this {device}: add them, then import \
                     again to bring back their signatures."
                )
            )
        );
    }

    #[test]
    fn the_note_after_importing_says_what_is_left_to_do() {
        assert_eq!(
            imported_note(&plan(&["a@x.example"], &[], &[]), "b.json"),
            "Imported from “b.json”."
        );
        assert_eq!(
            imported_note(&plan(&[], &[], &["m@x.example"]), "b.json"),
            "Imported from “b.json”. Add m@x.example, then import again to bring back its signatures."
        );
        assert_eq!(
            imported_note(
                &plan(&[], &["c@x.example"], &["m@x.example", "n@x.example"]),
                "b.json"
            ),
            "Imported from “b.json”. Add m@x.example and n@x.example, then import again to bring \
             back their signatures. Sign in to c@x.example from the sidebar."
        );
    }

    fn mark_done_on_d() -> crate::shortcuts::Overrides {
        crate::shortcuts::parse(br#"{"mark-done": ["d"]}"#).unwrap()
    }

    #[test]
    fn the_apps_part_reads_back_as_it_was_written() {
        let (swipes, sidebar) = (
            crate::swipe::Swipes::default(),
            crate::sidebar_prefs::SidebarPrefs::default(),
        );
        let app = app_values(
            &mark_done_on_d(),
            swipes,
            sidebar,
            crate::when::precision::Precision::Seconds,
            "night",
        )
        .unwrap();
        assert_eq!(
            app_part(&app),
            AppPart {
                shortcuts: Some(mark_done_on_d()),
                swipes: Some(swipes),
                sidebar: Some(sidebar),
                precision: Some(crate::when::precision::Precision::Seconds),
                icon: Some("night".into()),
            }
        );
    }

    #[test]
    fn a_damaged_part_is_left_out_and_the_rest_still_comes_back() {
        let mut app = app_values(
            &mark_done_on_d(),
            crate::swipe::Swipes::default(),
            crate::sidebar_prefs::SidebarPrefs::default(),
            crate::when::precision::Precision::Minutes,
            "night",
        )
        .unwrap();
        app.insert(SWIPES.into(), serde_json::json!("sideways"));
        app.insert(APP_ICON.into(), serde_json::json!(7));
        app.remove(SIDEBAR);
        app.insert(TIMESTAMPS.into(), serde_json::json!("hours"));
        let part = app_part(&app);
        assert_eq!(part.precision, None);
        assert_eq!(part.shortcuts, Some(mark_done_on_d()));
        assert_eq!((part.swipes, part.sidebar, part.icon), (None, None, None));
        // Another app's file, or one from before these were kept: nothing.
        assert_eq!(app_part(&Default::default()), AppPart::default());
    }

    #[test]
    fn an_exported_file_reads_back() {
        let settings = nimbra_core::settings::Settings::default();
        let bytes = backup::export(&settings, Default::default()).unwrap();
        let file = TempFile::with("exported.json", &bytes);
        let read = read_backup(&file.0).expect("a backup");
        assert!(read.accounts.is_empty() && read.app.is_empty());
    }

    #[test]
    fn a_file_that_is_no_backup_says_why() {
        let missing = std::env::temp_dir().join(format!("nbackup-{}-none", std::process::id()));
        let why = read_backup(&missing).err().unwrap();
        assert!(why.starts_with("It could not be opened: "), "{why}");

        let file = TempFile::with("notes.json", br#"{"kind": "notes"}"#);
        let why = read_backup(&file.0).err().unwrap();
        assert_eq!(why, backup::BackupError::NotABackup.to_string());
    }

    #[test]
    fn a_file_past_the_size_of_a_backup_is_refused() {
        let file = TempFile::with("large.json", &vec![b' '; backup::MAX_BYTES + 1]);
        let why = read_backup(&file.0).err().unwrap();
        assert_eq!(why, backup::BackupError::TooLarge.to_string());
    }

    #[test]
    fn addresses_read_as_a_sentence() {
        let list =
            |items: &[&str]| listed(&items.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(list(&["a@x.example"]), "a@x.example");
        assert_eq!(
            list(&["a@x.example", "b@x.example"]),
            "a@x.example and b@x.example"
        );
        assert_eq!(list(&["a", "b", "c"]), "a, b and c");
    }
}
