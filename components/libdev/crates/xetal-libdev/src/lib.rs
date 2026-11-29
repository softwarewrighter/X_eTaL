//! The live demo's library development view (Saga 47): a library, of
//! macros (`Name.xtlm`) or functions (`Name.xtl`), and a program using
//! it, each as typed on the left and rendered on the right, with the
//! program's types (or after a run its output) below; five panes in two
//! splits the dividers move (xetal-layout). Its stylesheet is
//! `libdev.css`; the page's `.pane` styles frame the panes.

mod drafts;
mod kind;
mod library;
mod page;
mod panes;
mod start;

pub use drafts::Drafts;
pub use kind::Kind;
pub use library::Library;
pub use page::{LibDevPage, Props, page_on};
