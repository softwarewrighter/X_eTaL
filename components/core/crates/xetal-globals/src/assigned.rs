//! `global-assigned-in-function`: a function binding a `!` name that a
//! plain top-level variable has, from a value that reads that name
//! (`n! := n! + x`). Under M6 a name bound in a function is its own, so
//! that makes a local from the global's value and leaves the global
//! alone: written for the old meaning, the write is lost. The fix
//! renames the global `h:` everywhere it is written, which changes it
//! again (a function changes a global only through a prefixed name).

use std::collections::BTreeSet;

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Item, Kind, Param, Program};

/// Each plain global a function rebinds from its own value, once, at
/// the first such binding.
pub fn assigned(program: &Program) -> Vec<Diagnostic> {
    let globals: BTreeSet<String> = program
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Let { name, .. } if name.ends_with('!') && !name.contains(':') => {
                Some(name.clone())
            }
            _ => None,
        })
        .collect();
    let mut found = Vec::new();
    for item in &program.items {
        let (Item::Def { value, .. }
        | Item::Let { value, .. }
        | Item::Set { value, .. }
        | Item::Eval(value)) = item;
        walk(value, &mut Vec::new(), (false, &globals), &mut found);
    }
    let mut named = BTreeSet::new();
    found.retain(|(name, _)| named.insert(name.clone()));
    found
        .into_iter()
        .map(|(name, at)| finding(program, &name, at))
        .collect()
}

/// Add to `found` each binding in `e`, inside a lambda (`in_fn`), of a
/// global's name that no enclosing lambda or local binds (`locals`),
/// whose value reads that name.
fn walk(
    e: &Expr,
    locals: &mut Vec<String>,
    (in_fn, globals): (bool, &BTreeSet<String>),
    found: &mut Vec<(String, Expr)>,
) {
    match &e.kind {
        Kind::Lam { param, body, .. } => {
            let bound = match param {
                Param::Name(name) => Some(name.clone()),
                Param::Unit => None,
            };
            scoped(locals, bound, |l| walk(body, l, (true, globals), found));
        }
        Kind::Let {
            name, value, body, ..
        } => {
            let fresh = in_fn && globals.contains(name) && !locals.contains(name);
            if fresh && reads(value, name) {
                found.push((name.clone(), (**value).clone()));
            }
            walk(value, locals, (in_fn, globals), found);
            scoped(locals, Some(name.clone()), |l| {
                walk(body, l, (in_fn, globals), found)
            });
        }
        _ => e
            .children()
            .into_iter()
            .for_each(|c| walk(c, locals, (in_fn, globals), found)),
    }
}

/// Whether `e` reads the variable `name`.
pub(crate) fn reads(e: &Expr, name: &str) -> bool {
    matches!(&e.kind, Kind::Var(n) if n == name) || e.children().into_iter().any(|c| reads(c, name))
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

/// The finding for `name`, at the binding whose value is `value`.
fn finding(program: &Program, name: &str, value: Expr) -> Diagnostic {
    let hidden = format!("h:{name}");
    let message = format!(
        "`{name}` here is a new local made from the global `{name}`, which stays unchanged (a name bound in a function is its own, M6): to change the global, write `{hidden}`"
    );
    let at = program.name_span(value.id).unwrap_or(value.span);
    let found = Diagnostic::warning("global-assigned-in-function", message).with_span(at);
    found.with_fixes(program.renamed(name, &hidden).unwrap_or_default())
}
