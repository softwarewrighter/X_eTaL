//! What a built-in that takes functions still needs once its operands
//! are given, read from its catalog type, and how many arguments an
//! operand takes, read from how it is written.

use std::collections::HashMap;

use xetal_ir::{Expr, Kind, Param};

/// The program's named functions, by name, for an operand's arity.
pub(crate) type Defs<'a> = HashMap<&'a str, &'a Expr>;

/// How many of a built-in's leading parameters are functions (its
/// operands), and how many parameters it has in all; `None` for a
/// built-in that takes no function or is not in the catalog.
pub(crate) fn operands(name: &str) -> Option<(usize, usize)> {
    let builtin = xetal_catalog::find(name)?;
    let sig = builtin.sig.rsplit("=> ").next().unwrap_or(builtin.sig);
    let k = params(sig)
        .take_while(|p| p.starts_with('(') && p.contains("->"))
        .count();
    (k > 0).then_some((k, builtin.arity))
}

/// A type's parameters: its pieces between arrows outside parentheses.
fn params(sig: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0i32;
    let mut start = 0;
    let mut pieces = Vec::new();
    let bytes = sig.as_bytes();
    for i in 0..bytes.len() {
        match bytes[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b'-' if depth == 0 && bytes.get(i + 1) == Some(&b'>') => {
                pieces.push(sig[start..i].trim());
                start = i + 2;
            }
            _ => {}
        }
    }
    pieces.push(sig[start..].trim());
    pieces.into_iter()
}

/// How many arguments a quoted operand takes, when its form shows it: a
/// built-in's catalog arity, a lambda's named parameters (`_l` and `_r`
/// are two), a named function's; 0 when unknown (a variable).
pub(crate) fn arity(e: &Expr, defs: &Defs) -> usize {
    match &e.kind {
        Kind::Prim(name) => xetal_catalog::find(name).map_or(0, |b| b.arity),
        Kind::Global(name) => defs.get(name.as_str()).map_or(0, |v| lambdas(v)),
        Kind::Lam { .. } => lambdas(e),
        _ => 0,
    }
}

/// The named parameters of the lambdas nested directly in `e`.
fn lambdas(mut e: &Expr) -> usize {
    let mut n = 0;
    while let Kind::Lam {
        param: Param::Name(_),
        lazy: false,
        body,
    } = &e.kind
    {
        n += 1;
        e = body;
    }
    n
}
