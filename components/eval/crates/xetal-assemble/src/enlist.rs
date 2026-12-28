//! `e_nlist` (B23, APL2's monadic epsilon): the items of every box,
//! raveled and joined into one vector.

use std::rc::Rc;

use xetal_array::{Array, Kind};
use xetal_base::Diagnostic;
use xetal_value::{Value, as_array, to_value};

/// `e_nlist v`: one level of boxing removed (depth is static, A7). The
/// boxes' kind is kept even when they are all empty (T9); with no boxes
/// at all the result is an empty number vector, as `m_ix` gives.
pub fn enlist<'a>(x: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let boxes = as_array(x);
    let parts = boxes
        .data()
        .iter()
        .map(opened)
        .collect::<Result<Vec<_>, _>>()?;
    let kind = parts
        .iter()
        .map(|p| p.kind())
        .find(|k| *k != Kind::Number)
        .unwrap_or(Kind::Number);
    // The length first, so each item is copied once.
    let mut data = Vec::with_capacity(parts.iter().map(|p| p.data().len()).sum());
    for part in &parts {
        data.extend_from_slice(part.data());
    }
    Ok(to_value(Array::vector(data).with_kind(kind)))
}

/// What one box holds, shared, not copied.
fn opened<'a>(v: &Value<'a>) -> Result<Rc<Array<Value<'a>>>, Diagnostic> {
    match v {
        Value::Boxed(inner) => Ok(as_array(inner)),
        _ => Err(Diagnostic::new(
            "type",
            format!("e_nlist takes boxes, got {v}"),
        )),
    }
}
