//! A lambda body read backward, in the reverse of the order it is
//! evaluated (right to left, E4): a use of a movable name that no later
//! evaluation reads is its last use.

use std::collections::HashSet;

use xetal_core::{Expr, Kind};

use crate::scope::{Scope, names};
use crate::strict::Defs;

/// What the backward reading carries: the lambda's own bindings in
/// scope here (innermost last), the names read later, and the last uses
/// found.
pub struct Reading<'p, 'o> {
    pub scope: &'o Scope<'p>,
    pub local: Vec<&'p str>,
    pub defs: &'o Defs<'p>,
    pub live: HashSet<&'p str>,
    pub found: &'o mut HashSet<usize>,
}

impl<'p> Reading<'p, '_> {
    /// `e`, given what is read after it in `live`.
    pub fn expr(&mut self, e: &'p Expr) {
        match &e.kind {
            Kind::Var(x) => {
                let own = self.local.contains(&x.as_str()) && !self.scope.captured(x);
                if own && !self.live.contains(x.as_str()) {
                    self.found.insert(crate::at(e));
                }
                self.live.insert(x);
            }
            Kind::Lam { .. } => names(e, &mut self.live),
            Kind::Array(items) | Kind::Tuple(items) => items.iter().for_each(|i| self.expr(i)),
            Kind::Proj { tuple: x, .. } | Kind::Axes { f: x, .. } => self.expr(x),
            Kind::App(f, x) => {
                let strict = self.defs.strict(f).is_some_and(|s| s.0);
                self.argument(x, strict);
                self.expr(f);
            }
            Kind::App2 { f, left, right } => {
                let (l, r) = self.defs.strict(f).unwrap_or((false, false));
                self.argument(left, l);
                self.argument(right, r);
                self.expr(f);
            }
            Kind::Let {
                name,
                rec,
                value,
                body,
            } => self.binding((name, *rec), value, body),
            Kind::Set { name, value, body } => {
                self.expr(body);
                self.live.remove(name.as_str());
                self.expr(value);
            }
            Kind::If { cond, then, other } => self.choice(cond, then, other),
            _ => {}
        }
    }

    /// An argument: read in order when evaluated before the call, else
    /// every name in it read (a thunk reads them whenever it runs).
    fn argument(&mut self, x: &'p Expr, strict: bool) {
        match strict {
            true => self.expr(x),
            false => names(x, &mut self.live),
        }
    }

    /// `name := value` then `body`: in the body (and, when `rec`, in the
    /// value) `name` is the new binding, dead once the body ends; in the
    /// value it is otherwise the outer one (`n! := n! + x`, M6).
    fn binding(&mut self, (name, rec): (&'p str, bool), value: &'p Expr, body: &'p Expr) {
        let outer = self.live.remove(name);
        self.local.push(name);
        self.expr(body);
        self.live.remove(name);
        if !rec {
            self.local.pop();
        }
        if outer {
            self.live.insert(name);
        }
        self.expr(value);
        if rec {
            self.local.pop();
        }
    }

    /// A guard: what either branch reads is read after the condition.
    fn choice(&mut self, cond: &'p Expr, then: &'p Expr, other: &'p Expr) {
        let after = self.live.clone();
        self.expr(then);
        let taken = std::mem::replace(&mut self.live, after);
        self.expr(other);
        self.live.extend(taken);
        self.expr(cond);
    }
}
