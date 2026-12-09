//! The complexity and idiom lints over Core: code that does something
//! simple in a complex way. `redundant-lambda`, a lambda that only
//! passes its arguments on to a named function (`'{ x -> n_eg x }` is
//! `'n_eg`) or returns its argument (`'{ x -> x }` is `'i_d`); and the
//! idiom group, off by default: `literal-cat`, `literal-power`,
//! `each-item-by-item`. Their catalog entries are in xetal-lint, which
//! runs them.

mod cat;
mod chain;
mod each;
mod idiom;
mod power;
mod redundant;

pub use idiom::idioms;
pub use redundant::redundant;
