//! A function stored in a `!` variable of the scope that made it: the
//! variable's frame holds the function and the function holds the
//! frame, so neither goes back when the call ends.

use std::collections::BTreeSet;

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Item, Kind, Program};

/// `mutable-holds-function` at each `name! := value` in a function's
/// body whose value is, or holds, a function made in that body: a
/// lambda, a train, or a function bound there. The first binding is
/// not one (its function is made before the variable), nor is the top
/// level (its scope lasts the whole run).
pub fn held(program: &Program) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for item in &program.items {
        let (Item::Def { value, .. }
        | Item::Let { value, .. }
        | Item::Set { value, .. }
        | Item::Eval(value)) = item;
        let mut local = BTreeSet::new();
        bound(value, &mut local);
        walk(program, value, (false, &local), &mut out);
    }
    out
}

/// The names `e` binds with `:=`, at any depth (a parameter is not one).
fn bound<'p>(e: &'p Expr, local: &mut BTreeSet<&'p str>) {
    if let Kind::Let { name, .. } = &e.kind {
        local.insert(name);
    }
    e.children().into_iter().for_each(|c| bound(c, local));
}

/// Report each assignment under a lambda (`inside`) that holds a function.
fn walk(
    program: &Program,
    e: &Expr,
    (inside, local): (bool, &BTreeSet<&str>),
    out: &mut Vec<Diagnostic>,
) {
    if let Kind::Set { name, value, .. } = &e.kind
        && inside
        && holds(value, local)
    {
        let message = format!(
            "`{name}` is given a function made in the scope that holds `{name}`: each keeps the other, and this call's arguments and locals with them, for the rest of the run; keep what changes in `{name}` as data and pass it to a named function"
        );
        let at = program.name_span(value.id).unwrap_or(e.span);
        out.push(Diagnostic::warning("mutable-holds-function", message).with_span(at));
    }
    let inside = inside || matches!(e.kind, Kind::Lam { .. });
    for child in e.children() {
        walk(program, child, (inside, local), out);
    }
}

/// Whether `e` is a function made in this body, or a box, array or
/// tuple holding one.
fn holds(e: &Expr, local: &BTreeSet<&str>) -> bool {
    match &e.kind {
        Kind::Lam { .. } => true,
        Kind::Var(name) => name.contains('_') && local.contains(name.as_str()),
        Kind::Array(items) | Kind::Tuple(items) => items.iter().any(|i| holds(i, local)),
        Kind::App(f, x) => matches!(&f.kind, Kind::Prim(p) if p == "e_nclose") && holds(x, local),
        _ => false,
    }
}
