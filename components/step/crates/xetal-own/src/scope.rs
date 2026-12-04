//! The names in one lambda body that may not move: any a nested lambda
//! or a lazy argument mentions, since those read them later.

use std::collections::HashSet;

use xetal_core::{Expr, Kind};

use crate::strict::Defs;

/// The names of one lambda body that may not move.
#[derive(Default)]
pub struct Scope<'p> {
    captured: HashSet<&'p str>,
}

impl<'p> Scope<'p> {
    /// The names `body` captures: any a nested lambda or a lazy argument
    /// mentions.
    pub fn of(body: &'p Expr, defs: &Defs<'p>) -> Scope<'p> {
        let mut scope = Scope::default();
        scope.scan(body, defs);
        scope
    }

    /// Whether `name` is captured.
    pub fn captured(&self, name: &str) -> bool {
        self.captured.contains(name)
    }

    fn scan(&mut self, e: &'p Expr, defs: &Defs<'p>) {
        match &e.kind {
            Kind::Lam { .. } => names(e, &mut self.captured),
            Kind::App(f, x) => {
                self.argument(x, defs.strict(f).is_some_and(|s| s.0), defs);
                self.scan(f, defs);
            }
            Kind::App2 { f, left, right } => {
                let (l, r) = defs.strict(f).unwrap_or((false, false));
                self.argument(left, l, defs);
                self.argument(right, r, defs);
                self.scan(f, defs);
            }
            _ => children(e).into_iter().for_each(|c| self.scan(c, defs)),
        }
    }

    fn argument(&mut self, x: &'p Expr, strict: bool, defs: &Defs<'p>) {
        match strict {
            true => self.scan(x, defs),
            false => names(x, &mut self.captured),
        }
    }
}

/// Every variable named anywhere in `e`.
pub fn names<'p>(e: &'p Expr, into: &mut HashSet<&'p str>) {
    if let Kind::Var(name) = &e.kind {
        into.insert(name);
    }
    children(e).into_iter().for_each(|c| names(c, into));
}

/// The direct parts of `e`.
pub fn children(e: &Expr) -> Vec<&Expr> {
    match &e.kind {
        Kind::Array(items) | Kind::Tuple(items) => items.iter().collect(),
        Kind::Proj { tuple, .. } => vec![tuple],
        Kind::Axes { f, .. } => vec![f],
        Kind::Lam { body, .. } => vec![body],
        Kind::App(f, x) => vec![f, x],
        Kind::App2 { f, left, right } => vec![f, left, right],
        Kind::Let { value, body, .. } | Kind::Set { value, body, .. } => vec![value, body],
        Kind::If { cond, then, other } => vec![cond, then, other],
        _ => Vec::new(),
    }
}
