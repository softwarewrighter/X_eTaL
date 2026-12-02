//! The run: the tree of a text, kept while it is good; a text that
//! fails keeps the last good tree beside its error.

use std::rc::Rc;

use xetal_explore_tree::Tree;

/// The steps one run may take, and the pause after the last key before
/// the text is run again.
pub(crate) const BUDGET: usize = 200_000;
pub(crate) const PAUSE_MS: i32 = 300;

/// What the page shows: the last good tree and its text, the latest
/// run's error when it failed, and whether the tree is an earlier
/// run's (the first run is shown even when it fails).
#[derive(Clone)]
pub(crate) struct Shown {
    pub src: String,
    pub tree: Rc<Tree>,
    pub error: Option<String>,
    pub earlier: bool,
}

/// The first run, shown whether it fails or not.
pub(crate) fn first(name: &str, src: &str) -> Shown {
    let tree = xetal_explore_tree::tree(name, src, BUDGET);
    let error = failure(&tree);
    Shown {
        src: src.to_string(),
        tree: Rc::new(tree),
        error,
        earlier: false,
    }
}

/// The run of `src` after `prev`: its tree when it is good, else the
/// tree before it with this run's error.
pub(crate) fn next(prev: &Shown, name: &str, src: &str) -> Shown {
    let tree = xetal_explore_tree::tree(name, src, BUDGET);
    match failure(&tree) {
        None => Shown {
            src: src.to_string(),
            tree: Rc::new(tree),
            error: None,
            earlier: false,
        },
        Some(e) => Shown {
            error: Some(e),
            earlier: true,
            ..prev.clone()
        },
    }
}

/// Why a run is not good: its error, or no tree at all.
fn failure(tree: &Tree) -> Option<String> {
    match (&tree.run.error, tree.roots.is_empty()) {
        (Some(e), _) => Some(e.to_string()),
        (None, true) => Some("nothing to explore".to_string()),
        (None, false) => None,
    }
}
