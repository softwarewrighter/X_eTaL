//! The `.xtln` reader (docs/xtln.md): a file of `name := value`
//! entries read into values, accepting only the value forms of XN6.
//! There is no X_eTaL parser or evaluator behind it, so nothing in a
//! file runs (XN3): a function, a lambda, a quad, a macro or any other
//! name is an error naming its place. Numbers and strings are read by
//! X_eTaL's own lexer, so they mean exactly what they mean in `.xtl`
//! (XN1). The reader keeps within [`Limits`] (XN14).

mod cursor;
mod doc;
mod entries;
mod refuse;
mod strand;
mod value;

pub use refuse::{Limits, ReadError};
pub use xetal_xtln_data::{Array, Atom, Data, Document, Entry, Ty, WriteError, form, write};

/// The file `src` read within the default limits.
pub fn read(src: &str) -> Result<Document, ReadError> {
    read_with(src, &Limits::default())
}

/// A text holding one value, no entry name (`[]X_READ`, X26), read
/// within the default limits.
pub fn read_value(src: &str) -> Result<Data, ReadError> {
    entries::bare(src, &Limits::default())
}

/// The file `src` read within `limits`.
pub fn read_with(src: &str, limits: &Limits) -> Result<Document, ReadError> {
    entries::document(src, limits)
}
