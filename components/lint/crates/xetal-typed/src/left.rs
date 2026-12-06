//! `missing-left`: a built-in that takes functions, given its operands
//! and only a right argument where its type expects a left one next.
//! `'f p_ower 1` makes 1 the count and gives a function; so do table
//! and inner with one side, and each with a two-argument function and
//! no left (docs/all-about-functions.md, section 10). Not reported
//! where the partial application is deliberate: applied at once, bound
//! to a name, or the operand of another built-in that takes functions.

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Item, Kind, Program};

use crate::operands::{Defs, arity, operands};

/// Every `missing-left` finding in `program`.
pub(crate) fn missing_left(program: &Program) -> Vec<Diagnostic> {
    let defs: Defs = program
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Def { name, value } => Some((name.as_str(), value)),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for item in &program.items {
        match item {
            Item::Def { value, .. } | Item::Let { value, .. } | Item::Set { value, .. } => {
                visit(value, true, &defs, &mut out)
            }
            Item::Eval(value) => visit(value, false, &defs, &mut out),
        }
    }
    out
}

/// Walk `e`; `kept` is true where its value is deliberately a function
/// (applied at once, bound to a name, an operand).
fn visit(e: &Expr, kept: bool, defs: &Defs, out: &mut Vec<Diagnostic>) {
    if let Some(message) = (!kept).then(|| trap(e, defs)).flatten() {
        out.push(Diagnostic::warning("missing-left", message).with_span(e.span));
    }
    match &e.kind {
        Kind::App(f, x) => {
            visit(f, true, defs, out);
            visit(x, is_operand_slot(f), defs, out);
        }
        Kind::App2 { f, left, right } => {
            visit(f, true, defs, out);
            visit(left, is_operand_slot(f), defs, out);
            visit(right, false, defs, out);
        }
        Kind::Let { value, body, .. } | Kind::Set { value, body, .. } => {
            visit(value, true, defs, out);
            visit(body, kept, defs, out);
        }
        Kind::If { cond, then, other } => {
            visit(cond, false, defs, out);
            visit(then, kept, defs, out);
            visit(other, kept, defs, out);
        }
        Kind::Axes { f, .. } => visit(f, true, defs, out),
        _ => e
            .children()
            .into_iter()
            .for_each(|c| visit(c, false, defs, out)),
    }
}

/// Whether the (first) argument `f` is applied to is a built-in's
/// operand: `(f) e_ach v` passes f as each's left, its operand all the
/// same.
fn is_operand_slot(f: &Expr) -> bool {
    matches!(&f.kind, Kind::Prim(name) if operands(name).is_some())
}

/// The message when `e` is the trap: a built-in that takes functions,
/// all its operands given, then one more argument by `App` (no left)
/// where its type has a left and a right still to come.
fn trap(e: &Expr, defs: &Defs) -> Option<String> {
    let Kind::App(head, _) = &e.kind else {
        return None;
    };
    let (name, given) = spine(head)?;
    let (k, total) = operands(name)?;
    if given.len() != k {
        return None;
    }
    let dyadic = total - k >= 2 || (name == "e_ach" && arity(given[0], defs) >= 2);
    dyadic.then(|| message(name))
}

/// The built-in at the head of nested one-argument applications, and
/// the arguments it is given, first first.
fn spine(mut e: &Expr) -> Option<(&str, Vec<&Expr>)> {
    let mut args = Vec::new();
    while let Kind::App(f, x) = &e.kind {
        args.push(x.as_ref());
        e = f;
    }
    args.reverse();
    match &e.kind {
        Kind::Prim(name) => Some((name.as_str(), args)),
        _ => None,
    }
}

fn message(name: &str) -> String {
    match name {
        "p_ower" => "p_ower takes its count on the left: with nothing there, this right \
                     argument is taken as the count and the result is a function, not a \
                     value; write `n 'f p_ower x` (or `('f p_ower n)_ x`)"
            .to_string(),
        "e_ach" => "this function takes two arguments, so e_ach pairs a left array with the \
                    right one: with no left the result is a function, not a value; write \
                    `x 'f e_ach y`, or give e_ach a one-argument function"
            .to_string(),
        _ => format!(
            "{name} takes data on both sides: with only a right side the result is a \
             function, not a value; write `x 'f {name} y`"
        ),
    }
}
