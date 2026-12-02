//! Finding nodes: the innermost one written over a place in the text,
//! the one written exactly over a span, and every node in order. What
//! a page or a terminal points at becomes a node through these.

use crate::model::{Tree, TreeNode};

/// The innermost node whose text covers byte `at`: the deepest one
/// whose span holds it (a node's children lie within it).
pub fn innermost(tree: &Tree, at: usize) -> Option<&TreeNode> {
    let mut found = tree.roots.iter().find(|n| holds(n, at))?;
    while let Some(child) = found.children.iter().find(|c| holds(c, at)) {
        found = child;
    }
    Some(found)
}

/// The node written exactly over `start..end`, the outermost if
/// several are (an application and its train share no span, but a
/// binding and its value can).
pub fn at_span(tree: &Tree, (start, end): (usize, usize)) -> Option<&TreeNode> {
    nodes(tree)
        .into_iter()
        .map(|(_, n)| n)
        .find(|n| (n.start, n.end) == (start, end))
}

/// Every node, each statement's in turn, a parent before its children,
/// with its depth (a statement's root at 0).
pub fn nodes(tree: &Tree) -> Vec<(usize, &TreeNode)> {
    let mut out = Vec::new();
    let mut stack: Vec<(usize, &TreeNode)> = tree.roots.iter().rev().map(|n| (0, n)).collect();
    while let Some((depth, node)) = stack.pop() {
        out.push((depth, node));
        stack.extend(node.children.iter().rev().map(|c| (depth + 1, c)));
    }
    out
}

fn holds(node: &TreeNode, at: usize) -> bool {
    node.start <= at && at < node.end
}
