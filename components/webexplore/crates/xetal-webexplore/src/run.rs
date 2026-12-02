//! The run: the text's tree kept while it is good
//! (`xetal_explore_tree::Kept`), within the explorer's budget, and the
//! pause after the last key before the text is run again.

pub(crate) use xetal_explore_tree::Kept as Shown;
use xetal_explore_tree::{BUDGET, Kept};

pub(crate) const PAUSE_MS: i32 = 300;

/// The first run, shown whether it fails or not.
pub(crate) fn first(name: &str, src: &str) -> Shown {
    Kept::first(name, src, BUDGET)
}

/// The run of `src` after `prev`.
pub(crate) fn next(prev: &Shown, name: &str, src: &str) -> Shown {
    prev.next(name, src, BUDGET)
}
