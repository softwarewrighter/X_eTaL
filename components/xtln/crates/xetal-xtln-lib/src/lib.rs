//! `d_ata<` (XN10, XN11): a `.xtln` file as a library. The file is read
//! by the reader (XN3), which runs nothing, and each entry is written
//! back by the canonical writer as an export, `l:db := ...`, so the
//! values enter the program as values, never as the file's own text.
//! Each field of an object is an export too, a leaf named in camel case
//! (`l:dbHost`), and the fields of every object are kept for `f_ield<`.

mod field;
mod leaves;
mod library;
mod names;

pub use field::{Objects, field};
pub use library::{DataLib, Field, library};
