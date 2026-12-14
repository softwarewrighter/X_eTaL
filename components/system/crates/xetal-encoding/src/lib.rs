//! Text files in an encoding (ST7, D221). A program's text is code
//! points, never bytes; an encoding is met only here, at the edge:
//! `[]N_GET` and `[]N_PUT` read and write UTF-8, and `[]N_GETE` and
//! `[]N_PUTE` take the file and an encoding as a pair, UTF-8 or
//! Latin-1. Reading UTF-8 strips a byte-order mark; line endings are
//! kept; a character the encoding cannot hold is an error on writing,
//! never a substitution. Files of bytes (T12) are read and written as
//! Byte arrays, never decoded: `[]B_GET`, `[]B_GETR`, `[]B_SIZE` and
//! `[]B_PUT` (module `bytes`).

mod bytes;
mod codec;
mod files;

pub use codec::{Encoding, decode, encode};

use xetal_base::{Diagnostic, Span};
use xetal_value::Value;

/// Call the file built-in `name`, if it is one of these.
pub fn call<'a>(
    name: &str,
    args: &[Value<'a>],
    span: Span,
) -> Option<Result<Value<'a>, Diagnostic>> {
    let result = match (name, args) {
        ("[]N_GET", [path]) => files::get(path, None),
        ("[]N_PUT", [t, path]) => files::put(t, path, None),
        ("[]N_GETE", [pair]) => files::get(pair, Some("[]N_GETE")),
        ("[]N_PUTE", [t, pair]) => files::put(t, pair, Some("[]N_PUTE")),
        ("[]B_GET", [path]) => bytes::get(path),
        ("[]B_GETR", [triple]) => bytes::range(triple),
        ("[]B_SIZE", [path]) => bytes::size(path),
        ("[]B_PUT", [b, path]) => bytes::put(b, path),
        _ => return None,
    };
    Some(result.map_err(|d| d.with_span(span)))
}
