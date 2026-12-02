//! A session: the text being typed, the last good run kept beside an
//! error, and the expression in focus.

use xetal_buffer::Buffer;
use xetal_explore_tree::{BUDGET, Kept, TreeNode, innermost, nodes};

/// Whether the session goes on after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Go,
    Quit,
}

/// Where the keys go: the text, or the values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Text,
    Values,
}

/// An expression being explored in the terminal.
pub struct Session {
    pub name: String,
    pub buffer: Buffer,
    /// The last good run, and the latest one's error.
    pub kept: Kept,
    /// Edited since the last run: run again when typing pauses.
    pub stale: bool,
    pub pane: Pane,
    /// The row chosen among the values (a node, in order).
    pub row: usize,
    /// The values drawn as the tree rather than a list.
    pub tree: bool,
}

impl Session {
    /// The program in `file`, run once.
    pub fn open(file: &str) -> Result<Session, String> {
        let text = std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
        Ok(Session::new(file, text.trim_end_matches('\n')))
    }

    /// `text`, named `name`, run once, the cursor at its start.
    pub fn new(name: &str, text: &str) -> Session {
        Session {
            name: name.to_string(),
            buffer: Buffer::new(text),
            kept: Kept::first(name, text, BUDGET),
            stale: false,
            pane: Pane::Text,
            row: 0,
            tree: false,
        }
    }

    /// The pause after typing: the text run again if it changed.
    pub fn settle(&mut self) {
        if self.stale {
            self.kept = self.kept.next(&self.name, &self.buffer.text(), BUDGET);
            self.stale = false;
        }
        self.row = self.row.min(self.rows().saturating_sub(1));
    }

    /// Whether the text is the one the kept tree ran from, so a place
    /// in it is a place in the tree.
    pub fn live(&self) -> bool {
        self.buffer.text() == self.kept.src
    }

    /// The values' rows: every node, in order.
    pub fn rows(&self) -> usize {
        nodes(&self.kept.tree).len()
    }

    /// The expression in focus: the chosen row among the values; in the
    /// text, the smallest at the cursor or just before it.
    pub fn focus(&self) -> Option<&TreeNode> {
        let tree = &self.kept.tree;
        match self.pane {
            Pane::Values => nodes(tree).get(self.row).map(|(_, n)| *n),
            Pane::Text if self.live() => {
                let at = self.buffer.offset();
                innermost(tree, at).or_else(|| innermost(tree, at.checked_sub(1)?))
            }
            Pane::Text => None,
        }
    }

    /// The row of the expression in focus.
    pub fn focus_row(&self) -> Option<usize> {
        let f = self.focus()?;
        nodes(&self.kept.tree)
            .iter()
            .position(|(_, n)| std::ptr::eq(*n, f))
    }
}
