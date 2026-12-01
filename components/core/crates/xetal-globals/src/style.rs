//! `global-mutable`, a top-level `!` variable, and `shadowed-global`,
//! a parameter or local named like a top-level `!` variable (a value
//! that never changes may be shadowed as any lexical name is: nothing
//! is misread).

use std::collections::BTreeSet;

use xetal_base::{Diagnostic, Span};
use xetal_ir::{Expr, Item, Kind, Param, Program};

/// `global-mutable` at each top-level `!` variable's first binding, and
/// `shadowed-global` at each parameter or local named like a top-level
/// `!` variable.
pub fn style(program: &Program) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut globals = BTreeSet::new();
    for item in &program.items {
        if let Item::Let { name, value, .. } = item
            && globals.insert(name.clone())
            && name.ends_with('!')
        {
            let message = format!(
                "`{name}` is a global that changes: keep the state in a function, or `# lint: allow global-mutable` where a global is the point"
            );
            let at = program.name_span(value.id).unwrap_or(value.span);
            out.push(Diagnostic::warning("global-mutable", message).with_span(at));
        }
    }
    globals.remove("_");
    for item in &program.items {
        let (Item::Def { value, .. }
        | Item::Let { value, .. }
        | Item::Set { value, .. }
        | Item::Eval(value)) = item;
        binders(program, value, &mut |name, at, from| {
            // A local made from the global's own value is
            // global-assigned-in-function's (a lost write), not this one.
            let rebound = from.is_some_and(|v| crate::assigned::reads(v, name));
            if name.ends_with('!') && globals.contains(name) && !rebound {
                let message = format!(
                    "`{name}` here hides the global `{name}`: name one of them differently"
                );
                out.push(Diagnostic::warning("shadowed-global", message).with_span(at));
            }
        });
    }
    out
}

/// Call `f` with each name `e` binds (a lambda's parameter, a local
/// `:=`), at any depth, where that name is written, and a local's value.
fn binders(program: &Program, e: &Expr, f: &mut dyn FnMut(&str, Span, Option<&Expr>)) {
    let bound = match &e.kind {
        Kind::Lam {
            param: Param::Name(name),
            ..
        } => Some((name, program.param_span(e.id), None)),
        Kind::Let { name, value, .. } => Some((name, program.name_span(value.id), Some(&**value))),
        _ => None,
    };
    if let Some((name, at, value)) = bound {
        f(name, at.unwrap_or(e.span), value);
    }
    for child in e.children() {
        binders(program, child, f);
    }
}
