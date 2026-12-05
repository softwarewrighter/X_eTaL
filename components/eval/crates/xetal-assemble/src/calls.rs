//! Dispatch: the assembling built-ins on runtime values.

use xetal_base::Diagnostic;
use xetal_value::Value;

use crate::{amend, enlist, glyphs, mix};

/// Call the assembling built-in `name`, if it is one: `a_mend`, `m_ix`,
/// `e_nlist` or `g_lyphs`.
pub fn call<'a>(name: &str, args: &[Value<'a>]) -> Option<Result<Value<'a>, Diagnostic>> {
    Some(match (name, args) {
        ("a_mend", [s, pv]) => amend(s, pv),
        ("m_ix", [x]) => mix(x),
        ("e_nlist", [x]) => enlist(x),
        ("g_lyphs", [x]) => glyphs(x),
        _ => return None,
    })
}

/// `a_mend` or `c_at` changing their left argument in place when
/// nothing else holds it (DS3, X1): its value, or `None` when the call
/// is not one of them or the array is shared (the caller copies).
pub fn in_place<'a>(
    name: &str,
    args: &mut [Value<'a>],
    span: xetal_base::Span,
) -> Option<Result<Value<'a>, Diagnostic>> {
    let [a, b] = args else {
        return None;
    };
    let done = match name {
        "a_mend" => crate::amend_in_place(a, b)?,
        "c_at" => crate::join_in_place(a, b)?,
        _ => return None,
    };
    Some(match done {
        Ok(()) => Ok(std::mem::replace(a, Value::Unit)),
        Err(d) if d.span.is_none() => Err(d.with_span(span)),
        Err(d) => Err(d),
    })
}
