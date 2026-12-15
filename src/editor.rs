//! The message editor: formatted text (bold, italic, lists, links, quotes) with real line
//! wrapping, in a system web view running our own page (`editor.html`).
//!
//! The page is the only script that runs: the Content-Security-Policy allows scripts with a
//! fresh random nonce only, so inline handlers in loaded or pasted markup never run.
//! Everything loaded or pasted is filtered down to plain formatting by the page itself.
//! Nothing remote loads, the view can never navigate, and messages back to the app are
//! checked here before they are used.

use std::path::PathBuf;

use futures::channel::mpsc::UnboundedSender;
use serde::Deserialize;

pub use nimbra_core::rich::text_to_html;

/// What the editor page tells the app.
#[derive(Debug)]
pub enum EditorEvent {
    /// The page has loaded and can take content.
    Ready,
    /// The content of composer `session`, as HTML and as plain text. `edited` is false for
    /// the copy sent right after loading.
    Content {
        session: u64,
        html: String,
        text: String,
        edited: bool,
    },
    /// The formatting at the cursor: bold, italic, underline, bullets, numbers,
    /// strikethrough; then whether there is something to undo, and to redo.
    Format {
        session: u64,
        state: [bool; 8],
    },
    /// The loaded content has been drawn: the view can be shown without a blank frame.
    Painted,
    /// The editor got keyboard focus.
    Focused,
    /// Arrow up at the very start, or Shift-Tab (but in a nested list item, which it takes
    /// back out): go to the Subject field.
    Up,
    /// Tab outside a list, when `tab_leaves` asked for it: go to the next control.
    Down,
    /// Escape in the editor.
    Escape,
    /// ⌘↵, ⌘S or ⌘⇧F in the editor (or the keys Settings gives them), and ⇧⌘↵ (Send
    /// later's menu) and ⇧⌘A (Attach files).
    Send,
    SendLater,
    Attach,
    Save,
    ToggleFull,
    /// ⇧⌘V or ⌥⇧⌘V: paste the clipboard's text without formatting (`insert_plain`).
    PastePlain,
    /// Paste with image or file items on the clipboard: handled by the app so images go
    /// inline and non-image files become attachments.
    Paste {
        session: u64,
    },
    /// Files dropped on the editor, to attach (the Mac's and Windows' web views; on Linux
    /// the app takes drops itself).
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    Dropped(Vec<PathBuf>),
    /// The handle above the signature was clicked: `at` is the handle's bottom left in the
    /// view, where the menu of signatures goes.
    SignatureMenu {
        session: u64,
        at: (f32, f32),
    },
    /// The HTML source being edited (`EditorView::source`), as typed.
    Source {
        session: u64,
        text: String,
    },
    /// The quoted message as edited in this message: its block's HTML, and as text.
    Quoted {
        session: u64,
        html: String,
        text: String,
    },
    /// The signature as edited in this message (`signature::for_display`'s form, its
    /// pictures as the page shows them): it never changes the saved one.
    SignatureEdited {
        session: u64,
        html: String,
    },
    /// The pointer went onto one of the page's buttons (`true`) or off it: the app shows the
    /// pointing hand there, since on the Mac its window sets the cursor over the view too.
    Pointer(bool),
    /// Go to link, in the pop-up under a link: an http, https or mailto address.
    OpenLink(String),
}

/// The largest message the page may send back (HTML of what the user wrote).
const MAX_MESSAGE: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum Raw {
    Ready,
    Change {
        s: u64,
        html: String,
        text: String,
    },
    Loaded {
        s: u64,
        html: String,
        text: String,
    },
    State {
        s: u64,
        b: bool,
        i: bool,
        u: bool,
        ul: bool,
        ol: bool,
        #[serde(default)]
        st: bool,
        #[serde(default)]
        un: bool,
        #[serde(default)]
        re: bool,
    },
    Painted,
    Focus,
    Key {
        k: String,
    },
    Sig {
        s: u64,
        x: f64,
        y: f64,
    },
    Source {
        s: u64,
        text: String,
    },
    Pointer {
        on: bool,
    },
    Sigedit {
        s: u64,
        html: String,
    },
    Quote {
        s: u64,
        html: String,
        text: String,
    },
    Open {
        url: String,
    },
    Paste {
        s: u64,
    },
}

/// Turns a message from the page into an event; anything unexpected is dropped.
fn parse(body: &str) -> Option<EditorEvent> {
    if body.len() > MAX_MESSAGE {
        return None;
    }
    Some(match serde_json::from_str::<Raw>(body).ok()? {
        Raw::Ready => EditorEvent::Ready,
        Raw::Change { s, html, text } => EditorEvent::Content {
            session: s,
            html,
            text,
            edited: true,
        },
        Raw::Loaded { s, html, text } => EditorEvent::Content {
            session: s,
            html,
            text,
            edited: false,
        },
        Raw::State {
            s,
            b,
            i,
            u,
            ul,
            ol,
            st,
            un,
            re,
        } => EditorEvent::Format {
            session: s,
            state: [b, i, u, ul, ol, st, un, re],
        },
        Raw::Painted => EditorEvent::Painted,
        Raw::Focus => EditorEvent::Focused,
        Raw::Key { k } => match k.as_str() {
            "up" => EditorEvent::Up,
            "down" => EditorEvent::Down,
            "esc" => EditorEvent::Escape,
            "send" => EditorEvent::Send,
            "save" => EditorEvent::Save,
            "later" => EditorEvent::SendLater,
            "attach" => EditorEvent::Attach,
            "full" => EditorEvent::ToggleFull,
            "plain" => EditorEvent::PastePlain,
            _ => return None,
        },
        Raw::Sig { s, x, y } => {
            // A place in the view, which is never far from its origin.
            let place =
                |v: f64| (v.is_finite() && (0. ..=100_000.).contains(&v)).then_some(v as f32);
            EditorEvent::SignatureMenu {
                session: s,
                at: (place(x)?, place(y)?),
            }
        }
        Raw::Source { s, text } => EditorEvent::Source { session: s, text },
        Raw::Pointer { on } => EditorEvent::Pointer(on),
        Raw::Sigedit { s, html } => EditorEvent::SignatureEdited { session: s, html },
        Raw::Quote { s, html, text } => EditorEvent::Quoted {
            session: s,
            html,
            text,
        },
        Raw::Open { url } => {
            let lower = url.to_ascii_lowercase();
            let web = ["http://", "https://", "mailto:"]
                .iter()
                .any(|scheme| lower.starts_with(scheme));
            (web && url.len() <= 8192).then_some(EditorEvent::OpenLink(url))?
        }
        Raw::Paste { s } => EditorEvent::Paste { session: s },
    })
}

/// `text` safe inside the page's HTML, as an element's text or an attribute's value.
fn html_escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// `rgba(r,g,b,a)` as the composer writes `--bg` (`composer.rs`), as bytes.
#[cfg(any(target_os = "linux", test))]
fn rgba(css: &str) -> Option<(u8, u8, u8, u8)> {
    let inner = css.trim().strip_prefix("rgba(")?.strip_suffix(')')?;
    let mut parts = inner.split(',').map(|p| p.trim().parse::<f32>().ok());
    let mut next = || parts.next().flatten();
    let byte = |v: f32| v.round().clamp(0., 255.) as u8;
    let (r, g, b, a) = (next()?, next()?, next()?, next()?);
    Some((byte(r), byte(g), byte(b), byte(a * 255.)))
}

/// A fresh random nonce for the page's script (`page`).
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn nonce() -> Option<String> {
    let mut nonce = [0u8; 18];
    getrandom::getrandom(&mut nonce).ok()?;
    Some(nonce.iter().map(|b| format!("{b:02x}")).collect())
}

/// A call of the page's `window.nimbra.<function>`, its arguments as JSON.
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn script(function: &str, args: &[serde_json::Value]) -> String {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    format!(
        "window.nimbra && window.nimbra.{function}({})",
        args.join(",")
    )
}

/// The editor page with a fresh nonce, the bundled fonts and its words in the language
/// shown.
fn page(nonce: &str) -> String {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    static REGULAR: &[u8] = include_bytes!("../assets/fonts/Geist-Regular.ttf");
    static BOLD: &[u8] = include_bytes!("../assets/fonts/Geist-SemiBold.ttf");
    // Filled in last, so nothing in a translation is taken for one of the page's own marks.
    let words = [
        ("__BODY_PLACEHOLDER__", t!("compose-body-placeholder")),
        (
            "__SOURCE_PLACEHOLDER__",
            t!("compose-editor-source-placeholder"),
        ),
        ("__SIGNATURE_TIP__", t!("compose-editor-signature-tip")),
        ("__SIGNATURE_ADD__", t!("compose-editor-signature-add")),
        (
            "__SIGNATURE_EDITED__",
            t!("compose-editor-signature-edited"),
        ),
        ("__QUOTE_TIP__", t!("compose-editor-quote-tip")),
        (
            "__LINK_PLACEHOLDER__",
            t!("compose-editor-link-placeholder"),
        ),
        ("__LINK_GO__", t!("compose-editor-link-go")),
        ("__LINK_CHANGE__", t!("compose-editor-link-change")),
        ("__LINK_REMOVE__", t!("compose-editor-link-remove")),
        ("__FONT_SANS__", t!("compose-font-sans")),
        ("__FONT_SERIF__", t!("compose-font-serif")),
        ("__FONT_FIXED__", t!("compose-font-fixed")),
        ("__FONT_WIDE__", t!("compose-font-wide")),
        ("__FONT_NARROW__", t!("compose-font-narrow")),
        ("__SIZE_SMALL__", t!("compose-size-small")),
        ("__SIZE_NORMAL__", t!("compose-size-normal")),
        ("__SIZE_LARGE__", t!("compose-size-large")),
        ("__SIZE_HUGE__", t!("compose-size-huge")),
        ("__COLOR_BACK__", t!("compose-color-background")),
        ("__COLOR_TEXT__", t!("compose-color-text")),
        ("__COLOR_DEFAULT__", t!("compose-color-default")),
        ("__ALIGN_LEFT__", t!("compose-align-left")),
        ("__ALIGN_CENTER__", t!("compose-align-center")),
        ("__ALIGN_RIGHT__", t!("compose-align-right")),
    ];
    let page = include_str!("editor.html")
        .replace("__NONCE__", nonce)
        .replace("__REGULAR__", &STANDARD.encode(REGULAR))
        .replace("__BOLD__", &STANDARD.encode(BOLD))
        .replace(
            "__MAC__",
            if cfg!(target_os = "macos") {
                "true"
            } else {
                "false"
            },
        );
    words.iter().fold(page, |page, (mark, text)| {
        page.replace(mark, &html_escaped(text))
    })
}

// The HTML part sent and a draft's signature: the engine's (both apps send the same).
pub use nimbra_core::composing::{
    draft_parts, message_html, message_html_quoting, split_signature,
};

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod platform {
    use super::{EditorEvent, UnboundedSender, nonce, page, parse, script};
    use wry::dpi::{LogicalPosition, LogicalSize};
    use wry::{DragDropEvent, NewWindowResponse, Rect, WebView, WebViewBuilder};

    pub struct NativeEditor {
        view: WebView,
    }

    impl NativeEditor {
        /// Creates the (hidden) editor as a child of the app window. Events from the page
        /// arrive on `events`.
        pub fn new(window: &gpui::Window, events: UnboundedSender<EditorEvent>) -> Option<Self> {
            let nonce = nonce()?;
            let drops = events.clone();
            // WebView2 starts the page as a data: URL, not about:blank: that first one only.
            #[cfg(target_os = "windows")]
            let first = std::sync::atomic::AtomicBool::new(true);
            let ours = move |link: &str| {
                #[cfg(target_os = "windows")]
                if link.starts_with("data:text/html")
                    && first.swap(false, std::sync::atomic::Ordering::SeqCst)
                {
                    return true;
                }
                link == "about:blank"
            };
            let builder = WebViewBuilder::new()
                .with_html(page(&nonce))
                .with_incognito(true)
                .with_devtools(false)
                .with_visible(false)
                // No page colour of WebKit's own: where the page has not painted yet (the
                // strip a resize uncovers, for a frame) the composer's card shows through,
                // which is the page's colour, instead of a light flash.
                .with_transparent(true)
                .with_ipc_handler(move |request| {
                    if let Some(event) = parse(request.body()) {
                        let _ = events.unbounded_send(event);
                    }
                })
                .with_drag_drop_handler(move |event| match event {
                    // Files become attachments instead of being opened by the page.
                    DragDropEvent::Drop { paths, .. } if !paths.is_empty() => {
                        let _ = drops.unbounded_send(EditorEvent::Dropped(paths));
                        true
                    }
                    DragDropEvent::Enter { paths, .. } => !paths.is_empty(),
                    _ => false,
                })
                // Our page arrives as about:blank; nothing may replace it. Links in a
                // message being written are not followed.
                .with_navigation_handler(move |link| ours(&link))
                .with_new_window_req_handler(|_, _| NewWindowResponse::Deny);
            // WebView2 pumps the window's messages while it is made: the app's own tasks wait
            // (see `webview::HtmlView::with_events`).
            #[cfg(target_os = "windows")]
            let view =
                gpui_platform_windows::hold_main_thread_tasks(|| builder.build_as_child(window))
                    .ok()?;
            #[cfg(target_os = "macos")]
            let view = builder.build_as_child(window).ok()?;
            #[cfg(target_os = "macos")]
            {
                use wry::WebViewExtMacOS as _;
                let webview = view.webview();
                // SAFETY: main thread, the WKWebView wry has just made.
                unsafe {
                    crate::webkeys::mark_editor(&*webview as *const _ as *mut objc::runtime::Object)
                };
            }
            Some(Self { view })
        }

        fn call(&self, function: &str, args: &[serde_json::Value]) {
            let _ = self.view.evaluate_script(&script(function, args));
        }

        /// Shows composer `session`'s content and the quoted message's block (HTML) below it.
        pub fn load(&self, session: u64, html: &str, quoted: &str, focus: bool) {
            // The shortcuts in effect, which Settings may have changed since the last load.
            self.call("keys", &[crate::shortcuts::editor_keys()]);
            self.call(
                "load",
                &[session.into(), html.into(), quoted.into(), focus.into()],
            );
            if focus {
                self.take_keyboard();
            }
        }

        /// Puts the keyboard in the editor.
        fn take_keyboard(&self) {
            let _ = self.view.focus();
        }

        /// Shows `html` (from `signature::for_display`) as the signature, editable for this
        /// message, named `name` on the chip that opens the menu of signatures on hover, and
        /// marked `edited` when it is no longer the saved one. Empty: no signature, only the
        /// handle that adds one.
        pub fn signature(&self, html: &str, name: &str, edited: bool) {
            self.call("signature", &[html.into(), name.into(), edited.into()]);
        }

        /// Shows `html` (from `signature::for_display`) alone and read-only, as it is sent:
        /// Settings' Preview. `load` or `source` goes back to editing.
        pub fn preview(&self, html: &str) {
            self.call("preview", &[html.into()]);
        }

        /// Shows `text` as editable HTML source for `session`, in place of the formatted
        /// text; each change comes back as `EditorEvent::Source`. `load` goes back.
        pub fn source(&self, session: u64, text: &str) {
            self.call("source", &[session.into(), text.into()]);
        }

        /// What the empty editor says.
        pub fn placeholder(&self, text: &str) {
            self.call("placeholder", &[text.into()]);
        }

        /// Inserts `text` at the cursor as plain text, with no formatting.
        pub fn insert_plain(&self, text: &str) {
            self.call("insertPlain", &[text.into()]);
        }

        /// Allows inline `data:` image pasting and loading (true in the composer, false in
        /// Settings' signature editor).
        pub fn allow_images(&self, on: bool) {
            self.call("allowImages", &[on.into()]);
        }

        /// Drops any previously registered inline images from the page's cache.
        pub fn clear_images(&self) {
            self.call("clearImages", &[]);
        }

        /// Registers an inline image's `data:` URI under `id` before `load` resolves its
        /// placeholder.
        pub fn put_image(&self, id: &str, data_uri: &str) {
            self.call("putImage", &[id.into(), data_uri.into()]);
        }

        /// Inserts an inline image at the cursor, backed by `id` for lightweight IPC.
        pub fn insert_image(&self, id: &str, data_uri: &str) {
            self.call("insertImage", &[id.into(), data_uri.into()]);
        }

        /// Pastes the last paste the page handed over (`EditorEvent::Paste`) as it pastes
        /// any text, formatting kept: the clipboard held no picture or file after all.
        pub fn paste_fallback(&self) {
            self.call("pasteFallback", &[]);
        }

        /// One of the page's formatting commands ("bold", "link", …).
        pub fn exec(&self, command: &str) {
            self.take_keyboard();
            self.call("exec", &[command.into()]);
        }

        /// Tab outside a list leaves the editor (`EditorEvent::Down`) instead of typing a tab.
        pub fn tab_leaves(&self) {
            self.call("tabLeaves", &[true.into()]);
        }

        /// Colours and layout, as CSS custom properties.
        pub fn theme(&self, vars: serde_json::Value) {
            self.call("theme", &[vars]);
        }

        pub fn focus(&self) {
            self.take_keyboard();
            self.call("focus", &[]);
        }

        /// Gives the keyboard back to the app's own view.
        pub fn blur(&self) {
            let _ = self.view.focus_parent();
        }

        /// The system scales the view with its window: nothing to do.
        pub fn set_scale(&self, _: f32) {}

        pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
            let _ = self.view.set_bounds(Rect {
                position: LogicalPosition::new(x as f64, y as f64).into(),
                size: LogicalSize::new(width.max(1.) as f64, height.max(1.) as f64).into(),
            });
        }

        /// The app's notices open in windows of their own here, above the editor
        /// (`menus::NOTICES_IN_WINDOW`): nothing to cut for them.
        pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}

        pub fn set_visible(&self, visible: bool) {
            let _ = self.view.set_visible(visible);
        }

        /// See-through (`false`) or not: the view stays on screen and keeps running (a
        /// hidden one stops drawing), but shows nothing until its page has drawn.
        #[allow(unexpected_cfgs)]
        pub fn set_opaque(&self, opaque: bool) {
            #[cfg(target_os = "macos")]
            {
                use objc::{msg_send, sel, sel_impl};
                use wry::WebViewExtMacOS as _;
                let webview = self.view.webview();
                let alpha: f64 = if opaque { 1. } else { 0. };
                // SAFETY: main thread, the live WKWebView wry made (an NSView).
                unsafe {
                    let _: () = msg_send![&*webview as *const _ as *mut objc::runtime::Object,
                        setAlphaValue: alpha];
                }
            }
            #[cfg(target_os = "windows")]
            let _ = opaque;
        }

        /// A native view draws itself: nothing for the app to draw (`EditorView::paint`).
        pub fn prepaint(&self, _: &mut gpui::Window) -> Option<gpui::Hitbox> {
            None
        }
        pub fn paint(
            &self,
            _: Option<gpui::Hitbox>,
            _: &gpui::FocusHandle,
            _: &mut gpui::Window,
            _: &mut gpui::App,
        ) {
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod platform {
    use super::{EditorEvent, UnboundedSender};

    /// No web view here; the composer keeps its plain-text editor.
    pub struct NativeEditor;

    impl NativeEditor {
        pub fn new(_: &gpui::Window, _: UnboundedSender<EditorEvent>) -> Option<Self> {
            None
        }
        pub fn load(&self, _: u64, _: &str, _: &str, _: bool) {}
        pub fn signature(&self, _: &str, _: &str, _: bool) {}
        pub fn preview(&self, _: &str) {}
        pub fn source(&self, _: u64, _: &str) {}
        pub fn placeholder(&self, _: &str) {}
        pub fn exec(&self, _: &str) {}
        pub fn insert_plain(&self, _: &str) {}
        pub fn allow_images(&self, _: bool) {}
        pub fn clear_images(&self) {}
        pub fn put_image(&self, _: &str, _: &str) {}
        pub fn insert_image(&self, _: &str, _: &str) {}
        pub fn paste_fallback(&self) {}
        pub fn theme(&self, _: serde_json::Value) {}
        pub fn tab_leaves(&self) {}
        pub fn focus(&self) {}
        pub fn blur(&self) {}
        pub fn set_scale(&self, _: f32) {}
        pub fn set_bounds(&self, _: f32, _: f32, _: f32, _: f32) {}
        pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}
        pub fn set_visible(&self, _: bool) {}
        pub fn set_opaque(&self, _: bool) {}
        pub fn prepaint(&self, _: &mut gpui::Window) -> Option<gpui::Hitbox> {
            None
        }
        pub fn paint(
            &self,
            _: Option<gpui::Hitbox>,
            _: &gpui::FocusHandle,
            _: &mut gpui::Window,
            _: &mut gpui::App,
        ) {
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub use platform::NativeEditor as EditorView;

#[cfg(target_os = "linux")]
pub use drawn::DrawnEditor as EditorView;

/// The editor drawn by the app through WPE WebKit, on Linux: the same page, calls and
/// events as the native one, and the same rules (the module's header).
#[cfg(target_os = "linux")]
mod drawn {
    use super::{EditorEvent, UnboundedSender, nonce, page, parse, script};
    use crate::webview::wpe::WpeEditor;

    pub struct DrawnEditor {
        view: WpeEditor,
    }

    impl DrawnEditor {
        /// Creates the (hidden) editor for the app window, `None` where WPE WebKit is not
        /// used (`webview::wpe::chosen`): the composer keeps its plain editor. Events from
        /// the page arrive on `events`.
        pub fn new(window: &gpui::Window, events: UnboundedSender<EditorEvent>) -> Option<Self> {
            if !crate::webview::wpe::chosen() {
                return None;
            }
            let page = page(&nonce()?);
            // Every message is checked before it is used (`parse`).
            let view = WpeEditor::new(window, &page, move |body| {
                if let Some(event) = parse(body) {
                    let _ = events.unbounded_send(event);
                }
            })?;
            Some(Self { view })
        }

        fn call(&self, function: &str, args: &[serde_json::Value]) {
            self.view.evaluate(&script(function, args));
        }

        pub fn load(&self, session: u64, html: &str, quoted: &str, focus: bool) {
            // The shortcuts in effect, which Settings may have changed since the last load.
            self.call("keys", &[crate::shortcuts::editor_keys()]);
            self.call(
                "load",
                &[session.into(), html.into(), quoted.into(), focus.into()],
            );
            if focus {
                self.view.focus();
            }
        }

        pub fn signature(&self, html: &str, name: &str, edited: bool) {
            self.call("signature", &[html.into(), name.into(), edited.into()]);
        }

        pub fn preview(&self, html: &str) {
            self.call("preview", &[html.into()]);
        }

        pub fn source(&self, session: u64, text: &str) {
            self.call("source", &[session.into(), text.into()]);
        }

        pub fn placeholder(&self, text: &str) {
            self.call("placeholder", &[text.into()]);
        }

        pub fn insert_plain(&self, text: &str) {
            self.call("insertPlain", &[text.into()]);
        }

        pub fn allow_images(&self, on: bool) {
            self.call("allowImages", &[on.into()]);
        }

        pub fn clear_images(&self) {
            self.call("clearImages", &[]);
        }

        pub fn put_image(&self, id: &str, data_uri: &str) {
            self.call("putImage", &[id.into(), data_uri.into()]);
        }

        pub fn insert_image(&self, id: &str, data_uri: &str) {
            self.call("insertImage", &[id.into(), data_uri.into()]);
        }

        pub fn paste_fallback(&self) {
            self.call("pasteFallback", &[]);
        }

        pub fn exec(&self, command: &str) {
            self.view.focus();
            self.call("exec", &[command.into()]);
        }

        pub fn tab_leaves(&self) {
            self.call("tabLeaves", &[true.into()]);
        }

        pub fn theme(&self, vars: serde_json::Value) {
            // WebKit's own colour is the page's (`--bg`), where the page has not drawn.
            if let Some((r, g, b, _)) = vars["--bg"].as_str().and_then(super::rgba) {
                self.view.set_background((r, g, b));
            }
            self.call("theme", &[vars]);
        }

        pub fn focus(&self) {
            self.view.focus();
            self.call("focus", &[]);
        }

        pub fn blur(&self) {
            self.view.blur();
        }

        pub fn set_scale(&self, scale: f32) {
            self.view.set_scale(scale);
        }

        pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
            self.view.set_bounds(x, y, width, height);
        }

        /// The app draws its notices over the editor itself: nothing to cut out.
        pub fn set_notches(&self, _: &[(f32, f32, f32, f32)]) {}

        pub fn set_visible(&self, visible: bool) {
            self.view.set_visible(visible);
        }

        pub fn set_opaque(&self, opaque: bool) {
            self.view.set_opaque(opaque);
        }

        pub fn prepaint(&self, window: &mut gpui::Window) -> Option<gpui::Hitbox> {
            self.view.prepaint(window)
        }

        pub fn paint(
            &self,
            hitbox: Option<gpui::Hitbox>,
            focus: &gpui::FocusHandle,
            window: &mut gpui::Window,
            cx: &mut gpui::App,
        ) {
            self.view.paint(hitbox, focus, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_only_runs_its_own_script() {
        let page = page("abc123");
        assert!(page.contains("script-src 'nonce-abc123'"));
        assert!(page.contains("<script nonce=\"abc123\">"));
        assert!(page.contains("default-src 'none'") && page.contains("img-src data:;"));
        assert_eq!(page.matches("<script").count(), 1);
        assert!(!page.contains("__"));
        assert!(page.contains("data-placeholder=\"Write your message…\""));
        assert!(page.contains("signature&#39;s HTML"));
        assert_eq!(
            html_escaped(r#"<a href="x">'&'</a>"#),
            "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
        );
        // Home and End scroll only on a Mac; elsewhere they move the cursor.
        assert!(page.contains(&format!("const MAC = {};", cfg!(target_os = "macos"))));
    }

    #[test]
    fn page_colour_is_read() {
        assert_eq!(rgba("rgba(22,21,28,1.000)"), Some((22, 21, 28, 255)));
        assert_eq!(rgba("rgba(255, 0, 10, 0.500)"), Some((255, 0, 10, 128)));
        assert_eq!(rgba("#16151c"), None);
        assert_eq!(rgba("rgba(1,2,3)"), None);
    }

    #[test]
    fn page_messages_are_checked() {
        assert!(matches!(
            parse(r#"{"t":"open","url":"https://example.com/a"}"#),
            Some(EditorEvent::OpenLink(url)) if url == "https://example.com/a"
        ));
        assert!(parse(r#"{"t":"open","url":"javascript:alert(1)"}"#).is_none());
        assert!(matches!(
            parse(
                r#"{"t":"state","s":1,"b":true,"i":false,"u":false,"ul":false,"ol":false,"st":true}"#
            ),
            Some(EditorEvent::Format {
                state: [true, false, false, false, false, true, false, false],
                ..
            })
        ));
        assert!(matches!(
            parse(r#"{"t":"ready"}"#),
            Some(EditorEvent::Ready)
        ));
        assert!(matches!(
            parse(r#"{"t":"change","s":3,"html":"<b>x</b>","text":"x"}"#),
            Some(EditorEvent::Content {
                session: 3,
                edited: true,
                ..
            })
        ));
        assert!(matches!(
            parse(r#"{"t":"key","k":"up"}"#),
            Some(EditorEvent::Up)
        ));
        assert!(parse(r#"{"t":"key","k":"rm -rf"}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"pointer","on":true}"#),
            Some(EditorEvent::Pointer(true))
        ));
        assert!(parse(r#"{"t":"pointer","on":"yes"}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"sigedit","s":4,"html":"<b>Luan</b>"}"#),
            Some(EditorEvent::SignatureEdited { session: 4, .. })
        ));
        assert!(matches!(
            parse(r#"{"t":"sig","s":2,"x":20.5,"y":180}"#),
            Some(EditorEvent::SignatureMenu {
                session: 2,
                at: (20.5, 180.)
            })
        ));
        assert!(parse(r#"{"t":"sig","s":2,"x":-5,"y":180}"#).is_none());
        assert!(parse(r#"{"t":"sig","s":2,"x":"20","y":180}"#).is_none());
        assert!(parse(r#"{"t":"sig","s":2,"x":1e300,"y":1}"#).is_none());
        assert!(parse(r#"{"t":"sig","s":2}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"source","s":4,"text":"<b>x</b>"}"#),
            Some(EditorEvent::Source { session: 4, .. })
        ));
        assert!(parse(r#"{"t":"source","s":4}"#).is_none());
        assert!(matches!(
            parse(r#"{"t":"quote","s":4,"html":"<div>x</div>","text":"x"}"#),
            Some(EditorEvent::Quoted { session: 4, .. })
        ));
        assert!(matches!(
            parse(r#"{"t":"paste","s":7}"#),
            Some(EditorEvent::Paste { session: 7 })
        ));
        assert!(parse(r#"{"t":"navigate","to":"https://x"}"#).is_none());
        assert!(parse("not json").is_none());
    }
}
