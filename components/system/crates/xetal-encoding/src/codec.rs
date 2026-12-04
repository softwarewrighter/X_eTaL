//! The encodings: their names, and text to and from bytes.

use xetal_base::Diagnostic;

/// An encoding a text file may be read or written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    /// Each byte is the code point of the same number (0 to 255).
    Latin1,
}

/// The UTF-8 byte-order mark, stripped where a file starts with it.
const MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

impl Encoding {
    /// The encoding called `name`, or an error naming those there are.
    pub fn named(name: &str) -> Result<Encoding, Diagnostic> {
        match name {
            "utf-8" => Ok(Encoding::Utf8),
            "latin-1" => Ok(Encoding::Latin1),
            other => Err(Diagnostic::new(
                "bad-encoding",
                format!("no encoding {other:?}: utf-8 or latin-1"),
            )),
        }
    }
}

/// The text the bytes of `file` hold in `encoding`.
pub fn decode(bytes: &[u8], encoding: Encoding, file: &str) -> Result<String, Diagnostic> {
    match encoding {
        Encoding::Latin1 => Ok(bytes.iter().map(|b| char::from(*b)).collect()),
        Encoding::Utf8 => {
            let bytes = bytes.strip_prefix(MARK).unwrap_or(bytes);
            String::from_utf8(bytes.to_vec()).map_err(|e| {
                let at = e.utf8_error().valid_up_to();
                Diagnostic::new(
                    "bad-text",
                    format!(
                        "{file} is not UTF-8 (byte {} is {:#04X}): to read it as Latin-1, []N_GETE (file, \"latin-1\")",
                        at + 1,
                        bytes[at]
                    ),
                )
            })
        }
    }
}

/// The bytes of `text` in `encoding`, or an error naming the first
/// character it cannot hold.
pub fn encode(text: &str, encoding: Encoding) -> Result<Vec<u8>, Diagnostic> {
    match encoding {
        Encoding::Utf8 => Ok(text.as_bytes().to_vec()),
        Encoding::Latin1 => text
            .chars()
            .enumerate()
            .map(|(i, c)| {
                u8::try_from(u32::from(c)).map_err(|_| {
                    Diagnostic::new(
                        "unencodable",
                        format!(
                            "latin-1 cannot hold U+{:04X}, character {} of the text",
                            u32::from(c),
                            i + 1
                        ),
                    )
                })
            })
            .collect(),
    }
}
