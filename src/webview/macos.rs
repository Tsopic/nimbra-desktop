//! The email's web view on macOS: WKWebView through wry, with what wry does not offer
//! done through AppKit and WebKit directly. See `super` for what every platform's view
//! must do.

#![allow(unexpected_cfgs)] // emitted by the objc crate's macros

use super::{document, follow_link, leaves_app, peeked};
use wry::NewWindowResponse;
use wry::dpi::{LogicalPosition, LogicalSize};
use wry::{Rect, WebView, WebViewBuilder, WebViewBuilderExtMacos as _};

use super::Bounds;

thread_local! {
    /// The data store of every email's view: in memory only, so mail can keep nothing.
    static STORE: objc::rc::StrongPtr = {
        use objc::{class, msg_send, sel, sel_impl};
        // SAFETY: main thread; the store is retained here for the app's life.
        unsafe {
            let store: *mut objc::runtime::Object =
                msg_send![class!(WKWebsiteDataStore), nonPersistentDataStore];
            objc::rc::StrongPtr::retain(store)
        }
    };
    /// The email view made last, while it lives (`configuration`).
    static LAST: std::cell::RefCell<Option<objc::rc::WeakPtr>> = const { std::cell::RefCell::new(None) };
}

/// A new view's configuration: the shared in-memory store, and the web process of the
/// view made last, while it lives, so one process draws every email instead of one each.
/// (WebKit shares a process only with a view named as related, which it has no public
/// setting for; without it each view gets its own process, as before.)
#[allow(unexpected_cfgs)] // emitted by the objc crate's macros
fn configuration() -> objc2::rc::Retained<objc2_web_kit::WKWebViewConfiguration> {
    use objc::runtime::{NO, Object};
    use objc::{class, msg_send, sel, sel_impl};
    // SAFETY: main thread (views are made there); every object is live, and the new
    // configuration is owned (+1) and handed to `Retained` as such.
    unsafe {
        let config: *mut Object = msg_send![class!(WKWebViewConfiguration), new];
        let _: () = msg_send![config, setWebsiteDataStore: STORE.with(|store| **store)];
        let related = LAST.with(|last| last.borrow().as_ref().map(|weak| weak.load()));
        if let Some(related) = related.filter(|view| !view.is_null()) {
            let shares: objc::runtime::BOOL =
                msg_send![config, respondsToSelector: sel!(_setRelatedWebView:)];
            if shares != NO {
                // The related view's process pool, set first: WebKit throws (and the app
                // aborts) when a related view's pool is not the configuration's, and the
                // WebKit of macOS 26 gives a new configuration a pool of its own instead
                // of taking the related view's.
                let theirs: *mut Object = msg_send![*related, configuration];
                let pool: *mut Object = msg_send![theirs, processPool];
                let store: *mut Object = msg_send![theirs, websiteDataStore];
                if !pool.is_null() && store == STORE.with(|store| **store) {
                    let _: () = msg_send![config, setProcessPool: pool];
                    let _: () = msg_send![config, _setRelatedWebView: *related];
                }
            }
        }
        objc2::rc::Retained::from_raw(config.cast()).expect("WKWebViewConfiguration")
    }
}

/// What `snapshot` answers in.
pub const SNAPSHOT_FORMAT: image::ImageFormat = image::ImageFormat::Tiff;

pub struct HtmlView {
    view: WebView,
    /// Where the view is (window points), and the hole cut in it, as last applied.
    frame: std::cell::Cell<Bounds>,
    hole: std::cell::Cell<Option<Bounds>>,
    applied: std::cell::Cell<Option<(Bounds, Option<Bounds>)>>,
    /// How far from the window's left edge the app draws over the view (`set_left`),
    /// and where the view was last placed (full, clip), to place it again when that
    /// changes.
    left: std::cell::Cell<f32>,
    last: std::cell::Cell<Option<(Bounds, Bounds)>>,
    /// Whether the view is on screen (`set_visible`), so ⌘C goes to it only then.
    shown: std::cell::Cell<bool>,
    /// Whether its column has put it in place (`place`). Until then it sits where wry
    /// made it, at the window's top-left corner, so it is not put on screen.
    placed: std::cell::Cell<bool>,
    /// The zoom last applied (`set_zoom`).
    zoom: std::cell::Cell<f32>,
    /// The account of the mail shown, for the `mailto:` links in it.
    account: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    /// The view that clips it to a scrolling column (`place`), made the first time.
    clip: std::cell::Cell<Option<usize>>,
}

impl HtmlView {
    /// Creates the (hidden) web view as a child of the app window, with `loaded` called
    /// each time a page has loaded (its images too).
    pub fn with_loaded(window: &gpui::Window, loaded: impl Fn() + 'static) -> Option<Self> {
        Self::with_events(window, loaded, || {}, |_| {})
    }

    /// As `with_loaded`, with `ended` called when the process drawing the page has
    /// gone (macOS ends one under memory pressure or after sleep): the view is blank
    /// from then on, until a page is loaded in it again. `hovered` gets the link under
    /// the pointer as it moves.
    pub fn with_events(
        window: &gpui::Window,
        loaded: impl Fn() + 'static,
        ended: impl Fn() + 'static,
        hovered: impl Fn(Option<String>) + 'static,
    ) -> Option<Self> {
        // In memory only, shared with the other emails' views (`configuration`).
        let builder = WebViewBuilder::new()
            .with_webview_configuration(configuration())
            .with_javascript_disabled()
            .with_devtools(false)
            .with_visible(false);
        let account = std::rc::Rc::new(std::cell::RefCell::new(None::<String>));
        let follow = {
            let (account, window) = (account.clone(), window.window_handle());
            move |link: &str| {
                if leaves_app(link, click::followed()) {
                    follow_link(link, account.borrow().clone(), window);
                }
            }
        };
        let builder = builder
            .with_html(document("", false))
            .with_navigation_handler({
                let follow = follow.clone();
                move |link| {
                    // The page we load ourselves arrives as about:blank; nothing else may
                    // replace it. Real links open in the browser instead.
                    if link == "about:blank" {
                        return true;
                    }
                    follow(&link);
                    false
                }
            })
            .with_new_window_req_handler(move |link, _| {
                follow(&link);
                NewWindowResponse::Deny
            });
        let builder = {
            use wry::WebViewBuilderExtDarwin as _;
            builder.with_on_web_content_process_terminate_handler(ended)
        };
        let builder = builder.with_on_page_load_handler(move |event, _| {
            if matches!(event, wry::PageLoadEvent::Finished) {
                loaded();
            }
        });
        let view = builder.build_as_child(window).ok()?;
        {
            use wry::WebViewExtMacOS as _;
            let webview = view.webview();
            let webview = &*webview as *const _ as *mut objc::runtime::Object;
            // SAFETY: main thread, a live WKWebView that wry has just given its delegate.
            unsafe { click::watch(webview) };
            // SAFETY: as above.
            unsafe { hover::watch(webview, std::rc::Rc::new(hovered)) };
            // SAFETY: a live object; the pointer is weak and reads as nil once it is gone.
            LAST.with(|last| last.replace(Some(unsafe { objc::rc::WeakPtr::new(webview) })));
        }
        Some(Self {
            view,
            frame: std::cell::Cell::new((0., 0., 0., 0.)),
            shown: std::cell::Cell::new(false),
            placed: std::cell::Cell::new(false),
            zoom: std::cell::Cell::new(1.),
            hole: std::cell::Cell::new(None),
            applied: std::cell::Cell::new(None),
            left: std::cell::Cell::new(0.),
            last: std::cell::Cell::new(None),
            account,
            clip: std::cell::Cell::new(None),
        })
    }

    /// The app's notices are pop-up windows of their own here, above the view
    /// (`menus::NOTICES_IN_WINDOW`): nothing to cut for them.
    pub fn set_notches(&self, _notches: &[(f32, f32, f32, f32)]) {}

    /// Leaves a rounded hole in the view (window points) where something of the app's
    /// own sits on top of the email, such as a floating reply: the app shows through it
    /// and clicks there reach the app. `None` closes it.
    pub fn set_hole(&self, hole: Option<(f32, f32, f32, f32)>) {
        self.hole.set(hole);
        self.apply_hole();
    }

    /// Something of the app's own floats over the window from its left edge to `left`
    /// (window points; 0 for nothing), such as the hidden sidebar sliding in: the view is
    /// clipped short of it, so the app shows there in full and takes the clicks. Only
    /// the clip moves, never the page, so the email is not laid out again. (A hole's
    /// mask is not kept on an email taller than what of it is on screen.)
    pub fn set_left(&self, left: f32) {
        if (self.left.replace(left) - left).abs() < 0.01 {
            return;
        }
        if let Some((full, clip)) = self.last.get() {
            self.place(full, clip);
        }
    }

    fn apply_hole(&self) {
        use wry::WebViewExtMacOS as _;
        let state = (self.frame.get(), self.hole.get());
        if self.applied.get() == Some(state) {
            return;
        }
        self.applied.set(Some(state));
        let (frame, hole) = state;
        // In the view's own coordinates, from its top-left corner.
        let local = hole.and_then(|(x, y, w, h)| {
            let (x, y) = (x - frame.0, y - frame.1);
            (w > 0. && h > 0. && x < frame.2 && y < frame.3 && x + w > 0. && y + h > 0.)
                .then_some((x as f64, y as f64, w as f64, h as f64))
        });
        let webview = self.view.webview();
        // SAFETY: main thread, live WKWebView; see `hole::set`.
        unsafe { hole::set(&*webview as *const _ as *mut objc::runtime::Object, local) };
    }

    /// Loads a mail of `account` (its id; `None` for a page that is not one).
    pub fn show(&self, body: &str, images: bool, account: Option<&str>) {
        self.account.replace(account.map(str::to_string));
        self.load(&document(body, images));
    }

    /// Loads a whole page made by the app as it is, with its own policy: the print
    /// page (`print::document`).
    pub fn show_page(&self, page: &str) {
        self.account.replace(None);
        self.load(page);
    }

    fn load(&self, html: &str) {
        let shown = self.view.load_html(html);
        let _ = shown;
    }

    /// Asks the print page whether it is ready (`print::READY`); `answer` gets what
    /// it says.
    pub fn when_ready(&self, answer: impl Fn(String) + Send + 'static) {
        let _ = self
            .view
            .evaluate_script_with_callback(crate::print::READY, answer);
    }

    /// Position and size in window points.
    pub fn set_bounds(&self, x: f32, y: f32, width: f32, height: f32) {
        self.frame.set((x, y, width, height));
        if self.hole.get().is_some() || self.applied.get().is_some_and(|(_, h)| h.is_some()) {
            self.apply_hole();
        }
        let _ = self.view.set_bounds(Rect {
            position: LogicalPosition::new(x as f64, y as f64).into(),
            size: LogicalSize::new(width.max(1.) as f64, height.max(1.) as f64).into(),
        });
    }

    /// Places the whole email at `full` (window points) and shows only the part of it
    /// inside `clip`, such as the scrolling column it is in: nothing outside `clip` is
    /// drawn or takes a click. Hidden when nothing of it is inside.
    pub fn place(&self, full: (f32, f32, f32, f32), clip: (f32, f32, f32, f32)) {
        use objc::runtime::Object;
        use wry::WebViewExtMacOS as _;
        let seen = super::visible_part(full, clip, self.left.get());
        self.last.set(Some((full, clip)));
        self.frame.set(full);
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut Object;
        // SAFETY: main thread, a live WKWebView inside the app's view; see `clip`.
        unsafe {
            let container = match self.clip.get() {
                Some(container) => container as *mut Object,
                None => {
                    let Some(container) = clip::wrap(webview) else {
                        return;
                    };
                    self.clip.set(Some(container as usize));
                    container
                }
            };
            clip::place(container, webview, full, seen);
            clip::show(container, self.shown.get() && seen.2 > 0. && seen.3 > 0.);
        }
        self.now_placed();
        if self.hole.get().is_some() || self.applied.get().is_some_and(|(_, h)| h.is_some()) {
            self.apply_hole();
        }
    }

    /// The first time it is in place: shown now if it was asked to be meanwhile.
    fn now_placed(&self) {
        if !self.placed.replace(true) && self.shown.get() {
            let _ = self.view.set_visible(true);
        }
    }

    /// A picture of the whole email as it is drawn now (TIFF), for `answer`; `None` when
    /// WebKit made none. The app draws it in the email's place while things move
    /// (`reading::email_frame`), as the app's drawing and the web view's reach the
    /// screen at different times.
    #[allow(unexpected_cfgs)]
    pub fn snapshot(&self, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        use objc::runtime::Object;
        use objc::{msg_send, sel, sel_impl};
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut Object;
        let handler = block::ConcreteBlock::new(move |image: *mut Object, _: *mut Object| {
            // SAFETY: WebKit calls this on the main thread with an NSImage or nil.
            answer(unsafe { tiff_of(image) });
        })
        .copy();
        let none: *mut Object = std::ptr::null_mut();
        // SAFETY: main thread, a live WKWebView; the block is copied to the heap and
        // WebKit keeps it until it has called it.
        unsafe {
            let _: () = msg_send![webview, takeSnapshotWithConfiguration: none completionHandler: &*handler];
        }
    }

    /// Clear (`false`) or as it is: a clear view still lays out and paints its page, so
    /// it shows at once, painted, when made opaque again.
    #[allow(unexpected_cfgs)] // emitted by the objc crate's macros
    pub fn set_opaque(&self, opaque: bool) {
        use objc::runtime::Object;
        use objc::{msg_send, sel, sel_impl};
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut Object;
        let alpha: f64 = if opaque { 1. } else { 0. };
        // SAFETY: main thread, a live WKWebView.
        unsafe {
            let _: () = msg_send![webview, setAlphaValue: alpha];
        }
    }

    /// A picture of the page's top `height` points, at the screen's pixels (`snapshot`
    /// takes all of it).
    #[allow(unexpected_cfgs)] // emitted by the objc crate's macros
    pub fn snapshot_top(&self, height: f32, answer: impl Fn(Option<Vec<u8>>) + 'static) {
        use objc::runtime::Object;
        use objc::{class, msg_send, sel, sel_impl};
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut Object;
        let handler = block::ConcreteBlock::new(move |image: *mut Object, _: *mut Object| {
            // SAFETY: WebKit calls this on the main thread with an NSImage or nil.
            answer(unsafe { tiff_of(image) });
        })
        .copy();
        // SAFETY: main thread, a live WKWebView; the configuration is released once WebKit
        // has it, and the block is copied to the heap and kept until it is called.
        unsafe {
            let bounds: crate::appkit::NSRect = msg_send![webview, bounds];
            let config: *mut Object = msg_send![class!(WKSnapshotConfiguration), new];
            // From the page's top, whichever way the view counts.
            let flipped: objc::runtime::BOOL = msg_send![webview, isFlipped];
            let height = f64::from(height).min(bounds.size.height);
            let top = if flipped == objc::runtime::NO {
                bounds.size.height - height
            } else {
                0.
            };
            let rect = crate::appkit::NSRect::new(0., top, bounds.size.width, height);
            let _: () = msg_send![config, setRect: rect];
            let _: () = msg_send![webview, takeSnapshotWithConfiguration: config completionHandler: &*handler];
            let _: () = msg_send![config, release];
        }
    }

    /// Asks how tall the email is (points, at the current zoom); `answer` gets it once
    /// the page has worked it out.
    pub fn measure(&self, answer: impl Fn(f32, Option<f32>) + Send + 'static) {
        let zoom = self.zoom.get();
        let _ = self
            .view
            .evaluate_script_with_callback(super::MEASURE, move |result| {
                if let Some((height, found)) = super::measured(&result, zoom) {
                    answer(height, found);
                }
            });
    }

    /// Whether the keyboard is in the email (it was clicked last), for ⌘C.
    #[allow(unexpected_cfgs)]
    pub fn focused(&self) -> bool {
        self.shown.get() && self.has_keyboard()
    }

    /// Whether the system's keyboard is in this view, shown or not: a view hidden or
    /// dropped while it has it keeps it, and typing in the app's own fields goes nowhere.
    #[allow(unexpected_cfgs)]
    fn has_keyboard(&self) -> bool {
        use objc::runtime::Object;
        use objc::{msg_send, sel, sel_impl};
        use wry::WebViewExtMacOS as _;
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut Object;
        // SAFETY: main thread, a live WKWebView; the first responder is checked to be a
        // view before it is asked about its place.
        unsafe {
            let window: *mut Object = msg_send![webview, window];
            if window.is_null() {
                return false;
            }
            let first: *mut Object = msg_send![window, firstResponder];
            if first.is_null() {
                return false;
            }
            let is_view: bool = msg_send![first, isKindOfClass: objc::class!(NSView)];
            is_view && msg_send![first, isDescendantOf: webview]
        }
    }

    /// GPUI's scale for the view's window: only Linux places views in pixels itself.
    pub fn set_scale(&self, _scale: f32) {}

    /// Sizes the email up or down with the mail text size (1 is as the sender made it).
    pub fn set_zoom(&self, zoom: f32) {
        if self.zoom.replace(zoom) != zoom {
            // Unsupported before macOS 11; the email then shows at its own size.
            let _ = self.view.zoom(f64::from(zoom));
        }
    }

    /// Gives the keyboard back to the app's own view. A click in the email gives it to
    /// the web view, and hiding the view (a panel opening over it) does not take it back.
    pub fn blur(&self) {
        let _ = self.view.focus_parent();
    }

    pub fn set_visible(&self, visible: bool) {
        if !visible && self.has_keyboard() {
            self.blur();
        }
        self.shown.set(visible);
        let _ = self.view.set_visible(visible && self.placed.get());
        if let Some(container) = self.clip.get() {
            // SAFETY: main thread, the live container `place` made.
            unsafe { clip::show(container as *mut objc::runtime::Object, visible) };
        }
        // A hidden view keeps no hole (its click-through view would block the app).
        if !visible && self.applied.get().is_some_and(|(_, hole)| hole.is_some()) {
            self.hole.set(None);
            self.apply_hole();
        }
    }

    /// ⌘C: copies what is selected in the email, as WebKit does itself (text with its
    /// formatting). The app takes ⌘C as its own key before the view sees it, so it is
    /// handed on here. False when the view isn't on screen.
    pub fn copy(&self) -> bool {
        if !self.shown.get() {
            return false;
        }
        #[allow(unexpected_cfgs)] // emitted by the objc crate's macros
        {
            use objc::runtime::Object;
            use objc::{msg_send, sel, sel_impl};
            use wry::WebViewExtMacOS as _;
            let webview = self.view.webview();
            let webview = &*webview as *const _ as *mut Object;
            let nothing: *mut Object = std::ptr::null_mut();
            // SAFETY: main thread, a live WKWebView; copy: is its NSResponder action.
            unsafe {
                let _: () = msg_send![webview, copy: nothing];
            }
        }
        true
    }

    /// Opens the system print panel for what the view shows, with the paper's margins
    /// (points) around it: the page itself has none.
    pub fn print(&self) {
        {
            let options = wry::PrintOptions {
                margins: wry::PrintMargin {
                    top: 40.,
                    right: 44.,
                    bottom: 40.,
                    left: 44.,
                },
            };
            let _ = wry::WebViewExtDarwin::print_with_options(&self.view, &options);
        }
    }

    /// Makes the page see a light or dark colour scheme, following the app's theme
    /// rather than the system's. Emails that ship dark-mode styles then use them;
    /// with `darken`, light emails get a dark page too (macOS only). Takes effect at
    /// the next `show`.
    #[allow(unexpected_cfgs)] // emitted by the objc crate's macros
    pub fn set_dark(&self, dark: bool, darken: bool) {
        use objc::runtime::Object;
        use objc::{class, msg_send, sel, sel_impl};
        use wry::WebViewExtMacOS as _;

        let name = if dark {
            c"NSAppearanceNameDarkAqua"
        } else {
            c"NSAppearanceNameAqua"
        };
        let webview = self.view.webview();
        // SAFETY: called on the main thread with a live WKWebView (an NSView), and the
        // appearance name is one of AppKit's two built-in constants.
        unsafe {
            let view = &*webview as *const _ as *mut Object;
            let name: *mut Object =
                msg_send![class!(NSString), stringWithUTF8String: name.as_ptr()];
            let appearance: *mut Object = msg_send![class!(NSAppearance), appearanceNamed: name];
            if !appearance.is_null() {
                let _: () = msg_send![view, setAppearance: appearance];
            }
            let manager = self.view.manager();
            let manager = &*manager as *const _ as *mut Object;
            let darkened = restyle::install(manager, dark && darken);
            // See-through while darkening: before the page's first paint WebKit would
            // show white, and the app's dark surface is what lies under the view.
            let draws = sel!(_setDrawsBackground:);
            let can: bool = msg_send![view, respondsToSelector: draws];
            if can {
                let _: () = msg_send![view, _setDrawsBackground: !darkened];
            }
        }
    }
}

/// Whether the navigation being decided is a link someone followed. wry's handler only
/// gets the URL, so the view's navigation delegate is given a subclass that notes WebKit's
/// navigation type and then lets wry decide as before. Without it no link leaves the app.
#[allow(unexpected_cfgs)]
mod click {
    use std::cell::Cell;

    use objc::declare::ClassDecl;
    use objc::runtime::{Class, Object, Sel};
    use objc::{msg_send, sel, sel_impl};

    /// WKNavigationTypeLinkActivated. A refresh, a redirect or a load is `Other` (-1).
    const LINK_ACTIVATED: isize = 0;
    const GATE: &str = "NimbraClickGate";

    #[link(name = "objc")]
    unsafe extern "C" {
        fn object_setClass(object: *mut Object, class: *const Class) -> *const Class;
    }

    thread_local! {
        static FOLLOWED: Cell<bool> = const { Cell::new(false) };
    }

    pub(super) fn followed() -> bool {
        FOLLOWED.with(Cell::get)
    }

    extern "C" fn decide(
        this: &Object,
        _: Sel,
        view: *mut Object,
        action: *mut Object,
        reply: *mut Object,
    ) {
        let Some(wrys) = Class::get(GATE).and_then(Class::superclass) else {
            return;
        };
        // SAFETY: WebKit calls this on the main thread with live objects; they are passed
        // on untouched to the method this overrides, which answers before it returns.
        unsafe {
            let kind: isize = msg_send![action, navigationType];
            FOLLOWED.with(|f| f.set(kind == LINK_ACTIVATED));
            let _: () = msg_send![super(this, wrys),
                webView: view
                decidePolicyForNavigationAction: action
                decisionHandler: reply];
            FOLLOWED.with(|f| f.set(false));
        }
    }

    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    pub(super) unsafe fn watch(view: *mut Object) {
        unsafe {
            let delegate: *mut Object = msg_send![view, navigationDelegate];
            if delegate.is_null() {
                return;
            }
            let gate = match Class::get(GATE) {
                Some(gate) => gate,
                None => {
                    let Some(mut decl) = ClassDecl::new(GATE, (*delegate).class()) else {
                        return;
                    };
                    decl.add_method(
                        sel!(webView:decidePolicyForNavigationAction:decisionHandler:),
                        decide
                            as extern "C" fn(&Object, Sel, *mut Object, *mut Object, *mut Object),
                    );
                    decl.register()
                }
            };
            // Only a delegate of the class the gate extends: it adds no fields to it.
            if gate.superclass() == Some((*delegate).class()) {
                object_setClass(delegate, gate);
            }
        }
    }
}

/// Where the link under the pointer goes. WebKit tells the view's UI delegate as the
/// pointer moves (`_webView:mouseDidMoveOverElement:withFlags:userInfo:`, as Safari's
/// status bar hears it), with the page's JavaScript off. wry's delegate has no such
/// method, so it is given a subclass with one, as `click` does.
#[allow(unexpected_cfgs)]
mod hover {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use objc::declare::ClassDecl;
    use objc::runtime::{Class, Object, Sel};
    use objc::{msg_send, sel, sel_impl};

    const HOVER: &str = "NimbraHoverGate";

    type Heard = Rc<dyn Fn(Option<String>)>;

    #[link(name = "objc")]
    unsafe extern "C" {
        fn object_setClass(object: *mut Object, class: *const Class) -> *const Class;
    }

    thread_local! {
        /// Each view's listener, by its view.
        static HEARD: RefCell<HashMap<usize, Heard>> = RefCell::new(HashMap::new());
    }

    extern "C" fn moved(
        _: &Object,
        _: Sel,
        view: *mut Object,
        hit: *mut Object,
        _: usize,
        _: *mut Object,
    ) {
        let Some(heard) = HEARD.with(|map| map.borrow().get(&(view as usize)).cloned()) else {
            return;
        };
        // SAFETY: WebKit calls this on the main thread with a live _WKHitTestResult (or
        // nil); its link is an NSURL or nil, and its text is copied before it can go.
        let link = unsafe {
            let url: *mut Object = if hit.is_null() {
                std::ptr::null_mut()
            } else {
                msg_send![hit, absoluteLinkURL]
            };
            let text: *mut Object = if url.is_null() {
                std::ptr::null_mut()
            } else {
                msg_send![url, absoluteString]
            };
            let utf8: *const std::ffi::c_char = if text.is_null() {
                std::ptr::null()
            } else {
                msg_send![text, UTF8String]
            };
            (!utf8.is_null()).then(|| {
                std::ffi::CStr::from_ptr(utf8)
                    .to_string_lossy()
                    .into_owned()
            })
        };
        heard(super::peeked(link.as_deref()));
    }

    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    pub(super) unsafe fn watch(view: *mut Object, heard: Heard) {
        unsafe {
            let delegate: *mut Object = msg_send![view, UIDelegate];
            if delegate.is_null() {
                return;
            }
            let gate = match Class::get(HOVER) {
                Some(gate) => gate,
                None => {
                    let Some(mut decl) = ClassDecl::new(HOVER, (*delegate).class()) else {
                        return;
                    };
                    decl.add_method(
                        sel!(_webView:mouseDidMoveOverElement:withFlags:userInfo:),
                        moved
                            as extern "C" fn(
                                &Object,
                                Sel,
                                *mut Object,
                                *mut Object,
                                usize,
                                *mut Object,
                            ),
                    );
                    decl.register()
                }
            };
            // Only a delegate of the class the gate extends: it adds no fields to it.
            if gate.superclass() != Some((*delegate).class()) {
                return;
            }
            object_setClass(delegate, gate);
            // WebKit notes what a delegate answers when it is set: set again, it hears.
            let none: *mut Object = std::ptr::null_mut();
            let _: () = msg_send![view, setUIDelegate: none];
            let _: () = msg_send![view, setUIDelegate: delegate];
            HEARD.with(|map| map.borrow_mut().insert(view as usize, heard));
        }
    }

    pub(super) fn forget(view: *mut Object) {
        HEARD.with(|map| map.borrow_mut().remove(&(view as usize)));
    }
}

/// Puts `dark_mail.js` in, or takes it out. wry's own script calls always run in the
/// page's world, so this goes to WebKit directly for a world the mail cannot reach.
#[allow(unexpected_cfgs)]
mod restyle {
    use objc::runtime::{Class, Object};
    use objc::{msg_send, sel, sel_impl};

    /// Whether the script is in.
    ///
    /// # Safety
    /// Main thread only, with the live WKUserContentController of a view that shows mail.
    pub(super) unsafe fn install(manager: *mut Object, on: bool) -> bool {
        unsafe {
            // This also drops wry's message stub, which the mail view has no use for.
            let _: () = msg_send![manager, removeAllUserScripts];
            if !on {
                return false;
            }
            let (Some(strings), Some(worlds), Some(scripts), Ok(source)) = (
                Class::get("NSString"),
                Class::get("WKContentWorld"),
                Class::get("WKUserScript"),
                std::ffi::CString::new(super::super::dark_mail()),
            ) else {
                return false;
            };
            let name: *mut Object = msg_send![strings, stringWithUTF8String: c"Nimbra".as_ptr()];
            let world: *mut Object = msg_send![worlds, worldWithName: name];
            let source: *mut Object = msg_send![strings, stringWithUTF8String: source.as_ptr()];
            if world.is_null() || source.is_null() {
                return false;
            }
            let script: *mut Object = msg_send![scripts, alloc];
            // WKUserScriptInjectionTimeAtDocumentStart = 0.
            let script: *mut Object = msg_send![script,
                initWithSource: source
                injectionTime: 0isize
                forMainFrameOnly: true
                inContentWorld: world];
            if script.is_null() {
                return false;
            }
            let _: () = msg_send![manager, addUserScript: script];
            let _: () = msg_send![script, release];
            true
        }
    }
}

/// A web view inside a scrolling column: it sits in a view of its own that clips it,
/// so the part of the email scrolled out of the column is neither drawn nor clicked.
#[allow(unexpected_cfgs)]
mod clip {
    use crate::appkit::NSRect as Rect;
    use objc::declare::ClassDecl;
    use objc::runtime::{BOOL, Class, Object, Sel, YES};
    use objc::{class, msg_send, sel, sel_impl};

    /// A plain view, flipped so that its subview's frame reads from the top.
    fn class() -> &'static Class {
        if let Some(class) = Class::get("NimbraClipView") {
            return class;
        }
        extern "C" fn flipped(_: &Object, _: Sel) -> BOOL {
            YES
        }
        let mut decl = ClassDecl::new("NimbraClipView", class!(NSView)).expect("class name free");
        // SAFETY: the signature matches -[NSView isFlipped].
        unsafe {
            decl.add_method(
                sel!(isFlipped),
                flipped as extern "C" fn(&Object, Sel) -> BOOL,
            );
        }
        decl.register()
    }

    #[link(name = "objc")]
    unsafe extern "C" {
        fn class_addMethod(
            class: *const Class,
            name: Sel,
            imp: extern "C" fn(&Object, Sel, *mut Object),
            types: *const std::ffi::c_char,
        ) -> BOOL;
    }

    /// Up and down scrolling over an email in a column scrolls the column: the email is as
    /// tall as its page, so it has nothing to scroll itself. A sideways scroll stays with
    /// the email (one wider than the column), as does any scroll over another web view.
    extern "C" fn scroll_wheel(this: &Object, _: Sel, event: *mut Object) {
        // SAFETY: AppKit calls this on the main thread with a live view and event.
        unsafe {
            let container: *mut Object = msg_send![this, superview];
            let clipped = !container.is_null() && {
                let is: bool = msg_send![container, isKindOfClass: class()];
                is
            };
            if clipped {
                let dx: f64 = msg_send![event, scrollingDeltaX];
                let dy: f64 = msg_send![event, scrollingDeltaY];
                let app: *mut Object = msg_send![container, superview];
                if dy.abs() >= dx.abs() && !app.is_null() {
                    let _: () = msg_send![app, scrollWheel: event];
                    return;
                }
            }
            let _: () = msg_send![super(this, class!(WKWebView)), scrollWheel: event];
        }
    }

    /// Gives wry's web view class the `scroll_wheel` above, once. The method is added to
    /// the class, never by changing a view's class: AppKit's key-value observing already
    /// replaces that, and taking its place makes removing the view throw.
    ///
    /// # Safety
    /// Main thread only, with a live WKWebView built by wry.
    unsafe fn take_scrolls(webview: *mut Object) {
        unsafe {
            // What `class` answers is the class itself, also under key-value observing.
            let own: *const Class = msg_send![webview, class];
            if own.is_null() || std::ptr::eq(own, class!(WKWebView)) {
                return;
            }
            // Refused (and harmless) when the class has the method already.
            let _ = class_addMethod(own, sel!(scrollWheel:), scroll_wheel, c"v@:@".as_ptr());
        }
    }

    /// Puts the web view in a clipping view where it was, and makes it hand its up and
    /// down scrolling to the app (`take_scrolls`). The container is owned by the web
    /// view's superview.
    ///
    /// # Safety
    /// Main thread only, with a live WKWebView inside the app's view.
    pub(super) unsafe fn wrap(webview: *mut Object) -> Option<*mut Object> {
        unsafe {
            let parent: *mut Object = msg_send![webview, superview];
            if parent.is_null() {
                return None;
            }
            let container: *mut Object = msg_send![class(), alloc];
            let frame: Rect = msg_send![webview, frame];
            let container: *mut Object = msg_send![container, initWithFrame: frame];
            if container.is_null() {
                return None;
            }
            // Clipping is on by default before macOS 14, and a switch since.
            let clips = sel!(setClipsToBounds:);
            let can: bool = msg_send![container, respondsToSelector: clips];
            if can {
                let _: () = msg_send![container, setClipsToBounds: true];
            }
            // NSWindowBelow = -1, relative to none: under every other native view, such
            // as the composer's editor. An email is part of the page under them, as the
            // app's own drawing is.
            let none: *mut Object = std::ptr::null_mut();
            let _: () =
                msg_send![parent, addSubview: container positioned: -1isize relativeTo: none];
            let _: () = msg_send![container, release];
            // wry keeps its own reference to the web view, so it lives through the move.
            let _: () = msg_send![webview, removeFromSuperview];
            let _: () = msg_send![container, addSubview: webview];
            // Its frame is set in full each time (`place`), never resized along.
            let _: () = msg_send![webview, setAutoresizingMask: 0usize];
            take_scrolls(webview);
            Some(container)
        }
    }

    /// The container at `seen` and the web view at `full` in it, both in window points
    /// from the top left.
    ///
    /// # Safety
    /// Main thread only, with the container `wrap` made and its web view.
    pub(super) unsafe fn place(
        container: *mut Object,
        webview: *mut Object,
        full: (f32, f32, f32, f32),
        seen: (f32, f32, f32, f32),
    ) {
        unsafe {
            let parent: *mut Object = msg_send![container, superview];
            if parent.is_null() {
                return;
            }
            let (x, y, w, h) = (seen.0 as f64, seen.1 as f64, seen.2 as f64, seen.3 as f64);
            let parent_flipped: bool = msg_send![parent, isFlipped];
            let y_in_parent = if parent_flipped {
                y
            } else {
                let bounds: Rect = msg_send![parent, bounds];
                bounds.size.height - y - h
            };
            let outer = Rect::new(x, y_in_parent, w, h);
            let inner = Rect::new(
                full.0 as f64 - x,
                full.1 as f64 - y,
                (full.2 as f64).max(1.),
                (full.3 as f64).max(1.),
            );
            let old: Rect = msg_send![container, frame];
            if old != outer {
                let _: () = msg_send![container, setFrame: outer];
            }
            let old: Rect = msg_send![webview, frame];
            if old != inner {
                let _: () = msg_send![webview, setFrame: inner];
            }
        }
    }

    /// # Safety
    /// Main thread only, with the container `wrap` made.
    pub(super) unsafe fn show(container: *mut Object, shown: bool) {
        unsafe {
            let _: () = msg_send![container, setHidden: !shown];
        }
    }

    /// Takes the container away with the web view.
    ///
    /// # Safety
    /// Main thread only, with the container `wrap` made.
    pub(super) unsafe fn remove(container: *mut Object) {
        unsafe {
            let _: () = msg_send![container, removeFromSuperview];
        }
    }
}

/// The hole: a mask on the web view's layer (even-odd, so the rounded rectangle is left
/// out), and an empty view laid over it. That view handles no events itself, so AppKit
/// passes clicks and scrolls there up to its superview, the app's own view.
#[allow(unexpected_cfgs)]
mod hole {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::ffi::c_void;

    use crate::appkit::{NSPoint as Point, NSRect as CgRect};
    use objc::declare::ClassDecl;
    use objc::runtime::{Class, Object, Sel};
    use objc::{class, msg_send, sel, sel_impl};

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGPathCreateMutable() -> *mut c_void;
        fn CGPathAddRect(path: *mut c_void, transform: *const c_void, rect: CgRect);
        fn CGPathAddRoundedRect(
            path: *mut c_void,
            transform: *const c_void,
            rect: CgRect,
            corner_width: f64,
            corner_height: f64,
        );
        fn CGPathRelease(path: *mut c_void);
    }

    thread_local! {
        /// The empty view over each web view's hole (retained by its superview).
        static SHIELDS: RefCell<HashMap<usize, usize>> = RefCell::new(HashMap::new());
    }

    /// An empty view whose hit test answers with its superview (the app's own view), so
    /// every mouse event over it goes straight to the app, as if the web view under it
    /// were not there.
    fn pass_through_class() -> &'static Class {
        if let Some(class) = Class::get("NimbraPassThroughView") {
            return class;
        }
        extern "C" fn hit_test(this: &Object, _: Sel, point: Point) -> *mut Object {
            // SAFETY: AppKit calls this on the main thread with a live view; `point` is in
            // the superview's coordinates, like the view's frame.
            unsafe {
                let hidden: bool = msg_send![this, isHidden];
                let frame: CgRect = msg_send![this, frame];
                let inside = point.x >= frame.origin.x
                    && point.x < frame.origin.x + frame.size.width
                    && point.y >= frame.origin.y
                    && point.y < frame.origin.y + frame.size.height;
                if hidden || !inside {
                    return std::ptr::null_mut();
                }
                msg_send![this, superview]
            }
        }
        let mut decl =
            ClassDecl::new("NimbraPassThroughView", class!(NSView)).expect("class name free");
        // SAFETY: the signature matches -[NSView hitTest:] (NSPoint in, NSView out).
        unsafe {
            decl.add_method(
                sel!(hitTest:),
                hit_test as extern "C" fn(&Object, Sel, Point) -> *mut Object,
            );
        }
        decl.register()
    }

    fn rect(x: f64, y: f64, width: f64, height: f64) -> CgRect {
        CgRect::new(x, y, width, height)
    }

    /// Takes the view's click-through view away (when the web view goes).
    ///
    /// # Safety
    /// Main thread only.
    pub(super) unsafe fn remove(view: *mut Object) {
        if let Some(shield) = SHIELDS.with(|s| s.borrow_mut().remove(&(view as usize))) {
            unsafe {
                let _: () = msg_send![shield as *mut Object, removeFromSuperview];
            }
        }
    }

    /// Opens (`Some`, top-left-origin view coordinates) or closes the hole.
    ///
    /// # Safety
    /// Main thread only, with a live WKWebView inside the app's view.
    pub(super) unsafe fn set(view: *mut Object, hole: Option<(f64, f64, f64, f64)>) {
        unsafe {
            let key = view as usize;
            let _: () = msg_send![view, setWantsLayer: true];
            let layer: *mut Object = msg_send![view, layer];
            let superview: *mut Object = msg_send![view, superview];
            let shield = SHIELDS
                .with(|s| s.borrow().get(&key).copied())
                .map(|p| p as *mut Object);
            let Some((x, y, w, h)) = hole else {
                if !layer.is_null() {
                    let nil: *mut Object = std::ptr::null_mut();
                    let _: () = msg_send![layer, setMask: nil];
                }
                if let Some(shield) = shield {
                    let _: () = msg_send![shield, setHidden: true];
                }
                return;
            };
            // The mask, in the layer's coordinates: from the top in a flipped view (a web
            // view is), whatever its layer says. (The layer's `isGeometryFlipped` says no,
            // and taken at its word the hole moved twice as far as the email scrolled.)
            let bounds: CgRect = msg_send![view, bounds];
            if !layer.is_null() {
                let flipped: bool = msg_send![view, isFlipped];
                let my = if flipped {
                    y
                } else {
                    bounds.size.height - y - h
                };
                let path = CGPathCreateMutable();
                CGPathAddRect(path, std::ptr::null(), bounds);
                // CoreGraphics takes no corner more than half the hole across.
                let round = 18f64.min(w / 2.).min(h / 2.);
                CGPathAddRoundedRect(path, std::ptr::null(), rect(x, my, w, h), round, round);
                let mask: *mut Object = msg_send![class!(CAShapeLayer), layer];
                let _: () = msg_send![mask, setFrame: bounds];
                let _: () = msg_send![mask, setPath: path];
                let rule: *mut Object =
                    msg_send![class!(NSString), stringWithUTF8String: c"even-odd".as_ptr()];
                let _: () = msg_send![mask, setFillRule: rule];
                let _: () = msg_send![layer, setMask: mask];
                CGPathRelease(path);
            }
            // The empty view over the hole, in the superview's coordinates.
            if superview.is_null() {
                return;
            }
            let frame: CgRect = msg_send![view, frame];
            let parent_flipped: bool = msg_send![superview, isFlipped];
            let view_flipped: bool = msg_send![view, isFlipped];
            // Top-left of the hole within the superview.
            let top = if view_flipped || !parent_flipped {
                // Convert from the view's top-left space to the superview's.
                if parent_flipped {
                    frame.origin.y + y
                } else {
                    frame.origin.y + frame.size.height - y - h
                }
            } else {
                frame.origin.y + y
            };
            // A little wider than the hole, so whatever sits on top can be grabbed at its
            // very edge (the email still shows there; only the mouse goes to the app).
            const REACH: f64 = 8.;
            let target = rect(
                frame.origin.x + x - REACH,
                top - REACH,
                w + 2. * REACH,
                h + 2. * REACH,
            );
            let shield = match shield {
                Some(shield) => shield,
                None => {
                    let shield: *mut Object = msg_send![pass_through_class(), alloc];
                    let shield: *mut Object = msg_send![shield, initWithFrame: target];
                    // NSWindowAbove = 1: just above the web view.
                    let _: () = msg_send![superview, addSubview: shield positioned: 1isize relativeTo: view];
                    let _: () = msg_send![shield, release];
                    SHIELDS.with(|s| s.borrow_mut().insert(key, shield as usize));
                    shield
                }
            };
            let _: () = msg_send![shield, setFrame: target];
            let _: () = msg_send![shield, setHidden: false];
        }
    }
}

impl Drop for HtmlView {
    fn drop(&mut self) {
        use wry::WebViewExtMacOS as _;
        if self.has_keyboard() {
            self.blur();
        }
        let webview = self.view.webview();
        let webview = &*webview as *const _ as *mut objc::runtime::Object;
        hover::forget(webview);
        // SAFETY: main thread, live WKWebView; see `hole::remove`.
        unsafe { hole::remove(webview) };
        if let Some(container) = self.clip.get() {
            // SAFETY: main thread, the container `place` made, which wry's web view
            // leaves with (its own drop takes it out of the container).
            unsafe { clip::remove(container as *mut objc::runtime::Object) };
        }
    }
}

/// An NSImage's pixels as TIFF (uncompressed, so quick to make and to read back).
///
/// # Safety
/// Main thread, with an NSImage or nil.
#[allow(unexpected_cfgs)]
unsafe fn tiff_of(image: *mut objc::runtime::Object) -> Option<Vec<u8>> {
    use objc::runtime::Object;
    use objc::{msg_send, sel, sel_impl};
    if image.is_null() {
        return None;
    }
    unsafe {
        let data: *mut Object = msg_send![image, TIFFRepresentation];
        if data.is_null() {
            return None;
        }
        let length: usize = msg_send![data, length];
        let bytes: *const u8 = msg_send![data, bytes];
        (!bytes.is_null() && length > 0).then(|| std::slice::from_raw_parts(bytes, length).to_vec())
    }
}
