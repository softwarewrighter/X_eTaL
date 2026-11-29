//! Built-ins that assemble a new array from parts: `a_mend` (A8), cells
//! replaced at positions, `m_ix` (A9), boxes made one array, and
//! `e_nlist` (B23), boxes' items joined into one vector.

mod amend;
mod enlist;
mod mix;

pub use amend::amend;
pub use enlist::enlist;
pub use mix::mix;
