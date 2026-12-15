// The print renderer's WPE side (`src/print_linux/render.rs`): a headless WebKitWebView
// that the print page is loaded into, measured and photographed page by page. It never
// shows on screen and needs no display.
//
// Built and linked with the email views' glue (`build.rs`). Every function runs on WPE's
// GLib thread.
//
// The page is untrusted mail, so the view is locked down as the email views are
// (`src/webview/mod.rs`): the page's own scripts never run (`enable-javascript-markup`
// off; the page's policy allows none either), only the app's measuring scripts do; it never
// navigates and opens no windows; it keeps nothing (an ephemeral network session).
#include <wpe/webkit.h>
#include <wpe/wpe-platform.h>
#include <wpe/headless/wpe-headless.h>

// Called once per request. `error` is set when it failed; otherwise `text` (a script's
// answer) or `pixels` (a snapshot, premultiplied BGRA rows `stride` bytes apart) when the
// request has one. Every pointer is valid only during the call.
typedef void (*nimbra_print_done)(void *ctx, const char *error, const char *text,
                                  const guint8 *pixels, int width, int height, int stride);

typedef struct {
    WebKitWebView *web;
    WPEView *view;
    WPEToplevel *top;
    // The load being waited for.
    nimbra_print_done load_done;
    void *load_ctx;
    gboolean loaded;
} NimbraPrint;

typedef struct {
    NimbraPrint *print;
    nimbra_print_done done;
    void *ctx;
} Request;

static void finish_load(NimbraPrint *p, const char *error) {
    nimbra_print_done done = p->load_done;
    void *ctx = p->load_ctx;
    p->load_done = NULL;
    p->load_ctx = NULL;
    if (done) done(ctx, error, NULL, NULL, 0, 0, 0);
}

static void load_changed(WebKitWebView *web, WebKitLoadEvent event, gpointer data) {
    NimbraPrint *p = data;
    if (event == WEBKIT_LOAD_FINISHED && !p->loaded) {
        p->loaded = TRUE;
        finish_load(p, NULL);
    }
}

static gboolean load_failed(WebKitWebView *web, WebKitLoadEvent event, const char *uri,
                            GError *error, gpointer data) {
    NimbraPrint *p = data;
    if (!p->loaded) {
        p->loaded = TRUE;
        finish_load(p, error && error->message ? error->message : "load failed");
    }
    return TRUE;
}

static void process_gone(WebKitWebView *web, WebKitWebProcessTerminationReason reason,
                         gpointer data) {
    NimbraPrint *p = data;
    p->loaded = TRUE;
    finish_load(p, "web process ended");
}

// Only the app's own page loads: the mail can never take the view anywhere, nor open a
// window.
static gboolean decide(WebKitWebView *web, WebKitPolicyDecision *decision,
                       WebKitPolicyDecisionType type, gpointer data) {
    if (type == WEBKIT_POLICY_DECISION_TYPE_RESPONSE) return FALSE;
    if (type == WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION) {
        WebKitNavigationAction *action = webkit_navigation_policy_decision_get_navigation_action(
            WEBKIT_NAVIGATION_POLICY_DECISION(decision));
        WebKitURIRequest *request = webkit_navigation_action_get_request(action);
        const char *uri = request ? webkit_uri_request_get_uri(request) : NULL;
        if (webkit_navigation_action_get_navigation_type(action) == WEBKIT_NAVIGATION_TYPE_OTHER &&
            !webkit_navigation_action_is_user_gesture(action) && uri &&
            g_str_equal(uri, "about:blank")) {
            webkit_policy_decision_use(decision);
            return TRUE;
        }
    }
    webkit_policy_decision_ignore(decision);
    return TRUE;
}

static WebKitWebView *no_window(WebKitWebView *web, WebKitNavigationAction *action, gpointer data) {
    return NULL;
}

void *nimbra_print_new(double scale, int width, int height) {
    static WPEDisplay *display = NULL;
    if (!display) {
        display = wpe_display_headless_new();
        GError *error = NULL;
        if (!wpe_display_connect(display, &error)) {
            g_clear_error(&error);
            g_clear_object(&display);
            return NULL;
        }
    }
    WebKitSettings *settings = webkit_settings_new();
    webkit_settings_set_enable_javascript_markup(settings, FALSE);
    webkit_settings_set_javascript_can_open_windows_automatically(settings, FALSE);
    webkit_settings_set_enable_developer_extras(settings, FALSE);
    webkit_settings_set_enable_html5_local_storage(settings, FALSE);
    webkit_settings_set_enable_html5_database(settings, FALSE);
    webkit_settings_set_enable_page_cache(settings, FALSE);
    webkit_settings_set_enable_webaudio(settings, FALSE);
    webkit_settings_set_enable_webgl(settings, FALSE);
    webkit_settings_set_enable_media(settings, FALSE);
    webkit_settings_set_media_playback_requires_user_gesture(settings, TRUE);
    webkit_settings_set_print_backgrounds(settings, TRUE);
    WebKitNetworkSession *session = webkit_network_session_new_ephemeral();
    NimbraPrint *p = g_new0(NimbraPrint, 1);
    p->web = g_object_new(WEBKIT_TYPE_WEB_VIEW, "display", display, "settings", settings,
                          "network-session", session, NULL);
    g_object_unref(settings);
    g_object_unref(session);
    WebKitColor white = {1, 1, 1, 1};
    webkit_web_view_set_background_color(p->web, &white);
    p->view = webkit_web_view_get_wpe_view(p->web);
    p->top = wpe_view_get_toplevel(p->view);
    if (p->top) wpe_toplevel_scale_changed(p->top, scale);
    if (p->top) wpe_toplevel_resized(p->top, width, height);
    wpe_view_resized(p->view, width, height);
    g_signal_connect(p->web, "load-changed", G_CALLBACK(load_changed), p);
    g_signal_connect(p->web, "load-failed", G_CALLBACK(load_failed), p);
    g_signal_connect(p->web, "web-process-terminated", G_CALLBACK(process_gone), p);
    g_signal_connect(p->web, "decide-policy", G_CALLBACK(decide), p);
    g_signal_connect(p->web, "create", G_CALLBACK(no_window), NULL);
    return p;
}

// The page's size in CSS pixels, and device pixels per CSS pixel: the snapshot is the
// size times the scale.
void nimbra_print_resize(void *data, int width, int height, double scale) {
    NimbraPrint *p = data;
    if (p->top) {
        wpe_toplevel_scale_changed(p->top, scale);
        wpe_toplevel_resized(p->top, width, height);
    }
    wpe_view_resized(p->view, width, height);
}

void nimbra_print_load(void *data, const char *html, nimbra_print_done done, void *ctx) {
    NimbraPrint *p = data;
    finish_load(p, "replaced by another page");
    p->loaded = FALSE;
    p->load_done = done;
    p->load_ctx = ctx;
    webkit_web_view_load_html(p->web, html, NULL);
}

static void evaluated(GObject *source, GAsyncResult *result, gpointer data) {
    Request *r = data;
    GError *error = NULL;
    JSCValue *value = webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(source), result, &error);
    if (!value) {
        r->done(r->ctx, error && error->message ? error->message : "script failed", NULL, NULL, 0, 0, 0);
        g_clear_error(&error);
    } else {
        char *text = jsc_value_is_string(value) ? jsc_value_to_string(value) : g_strdup("");
        r->done(r->ctx, NULL, text, NULL, 0, 0, 0);
        g_free(text);
        g_object_unref(value);
    }
    g_free(r);
}

// Runs one of the app's scripts (never the page's), answering what it returns as text
// (strings only; anything else is "").
void nimbra_print_eval(void *data, const char *script, nimbra_print_done done, void *ctx) {
    NimbraPrint *p = data;
    Request *r = g_new0(Request, 1);
    r->print = p;
    r->done = done;
    r->ctx = ctx;
    webkit_web_view_evaluate_javascript(p->web, script, -1, NULL, NULL, NULL, evaluated, r);
}

static void photographed(GObject *source, GAsyncResult *result, gpointer data) {
    Request *r = data;
    GError *error = NULL;
    WebKitImage *image = webkit_web_view_get_snapshot_finish(WEBKIT_WEB_VIEW(source), result, &error);
    if (!image) {
        r->done(r->ctx, error && error->message ? error->message : "no snapshot", NULL, NULL, 0, 0, 0);
        g_clear_error(&error);
    } else {
        GBytes *bytes = webkit_image_as_bytes(image);
        gsize size = 0;
        const guint8 *pixels = bytes ? g_bytes_get_data(bytes, &size) : NULL;
        int width = webkit_image_get_width(image), height = webkit_image_get_height(image);
        int stride = webkit_image_get_stride(image);
        if (pixels && stride >= width * 4 && size >= (gsize)stride * (gsize)height)
            r->done(r->ctx, NULL, NULL, pixels, width, height, stride);
        else
            r->done(r->ctx, "unexpected snapshot", NULL, NULL, 0, 0, 0);
        g_object_unref(image);
    }
    g_free(r);
}

// What the view shows now (its size at its scroll position), on white.
void nimbra_print_snapshot(void *data, nimbra_print_done done, void *ctx) {
    NimbraPrint *p = data;
    Request *r = g_new0(Request, 1);
    r->print = p;
    r->done = done;
    r->ctx = ctx;
    webkit_web_view_get_snapshot(p->web, WEBKIT_SNAPSHOT_REGION_VISIBLE, WEBKIT_SNAPSHOT_OPTIONS_NONE,
                                 NULL, photographed, r);
}

static gboolean waited(gpointer data) {
    Request *r = data;
    r->done(r->ctx, NULL, NULL, NULL, 0, 0, 0);
    g_free(r);
    return G_SOURCE_REMOVE;
}

// Answers after `ms` milliseconds, for the page's images and fonts to arrive.
void nimbra_print_wait(void *data, int ms, nimbra_print_done done, void *ctx) {
    Request *r = g_new0(Request, 1);
    r->print = data;
    r->done = done;
    r->ctx = ctx;
    // On this thread's own context (WPE's thread has one of its own), not GLib's default.
    GSource *source = g_timeout_source_new(ms > 0 ? (guint)ms : 0);
    g_source_set_callback(source, waited, r, NULL);
    g_source_attach(source, g_main_context_get_thread_default());
    g_source_unref(source);
}

void nimbra_print_free(void *data) {
    NimbraPrint *p = data;
    finish_load(p, "closed");
    g_signal_handlers_disconnect_by_data(p->web, p);
    g_object_unref(p->web);
    g_free(p);
}
