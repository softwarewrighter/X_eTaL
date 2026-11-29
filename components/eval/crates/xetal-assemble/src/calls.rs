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
