//! `[]X_READ` and `[]X_SHOW` (X26): `.xtln` in memory, a value read
//! from a text and written as one, with no file.

use xetal_base::Diagnostic;
use xetal_value::Value;
use xetal_xtln::Ty;
use xetal_xtln_value::{example_ty, from_value};

use crate::get::checked;
use crate::place::{fail, text, typed};

/// `text []X_READ example`: the one value the text holds, read as
/// `[]X_GET` reads an entry (its type, the example's shape and names).
pub(crate) fn read<'a>(left: &Value<'a>, example: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let (place, ty) = typed(left, matches!(left, Value::Tuple(_)));
    let src = text(place).ok_or_else(|| {
        fail(
            "domain",
            "[]X_READ reads a text: a value as .xtln writes it",
        )
    })?;
    let data = xetal_xtln::read_value(&src).map_err(|e| {
        fail(
            "xtln",
            format!("[]X_READ: line {}: {}", e.line(&src), e.message),
        )
    })?;
    checked(&data, example, ty, "the text")
        .map_err(|why| fail("xtln-type", format!("[]X_READ: {why}")))
}

/// `[]X_SHOW value`: the canonical text `[]X_PUT` writes for the value.
/// Type-checked, the program passes `e_nclose (value, "type")`, which no
/// data is (`.xtln` has no box holding a tuple).
pub(crate) fn show<'a>(arg: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let here = |why: String| fail("xtln-type", format!("[]X_SHOW: {why}"));
    let (value, ty) = marked(arg);
    let ty = match ty {
        Some(t) => t,
        None => example_ty(value).map_err(|w| here(format!("run untyped: {w}")))?,
    };
    let data = from_value(value, &ty).map_err(here)?;
    let form = xetal_xtln::form(&data).map_err(|e| fail("xtln", format!("[]X_SHOW: {e}")))?;
    Ok(xetal_value::text(&form))
}

/// The value and the type the program gave it, when it gave one.
fn marked<'v, 'a>(arg: &'v Value<'a>) -> (&'v Value<'a>, Option<Ty>) {
    match arg {
        Value::Boxed(b) => match &**b {
            Value::Tuple(ps) if ps.len() == 2 => (&ps[0], text(&ps[1]).and_then(|t| Ty::parse(&t))),
            _ => (arg, None),
        },
        _ => (arg, None),
    }
}
