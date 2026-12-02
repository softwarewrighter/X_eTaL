//! The expression explorer's core (Saga 45, step explore-core): a
//! program's subexpressions, each with where it is written, its parent
//! and the value it had, from one run of the steppable evaluator within
//! a step budget, so a long loop cannot hang it. Data only: the tree
//! view, the live demo's Explore mode and `xetal explore` draw it.

mod node;
mod run;
mod tree;

pub use node::{Exploration, Node};
pub use run::explore;
