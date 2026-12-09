//! `literal-power`: `p_ower` with a literal count and a named function
//! (`3 'n_eg p_ower x`) is the superscript (`n_eg^3 x`), as D-7 writes a
//! literal count; `p_ower` stays for a computed one.

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Kind};
use xetal_lex::Number;

/// The finding for `e` if it is `n 'f p_ower x` with a literal n of 0 or
/// more and f a function written by name (a superscript needs a name:
/// not a lambda, a symbol or a parenthesized function).
pub(crate) fn literal_power(e: &Expr) -> Option<Diagnostic> {
    let Kind::App2 { f, left, .. } = &e.kind else {
        return None;
    };
    let Kind::App(p, g) = &f.kind else {
        return None;
    };
    if !matches!(&p.kind, Kind::Prim(name) if name == "p_ower") {
        return None;
    }
    let Kind::Lit(Number::Int(n)) = &left.kind else {
        return None;
    };
    let name = named(g).filter(|_| *n >= 0)?;
    let message = format!(
        "a literal count is a superscript (D-7): write `{name}^{n}` for `{n} '{name} p_ower`"
    );
    Some(Diagnostic::warning("literal-power", message).with_span(e.span))
}

/// A function written by a name a superscript can touch.
fn named(g: &Expr) -> Option<&str> {
    match &g.kind {
        Kind::Prim(name) | Kind::Global(name) | Kind::Var(name) if name.contains('_') => Some(name),
        _ => None,
    }
}
