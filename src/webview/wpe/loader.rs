//! The C glue (`glue.c` and the other C files beside it), built by `build.rs` into a static
//! library linked into the app with WPE WebKit: its `Host` and functions, as in C. The app
//! reaches the glue only through `Fns` (`get`), which is `None` in a build without WPE
//! WebKit (`cfg(nimbra_wpe)`).

use std::ffi::{c_char, c_double, c_int, c_uint, c_void};

/// The glue's `NimbraWpeHost`: what WebKit's thread tells the app (`glue.c` says what each
/// is). Laid out as in C.
#[repr(C)]
pub struct Host {
    pub frame: extern "C" fn(
        ctx: *mut c_void,
        pixels: *const u8,
        size: usize,
        width: c_int,
        height: c_int,
        stride: c_int,
        damage: *const c_int,
        n_damage: c_int,
        tag: c_double,
    ),
    pub loaded: extern "C" fn(ctx: *mut c_void),
    pub ended: extern "C" fn(ctx: *mut c_void),
    pub hovered: extern "C" fn(ctx: *mut c_void, link: *const c_char),
    pub cursor: extern "C" fn(ctx: *mut c_void, name: *const c_char),
    pub decide: extern "C" fn(
        ctx: *mut c_void,
        uri: *const c_char,
        new_window: c_int,
        clicked: c_int,
    ) -> c_int,
    pub menu: extern "C" fn(ctx: *mut c_void, link: *const c_char, flags: c_int),
    pub copied: extern "C" fn(text: *const c_char),
    // The message editor's (`super::editor`).
    pub ipc: extern "C" fn(ctx: *mut c_void, message: *const c_char),
    pub caret: extern "C" fn(ctx: *mut c_void, x: c_int, y: c_int, width: c_int, height: c_int),
    pub editable: extern "C" fn(ctx: *mut c_void, editable: c_int),
    pub im_reset: extern "C" fn(ctx: *mut c_void),
    pub copied_html: extern "C" fn(html: *const c_char),
    pub guesses: extern "C" fn(ctx: *mut c_void, words: *const c_char),
}

/// A view of the glue's (`NimbraWpeView`), only ever touched on WebKit's thread.
pub type View = *mut c_void;

/// An answer to `nimbra_wpe_view_evaluate`: called once, with the data it was given.
pub type Answer = extern "C" fn(data: *mut c_void, result: *const c_char);

/// The glue's functions: one line each, as in C.
macro_rules! functions {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case, dead_code)]
        pub struct Fns {
            $(pub $name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }

        #[cfg(nimbra_wpe)]
        unsafe extern "C" {
            $(fn $name($(_: $arg),*) $(-> $ret)?;)*
        }

        /// Every function, as linked.
        #[cfg(nimbra_wpe)]
        const FNS: Option<Fns> = Some(Fns { $($name,)* });
        #[cfg(not(nimbra_wpe))]
        const FNS: Option<Fns> = None;
    };
}

functions! {
    nimbra_wpe_init: fn(*const Host) -> c_int;
    nimbra_wpe_set_dark: fn(c_int);
    nimbra_wpe_set_clipboard_text: fn(*const c_char);
    nimbra_wpe_set_clipboard_rich: fn(*const c_char, *const c_char, *const c_char, *const u8, usize);
    nimbra_wpe_unicode_to_keyval: fn(u32) -> c_uint;
    nimbra_wpe_view_new: fn(*mut c_void, c_int, c_int, c_double) -> View;
    nimbra_wpe_view_free: fn(View);
    nimbra_wpe_view_add_script: fn(View, *const c_char);
    nimbra_wpe_view_load_html: fn(View, *const c_char);
    nimbra_wpe_view_resize: fn(View, c_int, c_int);
    nimbra_wpe_view_set_scale: fn(View, c_double);
    nimbra_wpe_view_set_zoom: fn(View, c_double);
    nimbra_wpe_view_set_visible: fn(View, c_int);
    nimbra_wpe_view_set_background: fn(View, c_double, c_double, c_double);
    nimbra_wpe_view_evaluate: fn(View, *const c_char, Answer, *mut c_void);
    nimbra_wpe_view_scroll_to: fn(View, c_double, c_double);
    nimbra_wpe_view_pointer: fn(View, c_int, c_double, c_double, c_uint, c_uint, c_uint);
    nimbra_wpe_view_scroll: fn(View, c_double, c_double, c_int, c_double, c_double, c_uint);
    nimbra_wpe_view_key: fn(View, c_int, c_uint, c_uint, c_uint);
    nimbra_wpe_view_focus: fn(View, c_int);
    nimbra_wpe_view_editing_command: fn(View, *const c_char);
    nimbra_wpe_view_terminate: fn(View);
    nimbra_wpe_editor_new: fn(*mut c_void, c_int, c_int, c_double) -> View;
    nimbra_wpe_view_menu_guess: fn(View, c_int);
    nimbra_wpe_view_key_ending: fn(View, c_uint, c_uint, c_uint, *const c_char);
    nimbra_wpe_im_preedit: fn(View, *const c_char, c_uint);
    nimbra_wpe_im_commit: fn(View, *const c_char);
}

/// The glue's functions; `None` in a build without WPE WebKit.
pub fn get() -> Option<&'static Fns> {
    static LINKED: Option<Fns> = FNS;
    LINKED.as_ref()
}
