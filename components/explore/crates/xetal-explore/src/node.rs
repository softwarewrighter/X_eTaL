//! What the explorer finds: each node, and the run as a whole.

use xetal_base::Diagnostic;

/// One subexpression written in the program's own file.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Its text, and where it is: byte offsets in the file as written.
    pub text: String,
    pub start: usize,
    pub end: usize,
    /// The nearest enclosing node written in the file, by its index.
    pub parent: Option<usize>,
    /// How many times it was evaluated (a function's body once a call).
    pub runs: usize,
    /// Its first value, as a debugger summarizes one (the type, the
    /// shape and the first items), and that value's type and shape:
    /// the value's own, at run time, not the checker's static type.
    pub value: Option<String>,
    pub type_name: Option<String>,
    pub shape: Option<Vec<usize>>,
    /// Its type before the program runs, as the checker infers it
    /// (`Num a => a` where it stays polymorphic).
    pub static_type: Option<String>,
}

/// One run explored: the nodes in the order they are written within
/// each statement, what the program printed, and how the run ended.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Exploration {
    pub nodes: Vec<Node>,
    pub output: String,
    /// The error that stopped it: loading, checking or running.
    pub error: Option<Diagnostic>,
    /// Whether it ran to its end within the budget.
    pub complete: bool,
    /// The transitions it took.
    pub steps: usize,
}
