//! The lints for globals over Core (M6: functions use locals; a
//! function changes a global only through a prefixed name, `h:n!` or a
//! library's `l:n!`): `global-assigned-in-function`, `global-mutable`
//! and `shadowed-global`. Their catalog entries are in xetal-lint,
//! which runs them.

mod assigned;
mod style;

pub use assigned::assigned;
pub use style::style;
