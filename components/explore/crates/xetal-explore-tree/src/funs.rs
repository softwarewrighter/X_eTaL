//! A function's tree: a train by its shape (Core has desugared
//! trains, TR3, so the shape is read from the surface syntax), a
//! lambda above its body, anything else one node.

use xetal_syntax::{Fun, FunKind, Stmt};

use crate::build::{Cx, at, statements};
use crate::model::{Shape, TreeNode};

/// The train or lambda in `f` that has a tree of its own: `f` itself,
/// or the operand of a derived function (`'{ x -> x * 2 } e_ach`).
pub(crate) fn compound(f: &Fun) -> Option<&Fun> {
    let own = |g: &Fun| matches!(g.kind, FunKind::Train(_) | FunKind::Lambda(_));
    match &f.kind {
        FunKind::Operand { operand, .. } if own(operand) => Some(operand),
        _ => own(f).then_some(f),
    }
}

/// A function: a train by its shape, a lambda above its body, anything
/// else one node (a train element's value is its application's).
pub(crate) fn fun(f: &Fun, cx: Cx) -> TreeNode {
    match &f.kind {
        FunKind::Train(fs) => train(f, fs, cx),
        FunKind::Lambda(l) => {
            let first = l.body.first().map(|s| match s {
                Stmt::Expr(e) => e.span.start,
                Stmt::Bind { span, .. } | Stmt::Guard { span, .. } => span.start,
            });
            let label = (f.span.start, first.unwrap_or(f.span.end));
            let mut node = TreeNode::new(Shape::Lambda, cx.src, label, at(f.span));
            node.children = statements(&l.body, cx);
            node.valued(cx.nodes, at(f.span))
        }
        _ => TreeNode::new(Shape::Function, cx.src, at(f.span), at(f.span))
            .valued(cx.nodes, at(f.span)),
    }
}

/// `[F G]` is F above G (atop, TR2); `[F G H]` is G above F and H
/// (fork, TR1; a hook when F is `i_d`, B9). Each node's value is the
/// one its element gave when the train was applied. A train of any
/// other length (TR5's and TR6's, once they land) is one node.
fn train(f: &Fun, fs: &[Fun], cx: Cx) -> TreeNode {
    let whole = at(f.span);
    let (shape, top, below): (Shape, &Fun, Vec<&Fun>) = match fs {
        [a, b] => (Shape::Atop, a, vec![b]),
        [a, b, c] if cx.src.get(a.span.start..a.span.end) == Some("i_d") => {
            (Shape::Hook, b, vec![a, c])
        }
        [a, b, c] => (Shape::Fork, b, vec![a, c]),
        _ => return TreeNode::new(Shape::Function, cx.src, whole, whole).valued(cx.nodes, whole),
    };
    let mut node = TreeNode::new(shape, cx.src, at(top.span), whole);
    node.children = below.into_iter().map(|g| fun(g, cx)).collect();
    node.valued(cx.nodes, at(top.span))
}
