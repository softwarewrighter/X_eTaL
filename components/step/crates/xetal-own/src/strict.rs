//! Which calls evaluate their arguments before the call: a built-in
//! always, a definition or a lambda unless that parameter is lazy (`~`,
//! E1). An argument passed lazily is a thunk that reads its variables
//! later, so nothing in it may move. A call is followed through the
//! applications before it to the function it applies (a definition
//! generalized over numbers takes its number types first).

use std::collections::HashMap;

use xetal_core::{Expr, Item, Kind, Program};

/// Each definition's parameters, lazy or not, in order.
pub struct Defs<'p>(HashMap<&'p str, Vec<bool>>);

impl<'p> Defs<'p> {
    /// The definitions of `program` that are lambdas.
    pub fn of(program: &'p Program) -> Defs<'p> {
        let lazy = program.items.iter().filter_map(|item| match item {
            Item::Def { name, value } => Some((name.as_str(), laziness(value))),
            _ => None,
        });
        Defs(lazy.collect())
    }

    /// Whether `f x` evaluates x first (`.0`), and whether `x f y`
    /// evaluates x and y first: `None` when it is not known.
    pub fn strict(&self, f: &Expr) -> Option<(bool, bool)> {
        let (head, before) = head(f);
        let lazy = match &head.kind {
            Kind::Prim(_) | Kind::Axes { .. } => return Some((true, true)),
            Kind::Global(name) => self.0.get(name.as_str())?.clone(),
            Kind::Lam { .. } => laziness(head),
            _ => return None,
        };
        let at = |i: usize| lazy.get(i).map(|l| !l);
        Some((at(before)?, at(before + 1).unwrap_or(false)))
    }
}

/// The function an application chain applies, and how many arguments
/// it is given before this one.
fn head(f: &Expr) -> (&Expr, usize) {
    match &f.kind {
        Kind::App(g, _) => {
            let (h, n) = head(g);
            (h, n + 1)
        }
        _ => (f, 0),
    }
}

/// A lambda's parameters, each lazy or not, as far as its body is a
/// lambda in turn.
fn laziness(value: &Expr) -> Vec<bool> {
    let mut lazy = Vec::new();
    let mut e = value;
    while let Kind::Lam { lazy: l, body, .. } = &e.kind {
        lazy.push(*l);
        e = body;
    }
    lazy
}
