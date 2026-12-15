//! Bytes (T12): the bit operations of B34 on a Byte, which never leave
//! 0 to 255 (a right shift is logical, a Byte having no sign), and the
//! checked conversions `i_nt`, `b_yte` and `b_yteWrap`.

use xetal_base::{Diagnostic, Span};
use xetal_value::Value;

use crate::Out;

/// A dyadic bit operation whose right argument is the Byte `x`, if
/// `name` is one: the left is a Byte, or for a shift the Int count.
pub(crate) fn binary<'a>(name: &str, a: &Value<'a>, x: u8, span: Span) -> Option<Out<'a>> {
    let both = |op: fn(u8, u8) -> u8| match a {
        Value::Byte(y) => Ok(Value::Byte(op(*y, x))),
        other => Err(mismatch(other, span)),
    };
    let shifted = |op: fn(u8, u32, Span) -> Result<u8, Diagnostic>| {
        let k = places(crate::int(a, span)?, span)?;
        op(x, k, span).map(Value::Byte)
    };
    Some(match name {
        "b_itAnd" => both(|y, x| y & x),
        "b_itOr" => both(|y, x| y | x),
        "b_itXor" => both(|y, x| y ^ x),
        "s_hiftLeft" => shifted(left),
        "s_hiftLeftWrap" => shifted(|x, k, _| Ok(wide(x, k) as u8)),
        "s_hiftRight" => shifted(|x, k, _| Ok(x.checked_shr(k).unwrap_or(0))),
        _ => return None,
    })
}

/// A monadic Byte built-in, if `name` is one: `b_itNot` on a Byte and
/// the conversions between Byte and Int.
pub(crate) fn unary<'a>(name: &str, a: &Value<'a>, span: Span) -> Option<Out<'a>> {
    Some(match (name, a) {
        ("b_itNot", Value::Byte(x)) => Ok(Value::Byte(!x)),
        ("i_nt", Value::Byte(x)) => Ok(Value::Int(i64::from(*x))),
        ("i_nt", other) => Err(mismatch(other, span)),
        ("b_yte", n) => crate::int(n, span).and_then(|n| checked(n, span)),
        ("b_yteWrap", n) => crate::int(n, span).map(|n| Value::Byte(n.rem_euclid(256) as u8)),
        _ => return None,
    })
}

/// `b_yte n`: n as a Byte, never truncated.
fn checked<'a>(n: i64, span: Span) -> Out<'a> {
    u8::try_from(n).map(Value::Byte).map_err(|_| {
        Diagnostic::new(
            "domain",
            format!("b_yte takes 0 to 255, not {n} (b_yteWrap wraps on purpose)"),
        )
        .with_span(span)
    })
}

/// A Byte's shift count, 0 to 8, or `error[domain]`.
fn places(n: i64, span: Span) -> Result<u32, Diagnostic> {
    match u32::try_from(n) {
        Ok(k) if k <= 8 => Ok(k),
        _ => Err(Diagnostic::new(
            "domain",
            format!("a Byte's shift count is from 0 to 8, not {n}"),
        )
        .with_span(span)),
    }
}

/// x shifted left k places (k at most 8), its bits kept above the top.
fn wide(x: u8, k: u32) -> u16 {
    u16::from(x) << k
}

/// x shifted left k places; an error when a 1 bit is lost.
fn left(x: u8, k: u32, span: Span) -> Result<u8, Diagnostic> {
    u8::try_from(wide(x, k)).map_err(|_| {
        Diagnostic::new(
            "integer-overflow",
            format!("0x{x:02x} shifted left {k} places does not fit a Byte (s_hiftLeftWrap drops the bits)"),
        )
        .with_span(span)
    })
}

/// A Byte met a value of another kind: only an unchecked run gets here.
fn mismatch(other: &Value<'_>, span: Span) -> Diagnostic {
    Diagnostic::new("type-mismatch", format!("expected a Byte, got {other}")).with_span(span)
}
