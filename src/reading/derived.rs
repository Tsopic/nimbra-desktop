//! What the reader works out from a message's blocks to draw them, kept between frames
//! instead of worked out again for each one: every block's text as GPUI draws it (shared,
//! not copied each frame), where the message's quoted history starts
//! (`quoted::history_block`, which reads every line of it), and the start of a message too
//! long to lay out at once (`shown_start`). Also whether an email's HTML has any text in it
//! (`no_content`), which parses the whole email.
//!
//! Kept by what the blocks say (a fingerprint of all of it), never by where they are in
//! memory, so a message changed in place, or a new one where an old one was, is worked out
//! again. A few dozen messages and a bounded amount of text at most: the one drawn least
//! lately goes first. A message larger than the whole allowance is never kept (it is worked
//! out each time, as before).

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use gpui::SharedString;

use crate::rich::{Block, Kind};

/// The most messages whose drawing is kept.
const MOST_KEPT: usize = 48;
/// The most text kept for them, in bytes (a long message's start counts as well).
const MOST_BYTES: usize = 24 * 1024 * 1024;
/// The most emails whose "is there any text in it" is kept.
const MOST_HTML: usize = 64;

/// A message's blocks as the reader draws them.
pub(super) struct Drawn {
    /// Each block's text, as GPUI draws it, by place.
    pub(super) texts: Rc<[SharedString]>,
    /// The block its quoted history starts at (`quoted::history_block`).
    pub(super) history: Option<usize>,
    /// For a message too long to lay out at once, its start (`shown_start`) with that
    /// start's texts.
    pub(super) start: Option<(Vec<Block>, Rc<[SharedString]>)>,
}

impl Drawn {
    fn of(blocks: &[Block]) -> Drawn {
        Drawn {
            texts: texts_of(blocks),
            history: crate::quoted::history_block(blocks),
            start: super::shown_start(blocks).map(|start| {
                let texts = texts_of(&start);
                (start, texts)
            }),
        }
    }

    /// About how much memory its text takes.
    fn bytes(&self) -> usize {
        let texts = |texts: &[SharedString]| texts.iter().map(|t| t.len()).sum::<usize>();
        texts(&self.texts)
            + self.start.as_ref().map_or(0, |(start, shared)| {
                texts(shared) + start.iter().map(|b| b.text.len()).sum::<usize>()
            })
    }
}

fn texts_of(blocks: &[Block]) -> Rc<[SharedString]> {
    blocks
        .iter()
        .map(|block| SharedString::from(block.text.clone()))
        .collect()
}

/// A fingerprint of everything in `blocks` that drawing them reads.
pub(super) fn fingerprint(blocks: &[Block]) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    blocks.len().hash(&mut h);
    for block in blocks {
        block.text.hash(&mut h);
        block.quote.hash(&mut h);
        std::mem::discriminant(&block.kind).hash(&mut h);
        match &block.kind {
            Kind::Heading(level) => level.hash(&mut h),
            Kind::Item { marker, depth } => {
                marker.hash(&mut h);
                depth.hash(&mut h);
            }
            Kind::Image {
                src,
                alt,
                width,
                height,
            } => {
                src.hash(&mut h);
                alt.hash(&mut h);
                width.hash(&mut h);
                height.hash(&mut h);
            }
            _ => {}
        }
        block.spans.len().hash(&mut h);
        for span in &block.spans {
            span.range.start.hash(&mut h);
            span.range.end.hash(&mut h);
            (span.bold, span.italic, span.code).hash(&mut h);
            span.link.hash(&mut h);
        }
    }
    h.finish()
}

/// Values kept by key, at most `most` of them and `most_bytes` in all; the one used least
/// lately goes first.
pub(super) struct Kept<V> {
    most: usize,
    most_bytes: usize,
    bytes: usize,
    tick: u64,
    /// By key: when last used, its size, and itself.
    entries: HashMap<u64, (u64, usize, V)>,
}

impl<V: Clone> Kept<V> {
    pub(super) fn new(most: usize, most_bytes: usize) -> Self {
        Kept {
            most,
            most_bytes,
            bytes: 0,
            tick: 0,
            entries: HashMap::new(),
        }
    }

    pub(super) fn get(&mut self, key: u64) -> Option<V> {
        self.tick += 1;
        let tick = self.tick;
        self.entries.get_mut(&key).map(|(used, _, value)| {
            *used = tick;
            value.clone()
        })
    }

    pub(super) fn put(&mut self, key: u64, size: usize, value: V) {
        if size > self.most_bytes || self.most == 0 {
            return;
        }
        self.tick += 1;
        if let Some((_, old, _)) = self.entries.insert(key, (self.tick, size, value)) {
            self.bytes -= old;
        }
        self.bytes += size;
        while self.entries.len() > self.most || self.bytes > self.most_bytes {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (used, _, _))| *used)
                .map(|(key, _)| *key)
            else {
                break;
            };
            if let Some((_, size, _)) = self.entries.remove(&oldest) {
                self.bytes -= size;
            }
        }
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }
}

thread_local! {
    static DRAWN: RefCell<Kept<Rc<Drawn>>> = RefCell::new(Kept::new(MOST_KEPT, MOST_BYTES));
    static NO_TEXT: RefCell<Kept<bool>> = RefCell::new(Kept::new(MOST_HTML, usize::MAX));
}

pub(super) fn clear() {
    DRAWN.with(|kept| *kept.borrow_mut() = Kept::new(MOST_KEPT, MOST_BYTES));
    NO_TEXT.with(|kept| *kept.borrow_mut() = Kept::new(MOST_HTML, usize::MAX));
}

/// `blocks` as the reader draws them: kept from an earlier frame when they are the same.
pub(super) fn drawn(blocks: &[Block]) -> Rc<Drawn> {
    let key = fingerprint(blocks);
    if let Some(kept) = DRAWN.with(|kept| kept.borrow_mut().get(key)) {
        return kept;
    }
    let made = Rc::new(Drawn::of(blocks));
    let size = made.bytes();
    DRAWN.with(|kept| kept.borrow_mut().put(key, size, made.clone()));
    made
}

/// Whether an email's HTML has no text the reader would draw (`rich::from_html` makes no
/// block of it): parsed once, not each frame.
pub(super) fn html_has_no_text(html: &str) -> bool {
    let key = {
        let mut h = std::hash::DefaultHasher::new();
        html.hash(&mut h);
        h.finish()
    };
    if let Some(kept) = NO_TEXT.with(|kept| kept.borrow_mut().get(key)) {
        return kept;
    }
    let empty = crate::rich::from_html(html).is_empty();
    NO_TEXT.with(|kept| kept.borrow_mut().put(key, 0, empty));
    empty
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rich;

    fn texts(drawn: &Drawn) -> Vec<&str> {
        drawn.texts.iter().map(|t| &**t).collect()
    }

    #[test]
    fn the_same_blocks_are_drawn_from_what_was_kept_and_changed_ones_again() {
        let blocks = rich::from_text(vec!["Hi.".into(), "See you then.".into()]);
        let first = drawn(&blocks);
        assert_eq!(texts(&first), ["Hi.", "See you then."]);
        // A copy elsewhere in memory is the same message.
        let copy = blocks.clone();
        assert!(Rc::ptr_eq(&first, &drawn(&copy)));
        // A word changed, or a link added, is another.
        let mut changed = blocks.clone();
        changed[1].text = "See you soon.".into();
        let again = drawn(&changed);
        assert!(!Rc::ptr_eq(&first, &again));
        assert_eq!(texts(&again), ["Hi.", "See you soon."]);
        let mut linked = blocks.clone();
        linked[0].spans.push(rich::Span {
            range: 0..2,
            bold: false,
            italic: false,
            code: false,
            link: Some("https://example.com".into()),
        });
        assert_ne!(fingerprint(&blocks), fingerprint(&linked));
    }

    #[test]
    fn what_is_kept_is_what_the_reader_works_out_itself() {
        let quoted = rich::from_text(vec![
            "Sounds good.".into(),
            "On Mon, Ana wrote:".into(),
            "> Lunch?".into(),
        ]);
        assert_eq!(
            drawn(&quoted).history,
            crate::quoted::history_block(&quoted)
        );
        let log = "line of a log\n".repeat(super::super::SHOWN_CHARS / 10);
        let long = rich::from_text(vec!["Report:".into(), log]);
        let kept = drawn(&long);
        let (start, start_texts) = kept.start.as_ref().unwrap();
        assert_eq!(Some(start.clone()), super::super::shown_start(&long));
        assert_eq!(start_texts.len(), start.len());
        assert!(drawn(&quoted).start.is_none());
    }

    #[test]
    fn the_least_lately_used_goes_first_and_the_text_is_bounded() {
        let mut kept: Kept<u32> = Kept::new(2, 100);
        kept.put(1, 10, 1);
        kept.put(2, 10, 2);
        assert_eq!(kept.get(1), Some(1));
        kept.put(3, 10, 3);
        // 2 was used least lately.
        assert_eq!(kept.get(2), None);
        assert_eq!(kept.get(1), Some(1));
        assert_eq!(kept.get(3), Some(3));
        // Too large to keep at all: nothing goes for it.
        kept.put(4, 101, 4);
        assert_eq!(kept.get(4), None);
        assert_eq!(kept.len(), 2);
        // Over the bytes allowed: the oldest go until it fits.
        kept.put(5, 95, 5);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept.get(5), Some(5));
        // The same key again counts once.
        kept.put(5, 50, 6);
        kept.put(6, 50, 7);
        assert_eq!(kept.len(), 2);
    }

    #[test]
    fn an_email_without_text_is_told_as_parsing_it_would() {
        for html in [
            "",
            "<div></div>",
            "<p>Hello</p>",
            "<img src=\"https://example.com/a.png\" alt=\"\">",
        ] {
            assert_eq!(html_has_no_text(html), rich::from_html(html).is_empty());
            // And again, from what was kept.
            assert_eq!(html_has_no_text(html), rich::from_html(html).is_empty());
        }
    }
}
