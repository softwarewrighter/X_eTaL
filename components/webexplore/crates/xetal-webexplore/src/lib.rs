//! The live demo's Explore mode (Saga 45, step explore-web): an
//! expression typed in ASCII and shown rendered, run again about 300 ms
//! after typing stops, within a step budget (the last good result is
//! kept beside an error). Every subexpression has the value it had:
//! hover over or select a part of the rendered text to see its value,
//! select a value to mark its expression; the values are a list or the
//! tree (`xetal-explore-tree`). Its stylesheet is `explore.css`.

mod help;
mod page;
mod run;
mod side;
mod source;

pub use page::{ExplorePage, Props, page_on};
