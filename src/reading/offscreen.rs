//! What of the open conversation is far out of sight in the main window's reading pane, so
//! it is not drawn (laid out, its text shaped, its pictures decoded) until it comes near.
//!
//! An open earlier message far out of sight stands as an empty block of the height it last
//! had (only in the reader, not in an email's own formatting, whose web views are placed
//! by what is drawn). A picture whose size the mail gives stands as an empty box of that
//! size until it is near: a picture never drawn yet waits until it is known to be near,
//! so the pictures of a long newsletter are decoded as they come into sight, not all when
//! it opens. Nothing moves for it: what stands in is as large as what it stands for.
//!
//! Where each part is is noted as it is drawn (`note`), in the conversation's own
//! coordinates (from the top of what scrolls), so the next frame can tell from the pane's
//! scroll alone. A part far out of sight comes back once it is nearer than `NEAR` pane
//! heights, and one drawn goes only once it is further than `FAR`, so one at the edge does
//! not come and go each frame. What is noted is forgotten when the conversation, or
//! anything that changes how tall its parts are, changes (`begin`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// How far out of sight, in pane heights above or below it, a drawn part must be to be
/// left out.
pub(super) const FAR: f32 = 1.5;
/// How near, in pane heights, a part left out must come to be drawn again.
pub(super) const NEAR: f32 = 1.0;
/// The most pictures remembered as drawn (decoded) before the list starts again.
const MOST_DRAWN: usize = 4096;

/// A part of the open conversation, by its place: a message (0 the latest, `k + 1` for
/// `earlier[k]`), or a picture by its block's id (`selection::BLOCK_IDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    Message(usize),
    Picture(usize),
}

/// Where a part was laid out: its top, from the top of what scrolls, and its height (px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Extent {
    pub(super) top: f32,
    pub(super) height: f32,
}

/// What of the conversation shows: from `top` (px from the top of what scrolls) for the
/// pane's `height`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sight {
    pub(super) top: f32,
    pub(super) height: f32,
}

/// Notes where a part is drawn, in the frame it is drawn (`note`).
pub(super) type Note = Box<dyn Fn(gpui::Bounds<gpui::Pixels>, &mut gpui::Window)>;

/// Whether a part laid out at `extent` is out of sight enough to be left out: further than
/// `FAR` pane heights, or `NEAR` when it was left out last time (`was`).
pub(super) fn out_of_sight(extent: Extent, sight: Sight, was: bool) -> bool {
    if sight.height <= 0. {
        return false;
    }
    let margin = sight.height * if was { NEAR } else { FAR };
    extent.top + extent.height < sight.top - margin
        || extent.top > sight.top + sight.height + margin
}

#[derive(Default)]
struct Entry {
    extent: Option<Extent>,
    /// Left out when last drawn.
    out: bool,
}

#[derive(Default)]
struct State {
    /// What the parts' places were noted for (`begin`).
    layout: u64,
    sight: Option<Sight>,
    parts: HashMap<Part, Entry>,
    /// Pictures drawn at least once: decoded already, so drawing them again costs nothing.
    drawn: HashSet<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub(super) fn clear() {
    STATE.with(|state| *state.borrow_mut() = State::default());
}

/// A frame of the conversation begins: `layout` sums up what makes its parts as tall as
/// they are (the thread, its messages, the column, the text size, the pictures in), and
/// `sight` is what of it shows (`None` before the pane is laid out: everything is drawn).
pub(super) fn begin(layout: u64, sight: Option<Sight>) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.layout != layout {
            state.layout = layout;
            state.parts.clear();
        }
        state.sight = sight;
    });
}

/// The height an open earlier message stands as, when it is far out of sight; `None`:
/// draw it. Only when `allowed` (nothing moving, nothing being picked).
pub(super) fn message_out(part: Part, allowed: bool) -> Option<f32> {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let sight = state.sight;
        let entry = state.parts.entry(part).or_default();
        let out = match (allowed, sight, entry.extent) {
            (true, Some(sight), Some(extent)) if extent.height > 0. => {
                out_of_sight(extent, sight, entry.out)
            }
            _ => false,
        };
        entry.out = out;
        if out {
            entry.extent.map(|extent| extent.height)
        } else {
            None
        }
    })
}

/// Whether a picture (from `src`) stands as an empty box this frame: when it is far out of
/// sight, or it was never drawn and where it is is not known yet.
pub(super) fn picture_waits(part: Part, src: &str) -> bool {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let Some(sight) = state.sight else {
            return false;
        };
        let drawn = state.drawn.contains(src);
        let entry = state.parts.entry(part).or_default();
        let out = match entry.extent {
            Some(extent) => out_of_sight(extent, sight, entry.out),
            None => !drawn,
        };
        entry.out = out;
        out
    })
}

/// A picture is drawn (and so decoded).
pub(super) fn picture_drawn(src: &str) {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.drawn.contains(src) {
            return;
        }
        if state.drawn.len() >= MOST_DRAWN {
            state.drawn.clear();
        }
        state.drawn.insert(src.to_string());
    });
}

/// Whether a part was left out when last drawn.
pub(super) fn was_out(part: Part) -> bool {
    STATE.with(|state| {
        state
            .borrow()
            .parts
            .get(&part)
            .is_some_and(|entry| entry.out)
    })
}

/// Notes where a part is, as it is drawn. True when it was left out and is near now: the
/// frame is drawn again, with it.
pub(super) fn note(part: Part, extent: Extent, sight: Sight) -> bool {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let entry = state.parts.entry(part).or_default();
        entry.extent = Some(extent);
        entry.out && !out_of_sight(extent, sight, true)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANE: Sight = Sight {
        top: 1000.,
        height: 800.,
    };

    fn at(top: f32, height: f32) -> Extent {
        Extent { top, height }
    }

    #[test]
    fn a_part_goes_far_out_of_sight_and_comes_back_nearer() {
        // In sight (1000 to 1800), and just out of it: drawn.
        assert!(!out_of_sight(at(1200., 100.), PANE, false));
        assert!(!out_of_sight(at(1900., 100.), PANE, false));
        // Below: further than 1.5 panes under its bottom (1800 + 1200 = 3000) is left out.
        assert!(!out_of_sight(at(2900., 100.), PANE, false));
        assert!(out_of_sight(at(3001., 100.), PANE, false));
        // Above: its bottom further than 1.5 panes over the top (1000 - 1200 = -200).
        assert!(out_of_sight(at(-400., 150.), PANE, false));
        assert!(!out_of_sight(at(-400., 250.), PANE, false));
        // Left out, it comes back only within one pane (1800 + 800 = 2600 below), so one
        // between the two stays as it was.
        assert!(out_of_sight(at(2900., 100.), PANE, true));
        assert!(!out_of_sight(at(2500., 100.), PANE, true));
        // A pane not laid out yet leaves nothing out.
        let none = Sight {
            top: 0.,
            height: 0.,
        };
        assert!(!out_of_sight(at(9000., 10.), none, false));
    }

    #[test]
    fn an_open_message_stands_as_its_height_only_once_known_far_and_allowed() {
        let message = Part::Message(3);
        begin(1, Some(PANE));
        // Not known yet: drawn.
        assert_eq!(message_out(message, true), None);
        assert!(!note(message, at(5000., 420.), PANE));
        // Known far: its height stands in.
        assert_eq!(message_out(message, true), Some(420.));
        assert!(was_out(message));
        // Not while something moves or is being picked.
        assert_eq!(message_out(message, false), None);
        assert_eq!(message_out(message, true), Some(420.));
        // Scrolled near: noting it asks for the frame again, and it is drawn.
        let near = Sight {
            top: 4000.,
            height: 800.,
        };
        assert!(note(message, at(5000., 420.), near));
        begin(1, Some(near));
        assert_eq!(message_out(message, true), None);
        assert!(!note(message, at(5000., 420.), near));
        // Another layout (a wider column, another thread) forgets where it was.
        begin(2, Some(PANE));
        assert_eq!(message_out(message, true), None);
    }

    #[test]
    fn a_picture_never_drawn_waits_until_known_near_and_one_drawn_does_not() {
        let src = "https://example.com/never-drawn.png";
        let picture = Part::Picture(7);
        begin(10, Some(PANE));
        // Before the pane is laid out, everything is drawn.
        begin(10, None);
        assert!(!picture_waits(picture, src));
        begin(10, Some(PANE));
        // Where it is not known, and never decoded: it waits a frame.
        assert!(picture_waits(picture, src));
        // Noted in sight: drawn at the next frame.
        assert!(note(picture, at(1100., 200.), PANE));
        assert!(!picture_waits(picture, src));
        picture_drawn(src);
        // Somewhere else not known yet (another layout), it is drawn at once: decoded.
        begin(11, Some(PANE));
        assert!(!picture_waits(picture, src));
        // Far out of sight it stands as its box, drawn or not.
        assert!(!note(picture, at(9000., 200.), PANE));
        assert!(picture_waits(picture, src));
    }
}
