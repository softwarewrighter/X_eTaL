//! The read-only system values (QD2).

use xetal_array::Array;
use xetal_base::Diagnostic;
use xetal_value::{Value, to_value};

/// A Char vector of `s`.
pub(crate) fn text<'a>(s: &str) -> Value<'a> {
    xetal_value::text(s)
}

/// `[]AV`: every character, ASCII 0 to 127 (source is ASCII).
pub(crate) fn atomic<'a>() -> Value<'a> {
    to_value(Array::vector(
        (0u8..128).map(|b| Value::Char(char::from(b))).collect(),
    ))
}

/// `[]ARGS`: the program's arguments (QD10), each a boxed text.
pub(crate) fn args<'a>() -> Value<'a> {
    to_value(Array::vector(
        xetal_store::args()
            .iter()
            .map(|w| Value::Boxed(std::rc::Rc::new(text(w))))
            .collect(),
    ))
}

/// `[]ENV`: the environment (QD11), a row for each variable in name
/// order, its name and its value, each a boxed text.
pub(crate) fn env<'a>() -> Result<Value<'a>, Diagnostic> {
    let vars = variables();
    let boxed = |s: &String| Value::Boxed(std::rc::Rc::new(text(s)));
    let cells = vars.iter().flat_map(|(k, v)| [boxed(k), boxed(v)]);
    Array::new(vec![vars.len(), 2], cells.collect())
        .map(|m| to_value(m.with_kind(xetal_array::Kind::Box)))
        .map_err(|e| Diagnostic::new("internal", format!("[]ENV: {e:?}")))
}

/// The environment's variables by name; one whose name or value is not
/// UTF-8 is left out, and a host without an environment (the browser)
/// has none.
fn variables() -> Vec<(String, String)> {
    let mut vars: Vec<(String, String)> = match cfg!(target_arch = "wasm32") {
        true => Vec::new(),
        false => std::env::vars_os()
            .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
            .collect(),
    };
    vars.sort();
    vars
}
