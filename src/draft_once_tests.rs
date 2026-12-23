//! A draft is in one composer at most, and in none once it is sent (`Nimbra::edit_draft`),
//! whichever row or window it is opened from again. In GPUI's test app with a server in
//! memory, as `app_tests`.

use super::app_tests::{sent, signed_in, undo_time, wait};
use super::*;
use nimbra_core::testing::Fake;
use std::sync::atomic::Ordering::SeqCst;

/// A server with a draft to Mira, "d1" in conversation t1, and Nimbra open on Drafts.
fn a_draft() -> Arc<Fake> {
    let fake = Fake::new("me@example.com");
    let at = super::composer::now_ms() - 60_000;
    fake.add_message("t1", "m-d1", &["DRAFT"], at);
    put_draft(&fake, "d1", "See you at noon");
    fake
}

fn put_draft(fake: &Fake, id: &str, body: &str) {
    let draft = mail::Outgoing {
        to: "mira@example.com".into(),
        subject: "Lunch".into(),
        body: body.into(),
        // A reply: a save leaves it in its conversation.
        reply: Some(mail::ReplyTo {
            thread_id: "t1".into(),
            message_id: "<m1@example.com>".into(),
            references: Vec::new(),
        }),
        ..Default::default()
    };
    fake.drafts.lock().unwrap().insert(id.into(), draft);
    let mut threads = fake.draft_threads.lock().unwrap();
    threads.insert(id.into(), "t1".into());
}

/// Edit draft on t1's row in Drafts, once the server answered.
fn edit_in_drafts(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Drafts, cx));
    wait(cx, Duration::from_secs(1));
    nimbra.update(cx, |n, cx| {
        let row = n.row_of("t1", &n.account_id.clone()).expect("in Drafts");
        // The main window's, whichever has the keyboard.
        n.on_desk(None, cx, |n, cx| n.open_draft(row, false, cx));
    });
    cx.run_until_parked();
}

/// The serial of the composer on screen.
fn open(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Option<u64> {
    nimbra.read_with(cx, |n, _| n.compose.as_ref().map(|c| c.serial))
}

fn composers(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> usize {
    nimbra.read_with(cx, |n, _| n.composers().count())
}

#[test]
fn a_draft_sent_and_still_in_drafts_is_not_opened_to_be_sent_again() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    assert!(open(&nimbra, cx).is_some());
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    assert_eq!(open(&nimbra, cx), None, "waiting out Undo");
    edit_in_drafts(&nimbra, cx);
    assert_eq!(open(&nimbra, cx), None);
    let said = nimbra.read_with(cx, |n, _| n.notice.clone());
    assert_eq!(said, Some(t!("scheduling-being-sent")));
    // Taken back, it opens again.
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert!(open(&nimbra, cx).is_some());
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    assert_eq!(sent(&fake).len(), 1);
}

#[test]
fn a_message_that_waits_for_the_connection_is_not_opened_from_drafts() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    fake.offline.store(true, SeqCst);
    cx.simulate_keystrokes("secondary-enter");
    let undo = undo_time(&nimbra, cx);
    wait(cx, undo);
    let parked = nimbra.read_with(cx, |n, _| n.parked.len());
    assert_eq!((sent(&fake).len(), parked), (0, 0), "only its queue has it");
    let account = nimbra.read_with(cx, |n, _| n.account_id.clone());
    let holder = |id: &str, account: &str, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.draft_holder(account, id))
    };
    let sending = Some(super::composer::DraftHolder::Sending);
    assert_eq!(holder("d1", &account, cx), sending);
    assert_eq!(holder("d1", "another", cx), None, "another account's");
    fake.offline.store(false, SeqCst);
    edit_in_drafts(&nimbra, cx);
    assert_eq!(open(&nimbra, cx), None);
}

#[test]
fn a_draft_open_in_its_own_window_is_not_opened_beside_it_under_its_next_id() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    let serial = open(&nimbra, cx).expect("open");
    nimbra.update(cx, |n, cx| n.detach_compose(cx));
    cx.run_until_parked();
    assert_eq!(composers(&nimbra, cx), 1);
    // Its row in Drafts is another since: a conversation of its own, as IMAP lists it.
    nimbra.update(cx, |n, _| {
        let composer = n.composer_mut(serial).expect("detached");
        composer.listed_as = Some("before".into());
    });
    edit_in_drafts(&nimbra, cx);
    assert_eq!(composers(&nimbra, cx), 1, "the same draft");
    // Fetched before its last save, which gave it another id.
    nimbra.update(cx, |n, _| {
        let composer = n.composer_mut(serial).expect("detached");
        composer.past_drafts = composer.draft_id.replace("d2".into()).into_iter().collect();
    });
    edit_in_drafts(&nimbra, cx);
    assert_eq!(composers(&nimbra, cx), 1, "as it was before");
}

#[test]
fn undo_brings_back_no_second_composer_for_a_draft_opened_again_since() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake);
    edit_in_drafts(&nimbra, cx);
    cx.simulate_input("A change ");
    wait(cx, Duration::from_secs(3));
    // A new message takes its place, which Undo can take back, and is closed.
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.replaced.is_some()));
    nimbra.update(cx, |n, cx| n.close_compose(cx));
    cx.run_until_parked();
    edit_in_drafts(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.detach_compose(cx));
    cx.run_until_parked();
    assert_eq!(composers(&nimbra, cx), 1);
    nimbra.update(cx, |n, cx| n.on_desk(None, cx, |n, cx| n.undo(cx)));
    cx.run_until_parked();
    assert_eq!(composers(&nimbra, cx), 1);
}

#[test]
fn another_draft_opens_while_one_is_sent() {
    let fake = a_draft();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    edit_in_drafts(&nimbra, cx);
    cx.simulate_keystrokes("secondary-enter");
    cx.run_until_parked();
    fake.draft_threads.lock().unwrap().remove("d1");
    put_draft(&fake, "d9", "And the other one");
    edit_in_drafts(&nimbra, cx);
    let id = nimbra.read_with(cx, |n, _| {
        n.compose.as_ref().and_then(|c| c.draft_id.clone())
    });
    assert_eq!(id.as_deref(), Some("d9"));
}
