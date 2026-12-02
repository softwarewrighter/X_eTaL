//! The tree built from the surface syntax, where trains still have
//! their shape (Core has desugared them, TR3), each node given the
//! value the explorer found where it is written.

use xetal_base::Span;
use xetal_explore::Node;
use xetal_syntax::{Expr, ExprKind, Fun, FunKind, Stmt};

use crate::funs::{compound, fun};
use crate::model::{Shape, TreeNode};

/// The source and the explorer's nodes, which every builder reads.
#[derive(Clone, Copy)]
pub(crate) struct Cx<'a> {
    pub src: &'a str,
    pub nodes: &'a [Node],
}

pub(crate) fn at(s: Span) -> (usize, usize) {
    (s.start, s.end)
}

/// A tree per statement.
pub(crate) fn statements(stmts: &[Stmt], cx: Cx) -> Vec<TreeNode> {
    stmts.iter().map(|s| stmt(s, cx)).collect()
}

/// A binding is its name above its value; a guard, `?` above both.
fn stmt(s: &Stmt, cx: Cx) -> TreeNode {
    match s {
        Stmt::Expr(e) => expr(e, cx),
        Stmt::Bind { value, span, .. } => {
            let child = expr(value, cx);
            let mut node = TreeNode::new(
                Shape::Bind,
                cx.src,
                (span.start, value.span.start),
                at(*span),
            );
            (node.value, node.runs) = (child.value.clone(), child.runs);
            node.static_type = child.static_type.clone();
            node.children.push(child);
            node
        }
        Stmt::Guard { cond, result, span } => {
            let label = (cond.span.end, result.span.start);
            let mut node = TreeNode::new(Shape::Guard, cx.src, label, at(*span));
            node.children = vec![expr(cond, cx), expr(result, cx)];
            node.valued(cx.nodes, at(*span))
        }
    }
}

/// An expression: an application is its function above its
/// arguments; a function standing alone is its own tree.
fn expr(e: &Expr, cx: Cx) -> TreeNode {
    match &e.kind {
        ExprKind::Monadic { f, arg } => applied(e, f, &[arg], cx),
        ExprKind::Dyadic { left, f, right } => applied(e, f, &[left, right], cx),
        ExprKind::Fn(f) => fun(f, cx),
        ExprKind::Quote(f) if matches!(f.kind, FunKind::Train(_) | FunKind::Lambda(_)) => {
            fun(f, cx)
        }
        ExprKind::Quote(_) => TreeNode::new(Shape::Function, cx.src, at(e.span), at(e.span))
            .valued(cx.nodes, at(e.span)),
        ExprKind::Tuple(parts) => {
            let mut node = TreeNode::new(Shape::Tuple, cx.src, (0, 0), at(e.span));
            (node.label, node.drawn) = ("( , )".into(), "( , )".into());
            node.children = parts.iter().map(|p| expr(p, cx)).collect();
            node.valued(cx.nodes, at(e.span))
        }
        _ => {
            TreeNode::new(Shape::Value, cx.src, at(e.span), at(e.span)).valued(cx.nodes, at(e.span))
        }
    }
}

/// `f` applied to `args`: labeled by the function as written; a train
/// or a lambda in it also has its own tree, as the first child.
fn applied(e: &Expr, f: &Fun, args: &[&Expr], cx: Cx) -> TreeNode {
    let shape = if args.len() == 1 {
        Shape::Monadic
    } else {
        Shape::Dyadic
    };
    let mut node = TreeNode::new(shape, cx.src, at(f.span), at(e.span));
    if let Some(inner) = compound(f) {
        node.children.push(fun(inner, cx));
    }
    node.children.extend(args.iter().map(|a| expr(a, cx)));
    node.valued(cx.nodes, at(e.span))
}
