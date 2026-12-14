//! Bytes in a store that keeps text, and parts of a file (T12).

use xetal_binary::{MARK, Part, from_text, to_text};

#[test]
fn utf8_stays_text() {
    assert_eq!(to_text(b"hello\n"), "hello\n");
    assert_eq!(from_text("hello\n".into()), b"hello\n");
}

#[test]
fn other_bytes_round_trip_as_hex() {
    let all: Vec<u8> = (0..=255).collect();
    let kept = to_text(&all);
    assert!(kept.starts_with(MARK));
    assert_eq!(from_text(kept), all);
}

#[test]
fn a_text_that_starts_with_the_mark_round_trips() {
    let text = format!("{MARK}00");
    let kept = to_text(text.as_bytes());
    assert_ne!(kept, text);
    assert_eq!(from_text(kept), text.as_bytes());
}

#[test]
fn parts_clip_to_the_end() {
    let whole: Vec<u8> = (0..16).collect();
    assert_eq!(Part::cut(whole.clone(), Some((4, 3))).bytes, vec![4, 5, 6]);
    let past = Part::cut(whole.clone(), Some((12, 8)));
    assert_eq!((past.bytes.len(), past.size), (4, 16));
    assert!(Part::cut(whole.clone(), Some((20, 1))).bytes.is_empty());
    assert_eq!(Part::cut(whole, None).bytes.len(), 16);
}
