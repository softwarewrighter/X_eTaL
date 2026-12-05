//! Every lambda of a program read for its locals' last uses. Only a
//! lambda's own names move: a top-level variable stays where it is, so
//! a later line of a session or notebook still sees it.

use std::collections::HashSet;

use xetal_core::{Expr, Item, Kind, Param, Program};

use crate::backward::Reading;
use crate::scope::{Scope, children};
use crate::strict::Defs;

/// The variable uses in `program` (by [`crate::at`]) that are the last
/// use of a local no lambda or lazy argument captures: evaluating one
/// may move the value out of its variable.
pub fn last_uses(program: &Program) -> HashSet<usize> {
    let defs = Defs::of(program);
    let mut found = HashSet::new();
    for item in &program.items {
        let e = match item {
            Item::Def { value, .. } | Item::Let { value, .. } | Item::Set { value, .. } => value,
            Item::Eval(e) => e,
        };
        lambdas(e, &defs, &mut found);
    }
    found
}

fn lambdas<'p>(e: &'p Expr, defs: &Defs<'p>, found: &mut HashSet<usize>) {
    if let Kind::Lam { param, body, .. } = &e.kind {
        let scope = Scope::of(body, defs);
        let mut reading = Reading {
            scope: &scope,
            local: match param {
                Param::Name(name) => vec![name.as_str()],
                Param::Unit => Vec::new(),
            },
            defs,
            live: HashSet::new(),
            found,
        };
        reading.expr(body);
    }
    children(e)
        .into_iter()
        .for_each(|c| lambdas(c, defs, found));
}
