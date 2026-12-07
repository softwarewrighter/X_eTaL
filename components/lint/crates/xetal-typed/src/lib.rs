//! The typed lints: passes that run only when the program type-checks
//! (docs/lint.md). `int-condition` needs what inference gives;
//! `missing-left` and `operand-on-right` read Core, and runs here so a program with a type
//! error, which the checker reports, gets no second finding. Apart from
//! xetal-lint, which must not depend on the checker (the checker
//! depends on Core); their catalog entries are there all the same.

mod guard;
mod left;
mod operands;
mod order;

pub use guard::typed;
