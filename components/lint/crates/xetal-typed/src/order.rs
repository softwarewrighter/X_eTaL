//! `operand-on-right`: a built-in that takes two functions, given one
//! of them on its right. Its functions fill its parameters first to
//! last; as operands the one nearest the name binds first (F9), so
//! `'f 'g c_ompose x` is f (g x), but a function on the right comes
//! after the one on the left, so `('f c_ompose 'g)_ x` is g (f x):
//! the same words, the other order (docs/all-about-functions.md,
//! section 11).

use xetal_base::Diagnostic;
use xetal_ir::{Expr, Item, Kind, Program};

/// The built-ins whose two function parameters may swap with no type
/// error, so the order written decides the meaning.
const TWO_FUNCTIONS: [&str; 3] = ["c_ompose", "t_hen", "i_nner"];

/// Every `operand-on-right` finding in `program`, one per call.
pub(crate) fn operand_on_right(program: &Program) -> Vec<Diagnostic> {
    let mut out: Vec<Diagnostic> = Vec::new();
    for item in &program.items {
        match item {
            Item::Def { value, .. } | Item::Let { value, .. } | Item::Set { value, .. } => {
                visit(value, &mut out)
            }
            Item::Eval(value) => visit(value, &mut out),
        }
    }
    out
}

fn visit(e: &Expr, out: &mut Vec<Diagnostic>) {
    if let Some(d) = finding(e)
        && !out.iter().any(|o| o.span == d.span)
    {
        out.push(d);
    }
    e.children().into_iter().for_each(|c| visit(c, out));
}

/// The finding when `e` applies one of `TWO_FUNCTIONS` and a value
/// filling one of its two function parameters is written to its right.
fn finding(e: &Expr) -> Option<Diagnostic> {
    let (head, args) = spine(e)?;
    let Kind::Prim(name) = &head.kind else {
        return None;
    };
    if !TWO_FUNCTIONS.contains(&name.as_str()) || head.span.end <= head.span.start {
        return None;
    }
    let right = args
        .iter()
        .take(2)
        .find(|a| a.span.start >= head.span.end)?;
    Some(Diagnostic::warning("operand-on-right", message(name)).with_span(right.span))
}

/// The head of nested one-argument applications, and its arguments,
/// first first.
fn spine(mut e: &Expr) -> Option<(&Expr, Vec<&Expr>)> {
    let mut args = Vec::new();
    while let Kind::App(f, x) = &e.kind {
        args.push(x.as_ref());
        e = f;
    }
    args.reverse();
    (!args.is_empty()).then_some((e, args))
}

fn message(name: &str) -> String {
    match name {
        "c_ompose" => "c_ompose is given a function on its right, so the function written \
                       first is applied first: `('f c_ompose 'g)_ x` is g (f x), where the \
                       operand form `'f 'g c_ompose x` is f (g x); write both functions as \
                       operands, the one applied first nearest c_ompose"
            .to_string(),
        "t_hen" => "t_hen is given a function on its right, so the function written \
                    first is applied last: `('f t_hen 'g)_ x` is f (g x), where the \
                    operand form `'f 'g t_hen x` is g (f x); write both functions as \
                    operands, the one applied first farthest from t_hen"
            .to_string(),
        _ => format!(
            "{name} is given a function on its right, so its functions fill its parameters \
             in the order written, the reverse of the operand form `'f 'g {name}`, where the \
             operand nearest the name binds first; write both functions as operands"
        ),
    }
}
