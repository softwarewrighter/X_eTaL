//! `xetal debug FILE` (Saga 43, docs/debugging.md): the terminal
//! debugger. The source as written, decorated or as its macros
//! expanded it, the stop and the breakpoints in its margin; the call
//! stack, the variables, the watches and the breakpoints beside it; the
//! program's output, or the array viewer, below. A host-free state
//! machine over the debugger's core, as `xetal edit` is over its
//! buffer: keys in, a screen drawn, so `--screen` dumps pin it.

mod draw;
mod io;
mod keys;
mod screen;
mod session;
mod source;

#[cfg(feature = "terminal")]
pub use screen::run;
pub use screen::screen;
pub use session::{Flow, Session, Shown, Tab};
