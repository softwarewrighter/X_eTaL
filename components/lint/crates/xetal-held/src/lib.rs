//! `mutable-holds-function`, over Core: a `!` variable given a function
//! made in the scope that holds the variable (D264). Its catalog entry
//! is in xetal-lint; see docs/lint.md.

mod held;

pub use held::held;
