//! The idiom lints over a program (the `idiom` group, off by default):
//! code that is right but written the long way, reported only where the
//! rewrite is exact (docs/idiom-lints-audit.md).

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Item, Program};

use crate::cat::literal_cat;
use crate::each::each_item;
use crate::power::literal_power;

/// The idiom findings of every expression in `program`.
pub fn idioms(program: &Program) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for item in &program.items {
        let (Item::Def { value, .. }
        | Item::Let { value, .. }
        | Item::Set { value, .. }
        | Item::Eval(value)) = item;
        walk(value, &mut out);
    }
    out
}

/// Check `e` and what is below it. A literal `c_at` chain is reported
/// once, at its outermost `c_at`.
fn walk(e: &Expr, out: &mut Vec<Diagnostic>) {
    if let Some(found) = literal_cat(e) {
        out.push(found);
        return;
    }
    out.extend(literal_power(e));
    out.extend(each_item(e));
    e.children().into_iter().for_each(|c| walk(c, out));
}
