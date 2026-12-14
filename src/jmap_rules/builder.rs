//! Visual drafts are generated only for newly created rules. Arbitrary Sieve stays source.
use super::{Keyed, Stops};
use crate::{
    input::TextInput,
    theme::Theme,
    ui::{ButtonKind, button, dp},
};
use gpui::{App, Entity, SharedString, Window, WindowAppearance, div, prelude::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    From,
    To,
    Subject,
}
impl Field {
    fn header(self) -> &'static str {
        match self {
            Self::From => "From",
            Self::To => "To",
            Self::Subject => "Subject",
        }
    }
    fn label(self) -> SharedString {
        match self {
            Self::From => t!("jmap-rules-from"),
            Self::To => t!("jmap-rules-to"),
            Self::Subject => t!("jmap-rules-subject"),
        }
    }
    fn next(self) -> Self {
        match self {
            Self::From => Self::To,
            Self::To => Self::Subject,
            Self::Subject => Self::From,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Keep,
    File,
    Redirect,
    Discard,
    Read,
}
impl Action {
    fn label(self) -> SharedString {
        match self {
            Self::Keep => t!("jmap-rules-keep"),
            Self::File => t!("jmap-rules-file"),
            Self::Redirect => t!("jmap-rules-redirect"),
            Self::Discard => t!("jmap-rules-discard-mail"),
            Self::Read => t!("jmap-rules-read"),
        }
    }
}
struct Condition {
    field: Field,
    exact: bool,
    value: Entity<TextInput>,
}
pub(super) struct Builder {
    conditions: Vec<Condition>,
    all: bool,
    action: Action,
    target: Entity<TextInput>,
    stop: bool,
    extensions: Vec<String>,
    saved: Option<String>,
    stops: Stops,
}
fn input(hint: fn() -> SharedString, cx: &mut App) -> Entity<TextInput> {
    cx.new(|cx| {
        let t = Theme::of(false);
        let mut input = TextInput::translated(cx, hint, t.text3, t.violet);
        input.tab_moves_focus();
        input
    })
}
/// RFC 5228 quoted strings cannot contain raw line breaks or control bytes.
fn quote(value: &str) -> Result<String, SharedString> {
    if value.trim().is_empty()
        || value.chars().any(char::is_control)
        || value.chars().count() > 4096
    {
        return Err(t!("jmap-rules-value-required"));
    }
    Ok(format!(
        "\"{}\"",
        value.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}
fn generate(
    conditions: &[(Field, bool, String)],
    all: bool,
    action: Action,
    target: &str,
    stop: bool,
    extensions: &[String],
) -> Result<String, SharedString> {
    if conditions.is_empty() || conditions.len() > 12 {
        return Err(t!("jmap-rules-value-required"));
    }
    let mut tests = Vec::new();
    for (field, exact, value) in conditions {
        tests.push(format!(
            "header :{} \"{}\" {}",
            if *exact { "is" } else { "contains" },
            field.header(),
            quote(value)?
        ));
    }
    let (require, command) = match action {
        Action::Keep => (None, "keep;".into()),
        Action::Discard => (None, "discard;".into()),
        Action::Redirect => {
            let target = target.trim();
            // Deliberately accept simple mailboxes only; the server validates the script too.
            if target.matches('@').count() != 1
                || target.starts_with('@')
                || target.ends_with('@')
                || target
                    .chars()
                    .any(|c| c.is_whitespace() || "<>(),;:\"\\".contains(c))
            {
                return Err(t!("jmap-rules-address-invalid"));
            }
            (None, format!("redirect {};", quote(target)?))
        }
        Action::File => (
            Some("fileinto"),
            format!("fileinto {};", quote(target.trim())?),
        ),
        Action::Read => (
            Some("imap4flags"),
            "addflag \"\\\\Seen\";\n    keep;".into(),
        ),
    };
    if require.is_some_and(|required| !extensions.iter().any(|s| s == required)) {
        return Err(t!("jmap-rules-action-unsupported"));
    }
    let mut source = String::from("# Created with Nimbra's rule builder\n");
    if let Some(require) = require {
        source.push_str(&format!("require \"{require}\";\n"));
    }
    source.push_str(&format!(
        "if {} (\n    {}\n) {{\n    {}{}\n}}\n",
        if all { "allof" } else { "anyof" },
        tests.join(",\n    "),
        command,
        if stop { "\n    stop;" } else { "" }
    ));
    Ok(source)
}
impl Builder {
    pub(super) fn new(extensions: Vec<String>, cx: &mut Context<Self>) -> Self {
        Self {
            conditions: vec![Condition {
                field: Field::From,
                exact: false,
                value: input(|| t!("jmap-rules-match-value"), cx),
            }],
            all: true,
            action: Action::Keep,
            target: input(|| t!("jmap-rules-target"), cx),
            stop: true,
            extensions,
            saved: None,
            stops: Stops::new(),
        }
    }
    pub(super) fn source(&self, cx: &App) -> Result<String, SharedString> {
        generate(
            &self
                .conditions
                .iter()
                .map(|c| (c.field, c.exact, c.value.read(cx).text()))
                .collect::<Vec<_>>(),
            self.all,
            self.action,
            &self.target.read(cx).text(),
            self.stop,
            &self.extensions,
        )
    }
    pub(super) fn dirty(&self, cx: &App) -> bool {
        // Include incomplete drafts and inactive target fields in the snapshot.
        self.saved.as_ref() != Some(&self.snapshot(cx))
    }
    fn snapshot(&self, cx: &App) -> String {
        format!(
            "{:?}|{}|{:?}|{}|{}",
            self.conditions
                .iter()
                .map(|c| (c.field, c.exact, c.value.read(cx).text()))
                .collect::<Vec<_>>(),
            self.all,
            self.action,
            self.target.read(cx).text(),
            self.stop
        )
    }
    pub(super) fn mark_saved(&mut self, cx: &App) {
        self.saved = Some(self.snapshot(cx));
    }
}
impl Render for Builder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::of(matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        for input in self
            .conditions
            .iter()
            .map(|c| &c.value)
            .chain(std::iter::once(&self.target))
        {
            input.update(cx, |input, _| {
                input.muted = t.text3;
                input.accent = t.violet;
            });
        }
        let mut rows = div().flex().flex_col().gap(dp(8.));
        for (i, condition) in self.conditions.iter().enumerate() {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .child(
                        button(&t, ButtonKind::Secondary, &condition.field.label(), None)
                            .id(("rule-field", i))
                            .stop(self.stops.get(("rule-field", i), cx), &t)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.conditions[i].field = this.conditions[i].field.next();
                                cx.notify();
                            })),
                    )
                    .child(
                        button(
                            &t,
                            ButtonKind::Secondary,
                            &if condition.exact {
                                t!("jmap-rules-is")
                            } else {
                                t!("jmap-rules-contains")
                            },
                            None,
                        )
                        .id(("rule-match", i))
                        .stop(self.stops.get(("rule-match", i), cx), &t)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.conditions[i].exact = !this.conditions[i].exact;
                            cx.notify();
                        })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .p(dp(8.))
                            .border_1()
                            .border_color(t.border)
                            .rounded(dp(6.))
                            .child(condition.value.clone()),
                    )
                    .when(self.conditions.len() > 1, |el| {
                        el.child(
                            button(&t, ButtonKind::Ghost, &t!("jmap-rules-remove"), None)
                                .id(("rule-remove", i))
                                .stop(self.stops.get(("rule-remove", i), cx), &t)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.conditions.remove(i);
                                    cx.notify();
                                })),
                        )
                    }),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(dp(12.))
            .p(dp(12.))
            .bg(t.raised)
            .rounded(dp(8.))
            .child(
                button(
                    &t,
                    ButtonKind::Secondary,
                    &if self.all {
                        t!("jmap-rules-all")
                    } else {
                        t!("jmap-rules-any")
                    },
                    None,
                )
                .id("rule-mode")
                .stop(self.stops.get("rule-mode", cx), &t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.all = !this.all;
                    cx.notify();
                })),
            )
            .child(rows)
            .when(self.conditions.len() < 12, |el| {
                el.child(
                    button(&t, ButtonKind::Ghost, &t!("jmap-rules-add-condition"), None)
                        .id("rule-add")
                        .stop(self.stops.get("rule-add", cx), &t)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.conditions.push(Condition {
                                field: Field::Subject,
                                exact: false,
                                value: input(|| t!("jmap-rules-match-value"), cx),
                            });
                            cx.notify();
                        })),
                )
            })
            .child(
                div().flex().flex_wrap().gap(dp(6.)).children(
                    [
                        Action::Keep,
                        Action::File,
                        Action::Redirect,
                        Action::Read,
                        Action::Discard,
                    ]
                    .into_iter()
                    .enumerate()
                    .filter(|(_, action)| match action {
                        Action::File => self.extensions.iter().any(|s| s == "fileinto"),
                        Action::Read => self.extensions.iter().any(|s| s == "imap4flags"),
                        _ => true,
                    })
                    .map(|(i, action)| {
                        button(&t, ButtonKind::Secondary, &action.label(), None)
                            .id(("rule-action", i))
                            .stop(self.stops.get(("rule-action", i), cx), &t)
                            .when(self.action == action, |el| el.bg(t.selected))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.action = action;
                                cx.notify();
                            }))
                    }),
                ),
            )
            .when(
                matches!(self.action, Action::File | Action::Redirect),
                |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(dp(6.))
                            .child(if self.action == Action::File {
                                t!("jmap-rules-folder")
                            } else {
                                t!("jmap-rules-address")
                            })
                            .child(
                                div()
                                    .p(dp(8.))
                                    .border_1()
                                    .border_color(t.border)
                                    .rounded(dp(6.))
                                    .child(self.target.clone()),
                            ),
                    )
                },
            )
            .when(self.action == Action::Discard, |el| {
                el.child(crate::ui::meta(t!("jmap-rules-discard-warning"), t.rose))
            })
            .child(
                button(
                    &t,
                    ButtonKind::Ghost,
                    &if self.stop {
                        t!("jmap-rules-stop-on")
                    } else {
                        t!("jmap-rules-stop-off")
                    },
                    None,
                )
                .id("rule-stop")
                .stop(self.stops.get("rule-stop", cx), &t)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.stop = !this.stop;
                    cx.notify();
                })),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn condition(value: &str) -> Vec<(Field, bool, String)> {
        vec![(Field::Subject, false, value.into())]
    }
    #[test]
    fn quotes_cannot_inject_commands() {
        assert_eq!(
            quote("a\"; discard; #\\b").unwrap(),
            "\"a\\\"; discard; #\\\\b\""
        );
        for value in ["", " ", "x\ny", "x\ry", "x\0y"] {
            assert!(quote(value).is_err());
        }
        assert!(quote(&"é".repeat(4096)).is_ok());
        assert!(quote(&"é".repeat(4097)).is_err());
    }
    #[test]
    fn generates_match_mode_actions_and_stop() {
        let source = generate(
            &condition("news"),
            false,
            Action::File,
            "INBOX/News",
            true,
            &["fileinto".into()],
        )
        .unwrap();
        assert!(source.contains("require \"fileinto\";"));
        assert!(source.contains("if anyof"));
        assert!(source.contains("fileinto \"INBOX/News\";\n    stop;"));
        let source = generate(
            &condition("news"),
            true,
            Action::Read,
            "",
            false,
            &["imap4flags".into()],
        )
        .unwrap();
        assert!(source.contains("addflag \"\\\\Seen\";"));
        assert!(!source.contains("stop;"));
    }
    #[test]
    fn requires_supported_extensions_and_valid_targets() {
        assert!(generate(&condition("news"), true, Action::File, "News", true, &[]).is_err());
        for target in ["x", "@host", "x@", "a@b@c", "a@b\nkeep;", "a b@c"] {
            assert!(generate(&condition("x"), true, Action::Redirect, target, true, &[]).is_err());
        }
        assert!(
            generate(
                &condition("x"),
                true,
                Action::Redirect,
                "a@example.com",
                true,
                &[]
            )
            .is_ok()
        );
        assert!(generate(&[], true, Action::Keep, "", true, &[]).is_err());
    }
}
