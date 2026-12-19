//! Algorithm W over Core programs: top-level items, late-bound module
//! definitions, top-level defaulting (T5).

use std::collections::BTreeMap;

use xetal_base::{Diagnostic, NodeId, Span};
use xetal_core::{Expr, Item, Kind, Program};

use xetal_elab::Dicts;
use xetal_ty::Unifier;

use crate::record::Record;
use xetal_ty::mono;
use xetal_ty::{Scheme, Type};

pub(crate) enum Global {
    Defined(Scheme),
    /// Used before its definition: one monomorphic type until then.
    Pending(Type, Span),
    /// Defined while a forward reference is pending: monomorphic until
    /// its binding group closes (`line` is its output line).
    Open {
        ty: Type,
        value: Expr,
        line: usize,
    },
}

pub(crate) struct Infer {
    pub u: Unifier,
    /// Module definitions by name, in a map whose order is the same in
    /// every run (a hash map's is not, and inference must not depend on it).
    pub globals: BTreeMap<String, Global>,
    /// Lexical bindings, innermost last, with the value node of the
    /// binding (none for a lambda parameter).
    pub env: Vec<(String, Scheme, Option<NodeId>)>,
    /// Output lines: an optional name and its type, shown at the end.
    pub lines: Vec<(Option<String>, Scheme)>,
    /// Facts for elaboration (T6).
    pub rec: Record,
    /// The last type variable made before the current top-level item.
    pub mark: u32,
}

/// Infer a whole program. Returns one line per item (`name : type` for
/// bindings and definitions, the type for expressions) and the facts
/// elaboration needs.
pub fn infer_program(program: &Program) -> Result<(Vec<String>, Dicts), Diagnostic> {
    let inf = inferred(program, false)?;
    let lines = inf.lines.iter().map(|(name, scheme)| {
        let scheme = Scheme {
            ty: inf.u.resolve(&scheme.ty),
            ..scheme.clone()
        };
        match name {
            Some(name) => format!("{name} : {scheme}"),
            None => scheme.to_string(),
        }
    });
    let mut dicts = inf.dicts();
    // XN12: the type each `[]X_GET` and `[]X_PUT` reads or writes is
    // fixed here and passed to it as text; one not fixed is refused now,
    // never guessed when the program runs.
    for (id, span, name, t) in &inf.rec.examples {
        // A condition only (`1 = 1`, Truthy, T1) is read as a Bool, which
        // serves both as a number and as a condition.
        let t = inf.u.resolve(t);
        let bools = inf.u.conditions(&t).into_iter().map(|v| (v, Type::Bool));
        let t = t.rename(&bools.collect());
        let Some(value) = xetal_prim_types::xtln_value(name, &t) else {
            continue;
        };
        let text = xetal_prim_types::data_text(&value).map_err(|why| {
            let hint = match why.starts_with("not known") {
                true => ": use it where the type is fixed (at the top level, or in a function whose type gives it)",
                false => "",
            };
            let verb = match name.as_str() {
                "[]X_GET" | "[]X_READ" => "reads",
                _ => "writes",
            };
            Diagnostic::new(
                "xtln-type",
                format!("{name} {verb} a value of type {value}, {why}{hint}"),
            )
            .with_span(*span)
        })?;
        dicts.examples.insert(*id, text);
    }
    Ok((lines.collect(), dicts))
}

/// Every item of `program` inferred, and no name left undefined; with
/// `types`, every node's type recorded too.
pub(crate) fn inferred(program: &Program, types: bool) -> Result<Infer, Diagnostic> {
    let mut inf = Infer {
        u: Unifier::default(),
        globals: BTreeMap::new(),
        env: Vec::new(),
        lines: Vec::new(),
        rec: Record::default(),
        mark: 0,
    };
    inf.rec.types = types.then(Vec::new);
    for item in &program.items {
        inf.item(item)
            .map_err(|d| xetal_why::hinted(program.annotate(d)))?;
    }
    // The first undefined name in the source, whatever the map's order.
    let undefined = inf.globals.values().filter_map(|g| match g {
        Global::Pending(_, span) => Some(*span),
        _ => None,
    });
    if let Some(span) = undefined.min_by_key(|s| s.start) {
        return Err(
            Diagnostic::new("undefined-name", "this name is never defined").with_span(span),
        );
    }
    Ok(inf)
}

impl Infer {
    fn item(&mut self, item: &Item) -> Result<(), Diagnostic> {
        self.mark = self.u.mark();
        let line = match item {
            Item::Def { name, value } => return self.def(name, value),
            Item::Let { name, rec, value } => {
                let t = self.binding(name, *rec, value)?;
                let why = (value.span, xetal_why::gives(value));
                self.rec.bound.insert(value.id, why);
                let (scheme, shown) = match self.condition(&t, value)? {
                    Some(scheme) => {
                        let shown = mono(self.u.defaulted(&scheme.ty));
                        (scheme, shown)
                    }
                    None => {
                        let scheme = self.close(&t, value, true, Some(name))?;
                        (scheme.clone(), scheme)
                    }
                };
                self.env.push((name.clone(), scheme, Some(value.id)));
                (Some(name.clone()), shown)
            }
            Item::Set { name, value } => {
                let t = self.set(name, value)?;
                (Some(name.clone()), mono(self.u.defaulted(&t)))
            }
            Item::Eval(e) => {
                let t = self.expr(e)?;
                (None, self.close(&t, e, true, None)?)
            }
        };
        self.lines.push(line);
        Ok(())
    }

    /// A module definition joins the open binding group; the group is
    /// generalized together once no forward reference is pending.
    fn def(&mut self, name: &str, value: &Expr) -> Result<(), Diagnostic> {
        let v = match self.globals.get(name) {
            Some(Global::Pending(t, _)) => t.clone(),
            Some(_) => {
                return Err(Diagnostic::new(
                    "duplicate-definition",
                    format!("{name} is already defined in this file"),
                )
                .with_span(value.span));
            }
            None => self.u.fresh(),
        };
        self.globals
            .insert(name.to_string(), Global::Pending(v.clone(), value.span));
        self.rec.global(name, value.id);
        let t = self.expr(value)?;
        self.u.unify(&v, &t, value.span)?;
        let open = Global::Open {
            ty: t,
            value: value.clone(),
            line: self.lines.len(),
        };
        self.globals.insert(name.to_string(), open);
        self.lines.push((Some(name.to_string()), mono(v)));
        if self
            .globals
            .values()
            .any(|g| matches!(g, Global::Pending(..)))
        {
            return Ok(());
        }
        self.close_group()
    }

    /// Close a completed group of mutually dependent definitions: its
    /// functions first, then its values, each in source order. Closing a
    /// value defaults its numbers (T5), so a function closed after it
    /// would lose the generality they share (as Haskell generalizes a
    /// binding group before defaulting); any other order would make the
    /// result depend on the map's.
    fn close_group(&mut self) -> Result<(), Diagnostic> {
        let names: Vec<String> = self.globals.keys().cloned().collect();
        let group: Vec<_> = names
            .into_iter()
            .filter_map(|n| match self.globals.remove(&n) {
                Some(Global::Open { ty, value, line }) => Some((n, ty, value, line)),
                Some(other) => {
                    self.globals.insert(n, other);
                    None
                }
                None => None,
            })
            .collect();
        let mut group = group;
        group.sort_by_key(|(_, _, value, line)| (!matches!(value.kind, Kind::Lam { .. }), *line));
        for (name, ty, value, line) in group {
            let scheme = self.close(&ty, &value, true, Some(&name))?;
            self.lines[line].1 = scheme.clone();
            self.globals.insert(name, Global::Defined(scheme));
        }
        Ok(())
    }

    /// The type of a binding's value; a recursive binding sees itself.
    pub(crate) fn binding(
        &mut self,
        name: &str,
        rec: bool,
        value: &Expr,
    ) -> Result<Type, Diagnostic> {
        if !rec {
            return self.expr(value);
        }
        let v = self.u.fresh();
        self.env
            .push((name.to_string(), mono(v.clone()), Some(value.id)));
        let t = self.expr(value);
        self.env.pop();
        let t = t?;
        self.u.unify(&v, &t, value.span)?;
        Ok(t)
    }

    pub(crate) fn set(&mut self, name: &str, value: &Expr) -> Result<Type, Diagnostic> {
        let Some((_, scheme, _)) = self.env.iter().rev().find(|(n, ..)| n == name) else {
            return Err(
                Diagnostic::new("undefined-name", format!("{name} is not defined"))
                    .with_span(value.span),
            );
        };
        let current = scheme.ty.clone();
        let t = self.expr(value)?;
        self.u.unify(&current, &t, value.span)?;
        Ok(t)
    }
}
