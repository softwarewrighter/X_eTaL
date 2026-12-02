//! `xetal explore FILE` (Saga 45, step explore-tui): the expression
//! explorer in the terminal, on the editor's panes. The text is typed
//! as written beside its rendering and run again when typing pauses,
//! within a step budget (the last good run kept beside an error). The
//! expression at the cursor is in focus: its text, type, value and
//! runs; Tab moves to the values (a list, or the tree with Ctrl-T),
//! where a row puts its expression in focus and Enter goes to it. A
//! host-free state machine, as `xetal debug` is: keys in, a screen
//! drawn, so `--screen` dumps pin it.

mod draw;
mod keys;
mod lists;
mod screen;
mod session;

#[cfg(feature = "terminal")]
pub use screen::run;
pub use screen::screen;
pub use session::{Flow, Pane, Session};
