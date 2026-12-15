//! The app itself in GPUI's test app: `Nimbra` in a window of its own, on the sample mail,
//! with its files in the tests' folders (`folders::sandbox`). Nothing reaches the network,
//! the keychain or the user's own settings.

use super::*;

/// The app's window, as `main` opens it, on the sample mail.
pub(super) fn open(
    app: &mut gpui::TestAppContext,
) -> (Entity<Nimbra>, &mut gpui::VisualTestContext) {
    crate::folders::sandbox();
    app.update(crate::apply_shortcuts);
    let (nimbra, cx) = app.add_window_view(|window, cx| {
        let nimbra = Nimbra::new(cx);
        window.focus(&nimbra.focus_handle(), cx);
        nimbra
    });
    cx.run_until_parked();
    (nimbra, cx)
}

#[test]
fn the_app_opens_on_the_sample_mail() {
    let mut app = gpui::TestAppContext::single();
    let (nimbra, cx) = open(&mut app);
    let (demo, rows) = nimbra.read_with(cx, |nimbra, _| (nimbra.is_demo(), nimbra.mails.len()));
    assert!(demo, "no account in the tests' folders: the sample mail");
    assert!(rows > 0);
}

#[test]
fn j_and_k_move_through_the_list() {
    let mut app = gpui::TestAppContext::single();
    let (nimbra, cx) = open(&mut app);
    let first = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    cx.simulate_keystrokes("j");
    let next = nimbra.read_with(cx, |nimbra, _| nimbra.selected);
    assert_ne!(next, first);
    cx.simulate_keystrokes("k");
    assert_eq!(nimbra.read_with(cx, |nimbra, _| nimbra.selected), first);
}

#[test]
fn e_marks_the_open_thread_done() {
    let mut app = gpui::TestAppContext::single();
    let (nimbra, cx) = open(&mut app);
    let before = nimbra.read_with(cx, |nimbra, _| nimbra.visible().len());
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    assert_eq!(
        nimbra.read_with(cx, |nimbra, _| nimbra.visible().len()),
        before - 1
    );
}

#[test]
fn c_opens_the_composer() {
    let mut app = gpui::TestAppContext::single();
    let (nimbra, cx) = open(&mut app);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |nimbra, _| nimbra.compose.is_some()));
}
