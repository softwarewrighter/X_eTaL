//! Files of bytes in any store (T12). A `Part` is a range of a file's
//! bytes with the file's length, as `[]B_GETR` and `[]B_SIZE` need. A
//! store that keeps text (the browser's local storage, the live demo's
//! worker, memory) holds bytes that are not UTF-8 as marked hex
//! (`to_text`, `from_text`), so a file of bytes round-trips there as on
//! the disk, and bytes that are UTF-8 stay plain text, readable by
//! `[]N_GET`.

/// What starts the text a store keeps for bytes that are not UTF-8,
/// followed by two hex digits a byte. U+FFFF is a noncharacter, never
/// in interchanged text; a text that starts with the mark is marked
/// too, so reading back is never ambiguous.
pub const MARK: &str = "\u{FFFF}bytes:";

/// A range of a file's bytes, clipped to its end, and the file's length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub bytes: Vec<u8>,
    pub size: u64,
}

impl Part {
    /// The range `part` (offset, length) of the file `whole`, or all of
    /// it when there is none.
    pub fn cut(whole: Vec<u8>, part: Option<(u64, u64)>) -> Part {
        let size = whole.len() as u64;
        let bytes = match part {
            None => whole,
            Some((at, len)) => {
                let from = at.min(size) as usize;
                let to = at.saturating_add(len).min(size) as usize;
                whole[from..to].to_vec()
            }
        };
        Part { bytes, size }
    }
}

/// The text a store that keeps text holds for `bytes`.
pub fn to_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) if !text.starts_with(MARK) => text.to_string(),
        _ => {
            let digits: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            format!("{MARK}{digits}")
        }
    }
}

/// The bytes a store's `text` holds: its UTF-8, or the marked hex.
pub fn from_text(text: String) -> Vec<u8> {
    let Some(digits) = text.strip_prefix(MARK) else {
        return text.into_bytes();
    };
    let pairs: Option<Vec<u8>> = (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok())
        .collect();
    pairs.unwrap_or_else(|| text.into_bytes())
}
