// The input method of the views WebKit draws for the app: a WPEInputMethodContext that the
// app's own input method feeds, so WebKit shows what is being composed (preedit) and takes
// what is committed, and tells the app where the caret is, for the candidate window.
//
// GPUI owns the input method: it talks to fcitx, IBus or XIM (X11's, with xkb's compose for
// dead keys) and the compositor's text input (Wayland), and hands the results to the
// focused element's input handler, the editor's (`src/webview/wpe/editor.rs`). That handler
// calls `nimbra_wpe_im_*` (glue.c), which land here. WebKit asks the display for a context per
// view (`nimbra_input_method_context_new`, glue.c's weak hook).
//
// Everything runs on WebKit's thread.
#include <wpe/webkit.h>
#include <wpe/wpe-platform.h>
#include <string.h>

// What the app is told (glue.c, which knows each view's app side).
void nimbra_wpe_tell_caret(WPEView *view, int x, int y, int width, int height);
void nimbra_wpe_tell_editable(WPEView *view, int editable);
void nimbra_wpe_tell_im_reset(WPEView *view);

#define NIMBRA_TYPE_IM (nimbra_im_get_type())
G_DECLARE_FINAL_TYPE(NimbraIM, nimbra_im, NIMBRA, IM, WPEInputMethodContext)
struct _NimbraIM {
    WPEInputMethodContext parent;
    // What is being composed (UTF-8), and the cursor in it, in characters. NULL when not
    // composing.
    char *preedit;
    guint cursor;
    // The text the key being sent ends a composition with (`nimbra_im_key_text`): the filter
    // commits it in place of the key's own.
    char *key_text;
};
G_DEFINE_FINAL_TYPE(NimbraIM, nimbra_im, WPE_TYPE_INPUT_METHOD_CONTEXT)

// The view's context, kept on the view as a weak reference: the view's WebKit page owns the
// context, which may go first.
#define VIEW_IM "nimbra-im"

static WPEView *view_of(NimbraIM *self) {
    return wpe_input_method_context_get_view(WPE_INPUT_METHOD_CONTEXT(self));
}

static void get_preedit_string(WPEInputMethodContext *context, char **text, GList **underlines, guint *cursor_offset) {
    NimbraIM *self = NIMBRA_IM(context);
    const char *preedit = self->preedit ? self->preedit : "";
    if (text)
        *text = g_strdup(preedit);
    if (underlines) {
        // All of it underlined, as composition shows everywhere else.
        glong length = g_utf8_strlen(preedit, -1);
        *underlines = length ? g_list_append(NULL, wpe_input_method_underline_new(0, (guint)length)) : NULL;
    }
    if (cursor_offset)
        *cursor_offset = self->cursor;
}

// Ends the composition shown, if any, without committing it.
static void finish_preedit(NimbraIM *self) {
    if (!self->preedit)
        return;
    g_clear_pointer(&self->preedit, g_free);
    self->cursor = 0;
    g_signal_emit_by_name(self, "preedit-changed");
    g_signal_emit_by_name(self, "preedit-finished");
}

// Commits `text`: in place of the composition when there is one, which the page then sees
// end with it (compositionend's data is the text), as browsers do.
static void commit(NimbraIM *self, const char *text) {
    gboolean composing = self->preedit != NULL;
    g_clear_pointer(&self->preedit, g_free);
    self->cursor = 0;
    g_signal_emit_by_name(self, "committed", text);
    if (composing)
        g_signal_emit_by_name(self, "preedit-finished");
}

static gboolean filter_key_event(WPEInputMethodContext *context, WPEEvent *event) {
    NimbraIM *self = NIMBRA_IM(context);
    if (!self->key_text || wpe_event_get_event_type(event) != WPE_EVENT_KEYBOARD_KEY_DOWN)
        return FALSE;
    // This key ends a composition (a dead key's second key): the composition goes, and the
    // composed text is committed instead of the key's own. WebKit gives the page a keydown
    // marked as composing, as for any input method.
    char *text = g_steal_pointer(&self->key_text);
    commit(self, text);
    g_free(text);
    return TRUE;
}

static void focus_in(WPEInputMethodContext *context) { nimbra_wpe_tell_editable(view_of(NIMBRA_IM(context)), 1); }

static void focus_out(WPEInputMethodContext *context) {
    NimbraIM *self = NIMBRA_IM(context);
    g_clear_pointer(&self->preedit, g_free);
    self->cursor = 0;
    nimbra_wpe_tell_editable(view_of(self), 0);
}

static void set_cursor_area(WPEInputMethodContext *context, int x, int y, int width, int height) {
    nimbra_wpe_tell_caret(view_of(NIMBRA_IM(context)), x, y, width, height);
}

static void set_surrounding(WPEInputMethodContext *context, const char *text, guint length, guint cursor,
                            guint selection) {}

static void reset(WPEInputMethodContext *context) {
    NimbraIM *self = NIMBRA_IM(context);
    if (!self->preedit)
        return;
    g_clear_pointer(&self->preedit, g_free);
    self->cursor = 0;
    nimbra_wpe_tell_im_reset(view_of(self));
}

static void nimbra_im_finalize(GObject *object) {
    NimbraIM *self = NIMBRA_IM(object);
    g_free(self->preedit);
    g_free(self->key_text);
    G_OBJECT_CLASS(nimbra_im_parent_class)->finalize(object);
}

static void nimbra_im_class_init(NimbraIMClass *klass) {
    WPEInputMethodContextClass *context = WPE_INPUT_METHOD_CONTEXT_CLASS(klass);
    context->get_preedit_string = get_preedit_string;
    context->filter_key_event = filter_key_event;
    context->focus_in = focus_in;
    context->focus_out = focus_out;
    context->set_cursor_area = set_cursor_area;
    context->set_surrounding = set_surrounding;
    context->reset = reset;
    G_OBJECT_CLASS(klass)->finalize = nimbra_im_finalize;
}
static void nimbra_im_init(NimbraIM *self) {}

static void free_weak_ref(gpointer data) {
    g_weak_ref_clear(data);
    g_free(data);
}

// The display's `create_input_method_context` (glue.c).
WPEInputMethodContext *nimbra_input_method_context_new(WPEDisplay *display, WPEView *view) {
    NimbraIM *context = g_object_new(NIMBRA_TYPE_IM, "view", view, NULL);
    GWeakRef *ref = g_new0(GWeakRef, 1);
    g_weak_ref_init(ref, context);
    g_object_set_data_full(G_OBJECT(view), VIEW_IM, ref, free_weak_ref);
    return WPE_INPUT_METHOD_CONTEXT(context);
}

// The view's context, with a reference the caller drops; NULL when it has none.
static NimbraIM *im_of(WPEView *view) {
    GWeakRef *ref = view ? g_object_get_data(G_OBJECT(view), VIEW_IM) : NULL;
    return ref ? g_weak_ref_get(ref) : NULL;
}

// What is being composed, with the cursor in it (characters); "" ends the composition
// without committing anything.
void nimbra_im_preedit(WPEView *view, const char *text, guint cursor) {
    NimbraIM *self = im_of(view);
    if (!self)
        return;
    if (!text || !*text) {
        finish_preedit(self);
    } else {
        gboolean started = self->preedit != NULL;
        g_free(self->preedit);
        self->preedit = g_strdup(text);
        self->cursor = MIN(cursor, (guint)g_utf8_strlen(text, -1));
        if (!started)
            g_signal_emit_by_name(self, "preedit-started");
        g_signal_emit_by_name(self, "preedit-changed");
    }
    g_object_unref(self);
}

// Text the input method has settled on, in place of the composition if there is one.
void nimbra_im_commit(WPEView *view, const char *text) {
    NimbraIM *self = im_of(view);
    if (!self)
        return;
    if (text && *text)
        commit(self, text);
    else
        finish_preedit(self);
    g_object_unref(self);
}

// The text the next key-down ends a composition with (see `filter_key_event`); NULL for
// none. Set just before the key is sent and cleared after.
void nimbra_im_key_text(WPEView *view, const char *text) {
    NimbraIM *self = im_of(view);
    if (!self)
        return;
    g_free(self->key_text);
    self->key_text = g_strdup(text);
    g_object_unref(self);
}
