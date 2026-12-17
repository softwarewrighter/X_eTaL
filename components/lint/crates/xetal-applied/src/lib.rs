//! `needless-apply`, over the program's file as written: Core is the
//! same for `(r_ev)_ x` and `r_ev x`, so only the tokens tell them
//! apart. Kept apart from `xetal-lint` (Core passes); see docs/lint.md.

mod needless;

pub use needless::needless;
