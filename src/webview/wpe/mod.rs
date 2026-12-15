//! WPE WebKit on Linux: emails rendered offscreen and drawn by the app itself, as part of its
//! own frame (`view.rs`), with the app's mouse and keyboard fed back in.
//!
//! - The glue (`glue.c`) is C, built by `build.rs` and linked with WPE WebKit (`loader.rs`).
//! - WebKit runs on a thread of its own ("nimbra-wpe"), with its own GLib main context. The
//!   app hands it work with `run`; what WebKit says comes back to the main thread as
//!   `Event`s, handled by the task `install` starts.
//! - Without WPE WebKit, or where its sandbox can't run (`chosen`), the app keeps its own
//!   reader and plain editor.

mod editor;
pub mod keys;
mod loader;
mod sandbox;
mod view;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_double, c_int, c_void};
use std::rc::Weak;
use std::sync::OnceLock;

use futures::StreamExt as _;
use futures::channel::mpsc::{UnboundedSender, unbounded};
use gpui::AppContext as _;

pub use editor::WpeEditor;
pub use loader::Fns;
pub use view::{EmailMenu, EmailMenuItem, WpeView};

/// Whether the app's web views are WPE's: in a build with WPE WebKit (`cfg(nimbra_wpe)`),
/// where its sandbox can run (`sandbox::check`). Decided once, at the first ask; otherwise
/// emails show in Nimbra's own reader and messages are written in the plain editor, and
/// the log says why.
pub fn chosen() -> bool {
    static CHOSEN: OnceLock<bool> = OnceLock::new();
    *CHOSEN.get_or_init(|| {
        if loader::get().is_none() {
            eprintln!("nimbra: built without WPE WebKit: emails show in Nimbra's own reader");
            return false;
        }
        match sandbox::check() {
            Ok(()) => true,
            Err(why) => {
                eprintln!(
                    "nimbra: not using WPE WebKit, as its sandbox can't run: {why}. Emails \
                     show in Nimbra's own reader and messages use the plain editor"
                );
                false
            }
        }
    })
}

/// The glue's functions, for code that runs on WebKit's thread (`run`).
pub fn fns() -> Option<&'static Fns> {
    chosen().then(loader::get).flatten()
}

/// Runs `work` on WebKit's thread, after what was handed to it before; false (and `work`
/// dropped) when WPE is not in use. Starts the thread the first time.
pub fn run(work: impl FnOnce() + Send + 'static) -> bool {
    match context() {
        Some(context) => {
            context.invoke(work);
            true
        }
        None => false,
    }
}

/// WebKit's thread's context, once WebKit has started on it.
fn context() -> Option<&'static glib::MainContext> {
    static CONTEXT: OnceLock<Option<glib::MainContext>> = OnceLock::new();
    CONTEXT
        .get_or_init(|| {
            let fns = fns()?;
            let context = glib::MainContext::new();
            let (started, start) = std::sync::mpsc::channel();
            let own = context.clone();
            std::thread::Builder::new()
                .name("nimbra-wpe".into())
                .spawn(move || {
                    // Its own context, the thread's default before WebKit's first call: WebKit
                    // runs its loop on the context it finds there.
                    let _ = own.with_thread_default(|| {
                        // SAFETY: `HOST` lives for the program; WebKit's thread, as the glue
                        // asks.
                        let ok = unsafe { (fns.nimbra_wpe_init)(&HOST) } != 0;
                        let _ = started.send(ok);
                        if ok {
                            glib::MainLoop::new(Some(&own), false).run();
                        }
                    });
                })
                .ok()?;
            start.recv().ok()?.then_some(context)
        })
        .as_ref()
}

/// What WebKit's thread tells the main thread.
enum Event {
    /// A frame of a view: its size in device pixels, the tag of the scroll it was drawn at
    /// (`nimbra_wpe_view_scroll_to`), and the tiles that changed (all of them when `full`).
    Frame {
        id: u64,
        width: u32,
        height: u32,
        tag: f32,
        full: bool,
        tiles: Vec<(usize, u32, Vec<u8>)>,
    },
    Loaded(u64),
    Ended(u64),
    Hovered(u64, Option<String>),
    Cursor(u64, String),
    /// A clicked link to open (already checked: `navigation`).
    Open(u64, String),
    /// A right-click in the page: the link under it, and the glue's flags.
    Menu(u64, Option<String>, i32),
    /// Text the page copied, and before it its HTML, when it has one.
    Copied(String),
    CopiedHtml(String),
    /// A message from the editor's page.
    Ipc(u64, String),
    /// Where the editor's caret is (view points: x, y, width, height).
    Caret(u64, [f32; 4]),
    /// An editable field in the editor got (`true`) or lost the keyboard.
    Editable(u64, bool),
    /// WebKit ended the editor's composition itself.
    ImReset(u64),
    /// The spelling suggestions of a right-click in the editor, before its `Menu`.
    Guesses(u64, Vec<String>),
}

static EVENTS: OnceLock<UnboundedSender<Event>> = OnceLock::new();

fn tell(event: Event) {
    if let Some(events) = EVENTS.get() {
        let _ = events.unbounded_send(event);
    }
}

thread_local! {
    /// The views on the main thread, by id, for their events.
    static VIEWS: RefCell<HashMap<u64, Weak<view::Shared>>> = RefCell::default();
    /// Pictures of views gone, to let go of in their windows.
    static ORPHANS: RefCell<Vec<(gpui::AnyWindowHandle, std::sync::Arc<gpui::RenderImage>)>> =
        RefCell::default();
}

/// Starts handling what WebKit says, on the main thread. Once, at launch; without it no
/// WPE view is made (tests).
pub fn install(cx: &mut gpui::App) {
    if EVENTS.get().is_some() || !chosen() {
        return;
    }
    let (events, mut received) = unbounded::<Event>();
    if EVENTS.set(events).is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Some(first) = received.next().await {
            // A burst at once: only one redraw for it.
            let mut batch = vec![first];
            while let Ok(Some(more)) = received.try_recv().map(Some) {
                batch.push(more);
            }
            cx.update(|cx| handle(batch, cx));
        }
    })
    .detach();
}

fn installed() -> bool {
    EVENTS.get().is_some()
}

/// The menu a right-click in an email opens, by the window it is in (`set_menu_handler`).
type MenuHandler = Box<dyn Fn(EmailMenu, &mut gpui::App)>;

thread_local! {
    static MENU: RefCell<Option<MenuHandler>> = RefCell::default();
}

/// Who opens an email's right-click menu: the app, with its own menus.
pub fn set_menu_handler(handler: impl Fn(EmailMenu, &mut gpui::App) + 'static) {
    MENU.with(|menu| menu.replace(Some(Box::new(handler))));
}

fn handle(batch: Vec<Event>, cx: &mut gpui::App) {
    let mut redraw: Vec<gpui::AnyWindowHandle> = Vec::new();
    let shared = |id: u64| VIEWS.with(|views| views.borrow().get(&id).and_then(Weak::upgrade));
    // The HTML of the copy whose text comes next.
    let mut copied_html = None;
    for event in batch {
        // The editor's own.
        let event = match editor::handle(event, &mut redraw, cx) {
            Some(event) => event,
            None => continue,
        };
        match event {
            Event::Frame {
                id,
                width,
                height,
                tag,
                full,
                tiles,
            } => {
                if let Some(view) = shared(id) {
                    view.take_frame(width, height, tag, full, tiles);
                    if !redraw.contains(&view.window) {
                        redraw.push(view.window);
                    }
                }
            }
            Event::Loaded(id) => {
                if let Some(view) = shared(id) {
                    (view.loaded)();
                }
            }
            Event::Ended(id) => {
                if let Some(view) = shared(id) {
                    (view.ended)();
                }
            }
            Event::Hovered(id, link) => {
                if let Some(view) = shared(id) {
                    (view.hovered)(super::peeked(link.as_deref()));
                }
            }
            Event::Cursor(id, name) => {
                if let Some(view) = shared(id)
                    && view.set_cursor(&name)
                    && !redraw.contains(&view.window)
                {
                    redraw.push(view.window);
                }
            }
            Event::Open(id, link) => {
                if let Some(view) = shared(id) {
                    let account = view.account.borrow().clone();
                    super::follow_link(&link, account, view.window);
                }
            }
            Event::Menu(id, link, flags) => {
                if let Some(view) = shared(id) {
                    let menu = view.menu(link, flags);
                    MENU.with(|handler| {
                        if let Some(handler) = handler.borrow().as_ref() {
                            handler(menu, cx);
                        }
                    });
                }
            }
            Event::CopiedHtml(html) => copied_html = Some(html),
            Event::Copied(text) => cx.write_to_clipboard(match copied_html.take() {
                Some(html) => gpui::ClipboardItem::new_html(text, html),
                None => gpui::ClipboardItem::new_string(text),
            }),
            Event::Ipc(..)
            | Event::Caret(..)
            | Event::Editable(..)
            | Event::ImReset(..)
            | Event::Guesses(..) => {}
        }
    }
    for (window, image) in ORPHANS.with(|orphans| orphans.take()) {
        let _ = cx.update_window(window, |_, window, _| window.drop_image(image));
    }
    for window in redraw {
        let _ = cx.update_window(window, |_, window, _| window.refresh());
    }
}

// ---- What the glue calls, on WebKit's thread -------------------------------------------

/// A view's own, on WebKit's thread: its `ctx` in the glue.
struct Sink {
    id: u64,
    /// The message editor's (`editor`): no navigation at all but its own page's load.
    editor: bool,
    /// Documents handed over that have not started loading (see `super::navigation`).
    loads: std::cell::Cell<u32>,
    /// The size of the last frame, in device pixels: a frame of another sends every tile.
    size: std::cell::Cell<(i32, i32)>,
}

static HOST: loader::Host = loader::Host {
    frame: on_frame,
    loaded: on_loaded,
    ended: on_ended,
    hovered: on_hovered,
    cursor: on_cursor,
    decide: on_decide,
    menu: on_menu,
    copied: on_copied,
    ipc: on_ipc,
    caret: on_caret,
    editable: on_editable,
    im_reset: on_im_reset,
    copied_html: on_copied_html,
    guesses: on_guesses,
};

/// How tall each piece of a frame is, in device pixels: only the pieces a frame changed are
/// copied and handed to the GPU again.
const TILE: i32 = 256;

/// # Safety
/// `ctx` is a live `Sink`, as every callback's.
unsafe fn sink<'a>(ctx: *mut c_void) -> Option<&'a Sink> {
    // SAFETY: the caller's.
    unsafe { ctx.cast::<Sink>().as_ref() }
}

fn text(text: *const c_char) -> Option<String> {
    // SAFETY: the glue's strings are NUL-terminated and live for the call.
    (!text.is_null()).then(|| {
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    })
}

#[allow(clippy::too_many_arguments)]
extern "C" fn on_frame(
    ctx: *mut c_void,
    pixels: *const u8,
    size: usize,
    width: c_int,
    height: c_int,
    stride: c_int,
    damage: *const c_int,
    n_damage: c_int,
    tag: c_double,
) {
    // SAFETY: the glue's ctx.
    let Some(sink) = (unsafe { sink(ctx) }) else {
        return;
    };
    if pixels.is_null() || width <= 0 || height <= 0 || stride < width * 4 {
        return;
    }
    let (w, h, stride) = (width as usize, height as usize, stride as usize);
    if stride.checked_mul(h).is_none_or(|needed| needed > size) {
        return;
    }
    // SAFETY: the glue checked the buffer holds `size` bytes, alive for the call.
    let pixels = unsafe { std::slice::from_raw_parts(pixels, size) };
    let damage: &[c_int] = if damage.is_null() || n_damage <= 0 {
        &[]
    } else {
        // SAFETY: the glue hands `n_damage` rectangles of four ints.
        unsafe { std::slice::from_raw_parts(damage, 4 * n_damage as usize) }
    };
    let full = damage.is_empty() || sink.size.replace((width, height)) != (width, height);
    let count = h.div_ceil(TILE as usize);
    let mut changed = vec![full; count];
    if !full {
        for rect in damage.as_chunks::<4>().0 {
            let (top, bottom) = (rect[1].max(0), (rect[1] + rect[3]).min(height));
            if rect[2] <= 0 || bottom <= top {
                continue;
            }
            for tile in (top / TILE)..=((bottom - 1) / TILE) {
                changed[tile as usize] = true;
            }
        }
    }
    let tiles = changed
        .iter()
        .enumerate()
        .filter(|(_, changed)| **changed)
        .map(|(tile, _)| {
            let top = tile * TILE as usize;
            let rows = (TILE as usize).min(h - top);
            let mut bytes = Vec::with_capacity(w * 4 * rows);
            for row in top..top + rows {
                bytes.extend_from_slice(&pixels[row * stride..row * stride + w * 4]);
            }
            (tile, rows as u32, bytes)
        })
        .collect::<Vec<_>>();
    if tiles.is_empty() {
        return;
    }
    tell(Event::Frame {
        id: sink.id,
        width: w as u32,
        height: h as u32,
        tag: tag as f32,
        full,
        tiles,
    });
}

extern "C" fn on_loaded(ctx: *mut c_void) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Loaded(sink.id));
    }
}

extern "C" fn on_ended(ctx: *mut c_void) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Ended(sink.id));
    }
}

extern "C" fn on_hovered(ctx: *mut c_void, link: *const c_char) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Hovered(sink.id, text(link)));
    }
}

extern "C" fn on_cursor(ctx: *mut c_void, name: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(name)) = (unsafe { sink(ctx) }, text(name)) {
        tell(Event::Cursor(sink.id, name));
    }
}

/// Every navigation is refused unless it is a load of the app's own; a clicked link to the
/// web or mail goes to the system (`super::navigation`).
extern "C" fn on_decide(
    ctx: *mut c_void,
    uri: *const c_char,
    new_window: c_int,
    clicked: c_int,
) -> c_int {
    // SAFETY: the glue's ctx.
    let (Some(sink), Some(link)) = (unsafe { sink(ctx) }, text(uri)) else {
        return 0;
    };
    // Only about:blank, as WebKit starts each document the app hands it, may be one of the
    // app's; never a data: URL, which a mail's refresh could point at.
    let due = if new_window == 0 && link == "about:blank" {
        sink.loads.get()
    } else {
        0
    };
    // The editor never goes anywhere, and links in a message being written are not
    // followed: only its own page loads.
    if sink.editor {
        if due == 0 {
            return 0;
        }
        sink.loads.set(due - 1);
        return 1;
    }
    match super::navigation(&link, clicked != 0, due) {
        super::Navigation::Load => {
            sink.loads.set(sink.loads.get().saturating_sub(1));
            1
        }
        super::Navigation::Open => {
            tell(Event::Open(sink.id, link));
            0
        }
        super::Navigation::Stop => 0,
    }
}

extern "C" fn on_menu(ctx: *mut c_void, link: *const c_char, flags: c_int) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Menu(sink.id, text(link), flags));
    }
}

extern "C" fn on_copied(copied: *const c_char) {
    if let Some(copied) = text(copied) {
        tell(Event::Copied(copied));
    }
}

extern "C" fn on_ipc(ctx: *mut c_void, message: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(message)) = (unsafe { sink(ctx) }, text(message))
        && sink.editor
    {
        tell(Event::Ipc(sink.id, message));
    }
}

extern "C" fn on_caret(ctx: *mut c_void, x: c_int, y: c_int, width: c_int, height: c_int) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Caret(
            sink.id,
            [x as f32, y as f32, width as f32, height as f32],
        ));
    }
}

extern "C" fn on_editable(ctx: *mut c_void, editable: c_int) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::Editable(sink.id, editable != 0));
    }
}

extern "C" fn on_im_reset(ctx: *mut c_void) {
    // SAFETY: the glue's ctx.
    if let Some(sink) = unsafe { sink(ctx) } {
        tell(Event::ImReset(sink.id));
    }
}

extern "C" fn on_copied_html(html: *const c_char) {
    if let Some(html) = text(html) {
        tell(Event::CopiedHtml(html));
    }
}

extern "C" fn on_guesses(ctx: *mut c_void, words: *const c_char) {
    // SAFETY: the glue's ctx.
    if let (Some(sink), Some(words)) = (unsafe { sink(ctx) }, text(words)) {
        tell(Event::Guesses(
            sink.id,
            words.lines().map(str::to_string).collect(),
        ));
    }
}
