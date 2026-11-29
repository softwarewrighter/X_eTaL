//! The live demo's debugger page (Saga 43): the session `xetal debug`
//! runs in a terminal, here on the page itself (as the terminal page
//! runs the shell). Buttons and the debuggers' keys step over, in, out,
//! continue and back; a click in the margin sets a breakpoint; watches
//! are typed in a box; the array viewer draws the last watch (or the
//! first array among the variables) as a grid, slices or a block of
//! cubes, in SVG. Its stylesheet is `webdebug.css`.

mod act;
mod help;
mod page;
mod panes;
mod viewer;

pub use page::{DebugPage, Props, page_on};
