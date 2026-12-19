//! `[]X_GET`, `[]X_PUT`, `[]X_READ` and `[]X_SHOW` given the type of
//! their value (XN12, X26).

use xetal_core::{Expr, Kind};

use crate::build::{app, lam, node};

/// `{ #a1 #a2 -> prim (#a1, "type") #a2 }`: the built-in `prim` with
/// the type its value has, written as `.xtln`'s types are, beside its
/// left argument. Where the program runs untyped it gets the left
/// argument alone and checks against the example.
/// `[]X_SHOW`, with one argument, gets `e_nclose (#a1, "type")`, which
/// no data is (`.xtln` has no box holding a tuple).
pub(crate) fn typed_io(prim: &Expr, ty: &str) -> Expr {
    let var = |name: &str| node(prim, Kind::Var(name.into()));
    let ty = node(prim, Kind::Str(ty.into()));
    let left = node(prim, Kind::Tuple(vec![var("#a1"), ty]));
    if matches!(&prim.kind, Kind::Prim(n) if n == "[]X_SHOW") {
        let marked = app(node(prim, Kind::Prim("e_nclose".into())), left);
        return lam("#a1".into(), app(prim.clone(), marked));
    }
    let call = app(app(prim.clone(), left), var("#a2"));
    lam("#a1".into(), lam("#a2".into(), call))
}
