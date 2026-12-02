//! The live demo's debugger page (Saga 43): the session `xetal debug`
//! runs in a terminal, here on the page itself (as the terminal page
//! runs the shell), on the editor's file or code typed, pasted or
//! uploaded (Source), its source rendered (decorated and colored, as the
//! editor draws it) or as written. Buttons and the debuggers' keys step over, in, out,
//! continue and back (each button shows its key), Restart starts it
//! again and the output can be cleared; a click in the margin sets a breakpoint; watches
//! are typed in a box; the array viewer draws the last watch (or the
//! first array among the variables) as a grid, slices or a block of
//! cubes, in SVG. The panes are sized by the editor's dividers
//! (xetal-layout); the stop and the output are kept in view. Its
//! stylesheet is `webdebug.css`.

mod act;
mod code;
mod dialogs;
mod page;
mod panes;
mod viewer;

pub use page::{DebugPage, Props, page_on};
