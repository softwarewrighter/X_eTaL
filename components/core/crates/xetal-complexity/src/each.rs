//! `each-item-by-item`: `e_ach` with a function that already works item
//! by item (`'n_eg e_ach v`, `a '+ e_ach b`, `'{ _r * 2 } e_ach v`) is
//! that function on the arrays (`n_eg v`, `a + b`, `v * 2`): the same
//! items, the same extension of a single value, the same errors.

use xetal_base::Diagnostic;
use xetal_catalog::find;
use xetal_ir::{Expr, Kind, Param};

/// The finding for `e` if it is such an `e_ach`.
pub(crate) fn each_item(e: &Expr) -> Option<Diagnostic> {
    let (g, arity) = match &e.kind {
        Kind::App(f, _) => (operand(f)?, 1),
        Kind::App2 { f, .. } => (operand(f)?, 2),
        _ => return None,
    };
    let message = match &g.kind {
        Kind::Prim(name) if scalar(name, arity) => {
            format!(
                "`{name}` works item by item already: drop e_ach and apply `{name}` to the array"
            )
        }
        Kind::Lam {
            param: Param::Name(x),
            lazy: false,
            body,
        } if arity == 1 && item_wise(body, x) => {
            "this lambda works item by item already: drop e_ach and apply its body to the array"
                .to_string()
        }
        _ => return None,
    };
    Some(Diagnostic::warning("each-item-by-item", message).with_span(e.span))
}

/// The function given to `e_ach` in `f`, if `f` is `'g e_ach`.
fn operand(f: &Expr) -> Option<&Expr> {
    let Kind::App(each, g) = &f.kind else {
        return None;
    };
    matches!(&each.kind, Kind::Prim(n) if n == "e_ach").then_some(&**g)
}

/// A built-in that works item by item (its shape rule is `scalar`).
fn scalar(name: &str, arity: usize) -> bool {
    find(name).is_some_and(|b| b.shape == "scalar" && b.arity == arity)
}

/// A body built only of the parameter `x`, single number literals and
/// item-by-item built-ins, that reads `x`: its result has x's shape.
fn item_wise(body: &Expr, x: &str) -> bool {
    built(body, x) && reads(body, x)
}

fn built(e: &Expr, x: &str) -> bool {
    match &e.kind {
        Kind::Var(v) => v == x,
        Kind::Lit(_) => true,
        Kind::App(f, a) => matches!(&f.kind, Kind::Prim(n) if scalar(n, 1)) && built(a, x),
        Kind::App2 { f, left, right } => {
            matches!(&f.kind, Kind::Prim(n) if scalar(n, 2)) && built(left, x) && built(right, x)
        }
        _ => false,
    }
}

fn reads(e: &Expr, x: &str) -> bool {
    matches!(&e.kind, Kind::Var(v) if v == x) || e.children().into_iter().any(|c| reads(c, x))
}
