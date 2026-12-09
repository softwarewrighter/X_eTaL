//! `literal-cat`: number literals joined by `c_at` (`512 c_at 512`) are
//! a vector written side by side (`512 512`), the same Int or Float
//! vector a strand gives.

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Kind};
use xetal_lex::Number;

/// The finding for `e` if it is `c_at` of number literals only.
pub(crate) fn literal_cat(e: &Expr) -> Option<Diagnostic> {
    let Kind::App2 { f, .. } = &e.kind else {
        return None;
    };
    if !matches!(&f.kind, Kind::Prim(name) if name == "c_at") {
        return None;
    }
    let numbers = literals(e)?;
    let message = format!(
        "number literals joined with c_at are a vector written side by side: `{}`",
        numbers.join(" ")
    );
    Some(Diagnostic::warning("literal-cat", message).with_span(e.span))
}

/// The numbers of a literal, a strand of literals, or a `c_at` of them,
/// in order; `None` when anything else is in it.
fn literals(e: &Expr) -> Option<Vec<String>> {
    match &e.kind {
        Kind::Lit(n) => Some(vec![number(n)]),
        Kind::Array(items) => items
            .iter()
            .map(literals)
            .collect::<Option<Vec<Vec<String>>>>()
            .map(|v| v.concat()),
        Kind::App2 { f, left, right } if matches!(&f.kind, Kind::Prim(n) if n == "c_at") => {
            Some([literals(left)?, literals(right)?].concat())
        }
        _ => None,
    }
}

fn number(n: &Number) -> String {
    match n {
        Number::Int(i) => i.to_string(),
        Number::Float(x) => format!("{x:?}"),
    }
}
