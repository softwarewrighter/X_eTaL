//! `[]X_GET` and `[]X_PUT` given the type of their value (XN12).

use xetal_core::{Expr, Kind};

use crate::build::{app, lam, node};

/// `{ #a1 #a2 -> prim (#a1, "type") #a2 }`: the built-in `prim` with
/// the type its value has, written as `.xtln`'s types are, beside its
/// left argument. Where the program runs untyped it gets the left
/// argument alone and checks against the example.
pub(crate) fn typed_io(prim: &Expr, ty: &str) -> Expr {
    let var = |name: &str| node(prim, Kind::Var(name.into()));
    let ty = node(prim, Kind::Str(ty.into()));
    let left = node(prim, Kind::Tuple(vec![var("#a1"), ty]));
    let call = app(app(prim.clone(), left), var("#a2"));
    lam("#a1".into(), lam("#a2".into(), call))
}
