//! A value as the array viewer takes it (`xetal-arrayview`): its shape
//! and its items as they print, with their numbers for colors.

use xetal_arrayview::Cells;
use xetal_value::{Value, as_array};

/// An array (or a range, or a scalar) as cells; none for a tuple, a
/// box or a function, which have no grid of their own.
pub fn cells(v: &Value) -> Option<Cells> {
    if matches!(
        v,
        Value::Tuple(_) | Value::Boxed(_) | Value::Closure(_) | Value::Prim(_)
    ) {
        return None;
    }
    let a = as_array(v);
    let items = a.data().iter().map(item).collect();
    let numbers = a.data().iter().map(number).collect();
    Some(Cells {
        shape: a.shape().to_vec(),
        items,
        numbers,
    })
}

/// An item as it prints; a box or a nested value as a mark.
fn item(v: &Value) -> String {
    match v {
        Value::Boxed(_) => "[box]".into(),
        Value::Array(_) | Value::Tuple(_) => "[...]".into(),
        other => other.to_string(),
    }
}

/// An item's number, for colors by magnitude.
fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Int(i) => Some(*i as f64),
        Value::Float(x) => Some(*x),
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }
}
