//! What inference records for elaboration (T6): the type of every
//! integer literal, the `Num` variables each generalized binding
//! quantifies, and the number types each use of a binding passes.

use std::collections::{HashMap, HashSet};

use xetal_base::Diagnostic;
use xetal_base::{NodeId, Span};
use xetal_core::Expr;
use xetal_elab::Dicts;
use xetal_prim_types::{TYPED_IDENTITY, XTLN_IO, prim_type};
use xetal_ty::{Scheme, Type, TypeVar};

use crate::infer::Infer;

/// The binding a use refers to: a value node, or a module definition
/// (whose value may not have been seen yet).
pub(crate) enum Binder {
    Node(NodeId),
    Global(String),
}

/// The number types a use passes: an instance of a scheme, or, for a
/// monomorphic use inside a binding group, the binder's own variables.
pub(crate) enum Args {
    Inst(Vec<Type>),
    Mono(Binder),
}

#[derive(Default)]
pub(crate) struct Record {
    lits: Vec<(NodeId, Type)>,
    prims: Vec<(NodeId, (Type, usize))>,
    /// Functions under an axis subscript, and their types.
    pub axes: Vec<(NodeId, Type)>,
    args: Vec<(NodeId, Args)>,
    params: HashMap<NodeId, Vec<TypeVar>>,
    globals: HashMap<String, NodeId>,
    /// Variables some scheme quantifies; top-level defaulting skips them.
    pub quantified: HashSet<TypeVar>,
    /// Each guard's condition and its type, for the typed lints.
    pub guards: Vec<(Span, Type)>,
    /// Each binding's value: its span, and what gives its type when a
    /// built-in does (for the words a type mismatch says, D165).
    pub bound: HashMap<NodeId, (Span, Option<String>)>,
    /// Every node's type as inferred, when asked for (the explorer's
    /// static types, `node_types`); none for an ordinary check.
    pub types: Option<Vec<(NodeId, Type)>>,
    /// Each use of `[]X_GET` or `[]X_PUT`: its name, place and type,
    /// whose value part is passed to it when the program runs (XN12).
    pub examples: Vec<(NodeId, Span, String, Type)>,
}

impl Record {
    pub(crate) fn use_of(&mut self, id: NodeId, args: Args) {
        if !matches!(&args, Args::Inst(ts) if ts.is_empty()) {
            self.args.push((id, args));
        }
    }

    pub(crate) fn generalized(&mut self, value: NodeId, scheme: &Scheme) {
        self.quantified.extend(scheme.vars.iter().copied());
        self.params.insert(value, scheme.num());
    }

    pub(crate) fn global(&mut self, name: &str, value: NodeId) {
        self.globals.insert(name.to_string(), value);
    }
}

/// How many arguments a function of type `t` takes.
fn arrows(t: &Type) -> usize {
    match t {
        Type::Fn(_, r) => 1 + arrows(r),
        _ => 0,
    }
}

impl Infer {
    /// A fresh instance of a built-in's type; for one in
    /// `TYPED_IDENTITY`, its result type is recorded for elaboration.
    pub(crate) fn builtin(&mut self, name: &str, e: &Expr) -> Result<Type, Diagnostic> {
        let t = prim_type(name, &mut self.u, e.span)?;
        let (mut result, mut arity) = (&t, 0);
        while let Type::Fn(_, r) = result {
            (result, arity) = (r, arity + 1);
        }
        if TYPED_IDENTITY.contains(&name) {
            self.rec.prims.push((e.id, (result.clone(), arity)));
        }
        if XTLN_IO.contains(&name) {
            let use_ = (e.id, e.span, name.to_string(), t.clone());
            self.rec.examples.push(use_);
        }
        Ok(t)
    }

    /// A polymorphic integer literal.
    pub(crate) fn int_literal(&mut self, id: NodeId) -> Type {
        let t = self.u.fresh_num();
        self.rec.lits.push((id, t.clone()));
        t
    }

    /// The recorded facts with every type resolved.
    pub(crate) fn dicts(&self) -> Dicts {
        let r = &self.rec;
        let binder_vars = |b: &Binder| {
            let id = match b {
                Binder::Node(id) => Some(*id),
                Binder::Global(name) => r.globals.get(name).copied(),
            };
            let vars = id.and_then(|id| r.params.get(&id)).cloned();
            vars.unwrap_or_default()
                .into_iter()
                .map(Type::Var)
                .collect()
        };
        let resolve =
            |xs: &[(NodeId, Type)]| xs.iter().map(|(id, t)| (*id, self.u.resolve(t))).collect();
        let args = r.args.iter().filter_map(|(id, a)| {
            let ts: Vec<Type> = match a {
                Args::Inst(ts) => ts.clone(),
                Args::Mono(b) => binder_vars(b),
            };
            let ts: Vec<Type> = ts.iter().map(|t| self.u.resolve(t)).collect();
            (!ts.is_empty()).then_some((*id, ts))
        });
        Dicts {
            params: r
                .params
                .iter()
                .filter(|(_, vs)| !vs.is_empty())
                .map(|(k, v)| (*k, v.clone()))
                .collect(),
            args: args.collect(),
            lits: resolve(&r.lits),
            axes: r
                .axes
                .iter()
                .map(|(id, t)| (*id, arrows(&self.u.resolve(t))))
                .filter(|(_, n)| *n > 0)
                .collect(),
            prims: r
                .prims
                .iter()
                .map(|(id, (t, n))| (*id, (self.u.resolve(t), *n)))
                .collect(),
            examples: HashMap::new(),
        }
    }
}
