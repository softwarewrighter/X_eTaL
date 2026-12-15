//! The live demo's keys (Run, Zoom, Escape), its panes and their focus,
//! and the pages shown in place of the editor (the terminal page, the
//! debugger, Explore mode, the library development view). The editor
//! itself is xetal-web.

mod focus;
mod keys;
mod pages;

pub use focus::{Pane, toggles};
pub use keys::{Action, action, keys};
pub use pages::{Pages, other_page, use_pages, wants_terminal};
