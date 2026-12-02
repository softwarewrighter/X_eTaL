//! What the tree is: each statement of a program as a tree of nodes,
//! each node with its shape, its label (as written and as drawn) and
//! the value it had in one run.

use xetal_explore::{Exploration, Node};

/// What a node is, which decides how it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A value written in place: a number, a strand, a string, a name.
    Value,
    /// A function applied to one argument (its child).
    Monadic,
    /// A function applied between two arguments (its children).
    Dyadic,
    /// A three-element train `[F G H]`: G above F and H (TR1).
    Fork,
    /// A fork whose left element is `i_d`, `[i_d F G]` (B9).
    Hook,
    /// A two-element train `[F G]`: F above G (TR2).
    Atop,
    /// A function written as a value or a train element: a name, a
    /// symbol, a derived function such as `'+ r_/`.
    Function,
    /// A lambda; its children are its body's statements.
    Lambda,
    /// A binding `name := value`; its child is the value.
    Bind,
    /// A guard `cond ? result`; its children are the two.
    Guard,
    /// A tuple `(a, b, ...)`; its children are the parts.
    Tuple,
}

/// One node of the tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeNode {
    pub shape: Shape,
    /// The label as written (ASCII) and as drawn (decorated): the
    /// function of an application, a train's middle element, a value.
    pub label: String,
    pub drawn: String,
    /// Where the whole subexpression is written: byte offsets.
    pub start: usize,
    pub end: usize,
    /// Its first value, as the explorer found it, and how many times
    /// it was evaluated (none when it never ran).
    pub value: Option<String>,
    pub runs: usize,
    /// Its type before the program runs, as the checker infers it.
    pub static_type: Option<String>,
    pub children: Vec<TreeNode>,
}

/// A program explored: a tree per statement, and the run itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Tree {
    pub roots: Vec<TreeNode>,
    pub run: Exploration,
}

impl TreeNode {
    /// A node of `shape` labeled with `src[label]`, spanning `span`.
    pub(crate) fn new(
        shape: Shape,
        src: &str,
        label: (usize, usize),
        span: (usize, usize),
    ) -> Self {
        let written = src.get(label.0..label.1).unwrap_or("").trim().to_string();
        TreeNode {
            shape,
            drawn: drawn(&written),
            label: written,
            start: span.0,
            end: span.1,
            value: None,
            runs: 0,
            static_type: None,
            children: Vec::new(),
        }
    }

    /// The value, runs and static type of the explorer's first node
    /// written at `at` (an application before the function it applies).
    pub(crate) fn valued(mut self, nodes: &[Node], at: (usize, usize)) -> Self {
        if let Some(n) = nodes.iter().find(|n| (n.start, n.end) == at) {
            self.value = n.value.clone();
            self.runs = n.runs;
            self.static_type = n.static_type.clone();
        }
        self
    }
}

/// `text` as rendered, or as written when it is not whole tokens.
fn drawn(text: &str) -> String {
    xetal_render::decorate(text).unwrap_or_else(|_| text.to_string())
}
