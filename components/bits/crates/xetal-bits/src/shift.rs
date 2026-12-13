//! Shifts by n places, n from 0 to 64: the count is the left argument,
//! the Int shifted the right one (`3 s_hiftLeft 1` is 8).

use xetal_base::{Diagnostic, Span};

/// The count as a number of places, or `error[domain]`.
fn places(n: i64, span: Span) -> Result<u32, Diagnostic> {
    match u32::try_from(n) {
        Ok(k) if k <= 64 => Ok(k),
        _ => Err(
            Diagnostic::new("domain", format!("a shift count is from 0 to 64, not {n}"))
                .with_span(span),
        ),
    }
}

/// x shifted left n places; an error when a 1 bit, or the sign, is lost.
pub(crate) fn left(n: i64, x: i64, span: Span) -> Result<i64, Diagnostic> {
    let r = left_wrap(n, x, span)?;
    let back = right(n, r, span)?;
    match back == x {
        true => Ok(r),
        false => Err(Diagnostic::new(
            "integer-overflow",
            format!(
                "{x} shifted left {n} places does not fit an Int (s_hiftLeftWrap drops the bits)"
            ),
        )
        .with_span(span)),
    }
}

/// x shifted left n places, the bits past the top dropped.
pub(crate) fn left_wrap(n: i64, x: i64, span: Span) -> Result<i64, Diagnostic> {
    let k = places(n, span)?;
    Ok(x.checked_shl(k).unwrap_or(0))
}

/// x shifted right n places, the sign copied in from the top.
pub(crate) fn right(n: i64, x: i64, span: Span) -> Result<i64, Diagnostic> {
    let k = places(n, span)?;
    Ok(x.checked_shr(k).unwrap_or(if x < 0 { -1 } else { 0 }))
}
