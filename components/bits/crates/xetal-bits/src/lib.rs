//! Bitwise operations on the 64-bit two's-complement Int (B34):
//! `b_itAnd`, `b_itOr`, `b_itXor`, `b_itNot`, and shifts, `n s_hiftLeft
//! x` (an error when a 1 bit or the sign would be lost), `n
//! s_hiftLeftWrap x` (those bits dropped on purpose) and `n s_hiftRight
//! x` (arithmetic: the sign kept). On a Byte (T12) the same names stay
//! in 0 to 255, and `i_nt`, `b_yte` and `b_yteWrap` convert between
//! Byte and Int (module `byte`). Each works on scalars; the caller
//! lifts it over arrays as it does `+`.

mod byte;
mod shift;

use xetal_base::{Diagnostic, Span};
use xetal_value::Value;

type Out<'a> = Result<Value<'a>, Diagnostic>;

/// A dyadic bit operation on two scalars, if `name` is one.
pub fn binary<'a>(name: &str, a: &Value<'a>, b: &Value<'a>, span: Span) -> Option<Out<'a>> {
    if let Value::Byte(x) = b {
        return byte::binary(name, a, *x, span);
    }
    let op: fn(i64, i64, Span) -> Result<i64, Diagnostic> = match name {
        "b_itAnd" => |x, y, _| Ok(x & y),
        "b_itOr" => |x, y, _| Ok(x | y),
        "b_itXor" => |x, y, _| Ok(x ^ y),
        "s_hiftLeft" => shift::left,
        "s_hiftLeftWrap" => shift::left_wrap,
        "s_hiftRight" => shift::right,
        _ => return None,
    };
    Some((|| Ok(Value::Int(op(int(a, span)?, int(b, span)?, span)?)))())
}

/// `b_itNot x`, every bit of x flipped, or a conversion between Byte
/// and Int, if `name` is one.
pub fn unary<'a>(name: &str, a: &Value<'a>, span: Span) -> Option<Out<'a>> {
    byte::unary(name, a, span)
        .or_else(|| (name == "b_itNot").then(|| int(a, span).map(|x| Value::Int(!x))))
}

/// An Int; a truth value is 0 or 1, as a comparison used as a number
/// is an Int (T1, T5). An unchecked run may give anything else.
fn int(v: &Value<'_>, span: Span) -> Result<i64, Diagnostic> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Bool(b) => Ok(i64::from(*b)),
        other => Err(Diagnostic::new(
            "type-mismatch",
            format!("a bit operation needs an Int, got {other}"),
        )
        .with_span(span)),
    }
}
