//! Vectors kept without their items until an operation needs them: an
//! arithmetic progression kept as its start, step and count (step 202,
//! D211), what `r_ange` and `o_ffsets` give; and a window on a stored
//! vector (`View`, step 265), what `d_rop` and `t_ake` give.

mod progression;
mod stride;
mod window;

pub use progression::Progression;
pub use window::View;
