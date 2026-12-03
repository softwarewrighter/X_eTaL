//! Types of the built-in functions: each catalog signature
//! (`xetal-catalog`) read into a fresh type.

mod example;
mod lookup;
mod sig;

pub use example::{XTLN_IO, data_text, xtln_value};
pub use lookup::{TYPED_IDENTITY, prim_type};
pub use sig::read;
