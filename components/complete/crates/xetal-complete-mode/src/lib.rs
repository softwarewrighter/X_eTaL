//! How completion behaves in a host (docs/completion-design.md section
//! 3): the mode (`auto`, `tab`, `off`) and the pauses, read from the
//! settings file, and the list's keys as a small state machine the REPL,
//! `xetal edit` and the live demo share, so the keys are the same in
//! each.

mod menu;
mod mode;
mod settings;
mod typing;

pub use menu::{Act, Menu, Press};
pub use mode::{Host, Mode};
pub use settings::Settings;
