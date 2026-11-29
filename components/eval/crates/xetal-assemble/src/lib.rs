//! Built-ins that assemble a new array from parts: `a_mend` (A8), cells
//! replaced at positions, `m_ix` (A9), boxes made one array,
//! `e_nlist` (B23), boxes' items joined into one vector, and `g_lyphs`
//! (ST8), a text's glyphs, one box each.

mod amend;
mod calls;
mod enlist;
mod glyphs;
mod mix;

pub use amend::amend;
pub use calls::call;
pub use enlist::enlist;
pub use glyphs::glyphs;
pub use mix::mix;
