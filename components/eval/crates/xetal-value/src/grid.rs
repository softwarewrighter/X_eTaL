//! A runtime value as a display grid (`xetal-grid`): element type,
//! shape and formatted items.

use xetal_grid::Grid;

use crate::{Value, as_array};

/// The type name of a scalar item.
fn kind(v: &Value<'_>) -> &'static str {
    match v {
        Value::Int(_) => "Int",
        Value::Float(_) => "Float",
        Value::Bool(_) => "Bool",
        Value::Char(_) => "Char",
        Value::Byte(_) => "Byte",
        Value::Tag(ty, _) => ty,
        Value::Unit => "Unit",
        Value::Array(_) => "Array",
        Value::Range(_) | Value::View(_) => "Array",
        Value::Boxed(_) => "Box",
        Value::Closure(_) | Value::Prim(_) => "function",
        Value::Error(_) => "Error",
        Value::Event(_) => "Event",
        Value::Outcome(_) => "Outcome",
        Value::Tuple(_) => "Tuple",
    }
}

/// `v` for display.
pub fn grid(v: &Value<'_>) -> Grid {
    let a = as_array(v);
    Grid {
        kind: a.data().first().map_or("", kind).to_string(),
        shape: a.shape().to_vec(),
        items: a.data().iter().map(ToString::to_string).collect(),
    }
}
