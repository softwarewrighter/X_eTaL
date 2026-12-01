//! `global-assigned-in-function`: a plain top-level `!` variable a
//! function (any lambda) assigns, with a fix renaming it `h:` everywhere
//! it is written (M6: a function changes a global only through a
//! prefixed name).

use std::collections::BTreeSet;

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Item, Kind, Param, Program};

/// Each plain global a function (any lambda) assigns, once, at its
/// first assignment.
pub fn assigned(program: &Program) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for item in &program.items {
        let (Item::Def { value, .. }
        | Item::Let { value, .. }
        | Item::Set { value, .. }
        | Item::Eval(value)) = item;
        sets(value, &mut Vec::new(), false, &mut found);
    }
    let mut named = BTreeSet::new();
    found.retain(|(name, _)| named.insert(name.clone()));
    found
        .into_iter()
        .map(|(name, at)| finding(program, &name, at))
        .collect()
}

/// Add to `found` each assignment in `e` of a name that no enclosing
/// lambda or local binds (`locals`), when inside a lambda (`in_fn`).
fn sets(e: &Expr, locals: &mut Vec<String>, in_fn: bool, found: &mut Vec<(String, Expr)>) {
    match &e.kind {
        Kind::Lam { param, body, .. } => {
            let bound = match param {
                Param::Name(name) => Some(name.clone()),
                Param::Unit => None,
            };
            scoped(locals, bound, |locals| sets(body, locals, true, found));
        }
        Kind::Let {
            name, value, body, ..
        } => {
            sets(value, locals, in_fn, found);
            scoped(locals, Some(name.clone()), |locals| {
                sets(body, locals, in_fn, found)
            });
        }
        Kind::Set { name, value, body } => {
            let plain = !name.contains(':') && !locals.contains(name);
            if in_fn && plain {
                found.push((name.clone(), (**value).clone()));
            }
            sets(value, locals, in_fn, found);
            sets(body, locals, in_fn, found);
        }
        _ => e
            .children()
            .into_iter()
            .for_each(|c| sets(c, locals, in_fn, found)),
    }
}

/// Run `f` with `bound` (if any) added to `locals`, then remove it.
fn scoped(locals: &mut Vec<String>, bound: Option<String>, f: impl FnOnce(&mut Vec<String>)) {
    let pushed = bound.is_some();
    locals.extend(bound);
    f(locals);
    if pushed {
        locals.pop();
    }
}

/// The finding for `name`, at the assignment whose value is `value`.
fn finding(program: &Program, name: &str, value: Expr) -> Diagnostic {
    let hidden = format!("h:{name}");
    let message = format!(
        "the global `{name}` is changed inside a function: write `{hidden}` (a plain name bound in a function is to become the function's own, M6)"
    );
    let at = program.name_span(value.id).unwrap_or(value.span);
    let found = Diagnostic::warning("global-assigned-in-function", message).with_span(at);
    found.with_fixes(program.renamed(name, &hidden).unwrap_or_default())
}
