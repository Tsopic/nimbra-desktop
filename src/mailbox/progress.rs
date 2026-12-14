//! A read-only excerpt while a long conversation is arriving. Never a list row,
//! reply source or cache entry. Only the complete read reaches those paths.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(in crate::app) struct Reading {
    key: ThreadKey,
    stamp: Option<i64>,
    active: Arc<AtomicBool>,
    text: Option<SharedString>,
}

impl Reading {
    pub(super) fn new(key: ThreadKey, stamp: Option<i64>) -> Self {
        Self {
            key,
            stamp,
            active: Arc::new(AtomicBool::new(true)),
            text: None,
        }
    }

    pub(super) fn same(&self, key: &ThreadKey, stamp: Option<i64>) -> bool {
        &self.key == key && self.stamp == stamp
    }

    pub(super) fn token(&self) -> Arc<AtomicBool> {
        self.active.clone()
    }

    pub(super) fn matches(&self, token: &Arc<AtomicBool>) -> bool {
        Arc::ptr_eq(&self.active, token)
    }
}

impl Nimbra {
    pub(in crate::app) fn leave_read(&mut self, next: Option<&ThreadKey>, cx: &App) {
        if let Some(read) = &self.reading
            && Some(&read.key) != next
        {
            if !self
                .message_windows
                .iter()
                .any(|w| w.read(cx).is_ok_and(|w| w.key() == read.key.0))
            {
                read.active.store(false, Ordering::Release);
            }
            self.reading = None;
        }
    }

    pub(in crate::app) fn read_excerpt(&self, mail: &Mail) -> Option<SharedString> {
        let read = self.reading.as_ref()?;
        (read.key == self.thread_key(mail))
            .then(|| read.text.clone())
            .flatten()
    }

    pub(super) fn start_read(
        &mut self,
        key: ThreadKey,
        stamp: Option<i64>,
        cx: &mut Context<Self>,
    ) -> (Arc<AtomicBool>, futures::channel::oneshot::Sender<String>) {
        self.leave_read(None, cx);
        let read = Reading::new(key, stamp);
        let token = read.token();
        self.reading = Some(read);
        let (send, receive) = futures::channel::oneshot::channel::<String>();
        let current = token.clone();
        cx.spawn(async move |this, cx| {
            if let Ok(text) = receive.await {
                this.update(cx, |this, cx| {
                    if let Some(read) = &mut this.reading
                        && read.matches(&current)
                    {
                        read.text = Some(text.into());
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
        (token, send)
    }
}

pub(super) fn excerpt(messages: &[mail::Message], bin: Option<mail::Bin>) -> String {
    let mut out = String::new();
    for message in messages.iter().rev().filter(|m| m.bin == bin).take(3) {
        let body: String = message
            .blocks
            .iter()
            .flat_map(|b| b.text.chars().chain(['\n']))
            .take(1200)
            .collect();
        if body.trim().is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&message.sender);
        out.push('\n');
        out.push_str(body.trim());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excerpts_keep_spam_and_deleted_messages_out_of_the_inbox() {
        use nimbra_core::{mail::Provider, testing::Fake};
        let fake = Fake::new("reader@example.org");
        let mut batch = Vec::new();
        for (i, (id, label)) in [
            ("first", "INBOX"),
            ("second", "INBOX"),
            ("junk", "SPAM"),
            ("deleted", "TRASH"),
        ]
        .into_iter()
        .enumerate()
        {
            fake.add(Fake::thread(id, &[label], i as i64));
            batch.extend(fake.thread(id).unwrap());
        }
        let inbox = excerpt(&batch, None);
        assert!(inbox.starts_with("Sender second"));
        assert!(inbox.contains("Body of first"));
        assert!(!inbox.contains("junk") && !inbox.contains("deleted"));
        assert_eq!(
            excerpt(&batch, Some(mail::Bin::Trash)),
            "Sender deleted\nBody of deleted"
        );
        assert_eq!(
            excerpt(&batch, Some(mail::Bin::Spam)),
            "Sender junk\nBody of junk"
        );
    }

    #[test]
    fn old_read_cannot_replace_a_new_open_of_the_same_thread() {
        let key = ("t".into(), "a".into());
        let first = Reading::new(key.clone(), Some(1));
        assert!(first.same(&key, Some(1)));
        assert!(!first.same(&key, Some(2)));
        let second = Reading::new(key, Some(1));
        assert!(first.matches(&first.token()));
        assert!(!second.matches(&first.token()));
    }
}
