//! Plain text editing using the composer's native line fields.
use gpui::{prelude::*, *};

use crate::input::{InputEvent, TextInput};
use crate::theme::Theme;
use crate::ui::dp;

const MAX_LINES: usize = 4096;

pub(super) fn fits(text: &str, existing_lines: usize) -> bool {
    text.len() <= 1024 * 1024 && existing_lines + text.matches('\n').count() <= MAX_LINES
}

pub(super) struct Editor {
    lines: Vec<Entity<TextInput>>,
    subscriptions: Vec<Subscription>,
    pending: Option<(usize, usize)>,
    code: bool,
}

impl Editor {
    pub(super) fn new(code: bool, cx: &mut Context<Self>) -> Self {
        let mut editor = Self {
            lines: Vec::new(),
            subscriptions: Vec::new(),
            pending: None,
            code,
        };
        editor.set("", cx);
        editor
    }

    fn line(&mut self, text: &str, cx: &mut Context<Self>) -> Entity<TextInput> {
        let t = Theme::of(false);
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx, "", t.text3, t.violet);
            input.tab_moves_focus();
            input.set(text.to_string(), 0, cx);
            input
        });
        self.subscriptions
            .push(cx.subscribe(&input, |this, input, event, cx| {
                let Some(index) = this.lines.iter().position(|line| line == &input) else {
                    return;
                };
                let text = input.read(cx).text();
                let cursor = input.read(cx).cursor();
                match event {
                    InputEvent::Changed if text.contains('\n') => {
                        let before = text[..cursor].to_string();
                        let row = before.matches('\n').count();
                        let column = before.rsplit('\n').next().unwrap_or("").len();
                        let parts: Vec<_> = text.split('\n').collect();
                        input.update(cx, |input, cx| input.set(parts[0].to_string(), 0, cx));
                        let added: Vec<_> =
                            parts[1..].iter().map(|text| this.line(text, cx)).collect();
                        this.lines.splice(index + 1..index + 1, added);
                        this.pending = Some((index + row, column));
                    }
                    InputEvent::Enter if this.lines.len() < MAX_LINES => {
                        input.update(cx, |input, cx| {
                            input.set(text[..cursor].to_string(), cursor, cx)
                        });
                        let tail = this.line(&text[cursor..], cx);
                        this.lines.insert(index + 1, tail);
                        this.pending = Some((index + 1, 0));
                    }
                    InputEvent::BackspaceAtStart if index > 0 => {
                        this.lines.remove(index);
                        let previous = this.lines[index - 1].clone();
                        let head = previous.read(cx).text();
                        let join = head.len();
                        previous
                            .update(cx, |input, cx| input.set(format!("{head}{text}"), join, cx));
                        this.pending = Some((index - 1, join));
                    }
                    InputEvent::Up if index > 0 => this.pending = Some((index - 1, cursor)),
                    InputEvent::Down if index + 1 < this.lines.len() => {
                        this.pending = Some((index + 1, cursor))
                    }
                    _ => {}
                }
                cx.notify();
            }));
        input
    }

    pub(super) fn set(&mut self, source: &str, cx: &mut Context<Self>) {
        self.subscriptions.clear();
        self.lines.clear();
        self.pending = None;
        self.lines = source.split('\n').map(|text| self.line(text, cx)).collect();
        cx.notify();
    }

    pub(super) fn text(&self, cx: &App) -> String {
        self.lines
            .iter()
            .map(|input| input.read(cx).text())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::of(matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        for line in &self.lines {
            line.update(cx, |input, _| {
                input.muted = t.text3;
                input.accent = t.violet;
            });
        }
        if let Some((line, cursor)) = self.pending.take() {
            self.lines[line].update(cx, |input, cx| {
                let text = input.text();
                input.set(text, cursor, cx);
                window.focus(&input.focus_handle(cx), cx);
            });
        }
        div()
            .id("jmap-editor")
            .key_context("JmapEditor")
            .capture_action(cx.listener(|this, _: &crate::input::Paste, window, cx| {
                cx.stop_propagation();
                let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
                    return;
                };
                if !fits(&text, this.lines.len()) {
                    return;
                }
                let Some(input) = this
                    .lines
                    .iter()
                    .find(|line| line.read(cx).focus_handle(cx).is_focused(window))
                    .cloned()
                else {
                    return;
                };
                input.update(cx, |input, cx| {
                    EntityInputHandler::replace_text_in_range(
                        input,
                        None,
                        &text.replace("\r\n", "\n"),
                        window,
                        cx,
                    );
                });
            }))
            .w_full()
            .h_full()
            .overflow_y_scroll()
            .p(dp(10.))
            .when(self.code, |el| el.font_family(crate::theme::MONO))
            .children(
                self.lines
                    .iter()
                    .map(|line| div().min_h(dp(23.)).w_full().child(line.clone())),
            )
    }
}
