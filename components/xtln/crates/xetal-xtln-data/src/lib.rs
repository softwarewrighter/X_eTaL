//! The values a `.xtln` file holds (docs/xtln.md): scalars, arrays and
//! tuples, as X_eTaL has them (XN2), with each entry's doc comment;
//! and the canonical writer (XN5), whose text the reader gives back as
//! the same values and `xetal run` evaluates to them (XN1).

mod boxes;
mod data;
mod form;
mod ty;
mod vector;
mod write;

pub use data::{Array, Atom, Data, Document, Entry};
pub use form::{form, hidden};
pub use ty::Ty;
pub use write::{WriteError, write};
