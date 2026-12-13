//! Pure conversions between runtime values and generic arrays.

use std::rc::Rc;

use xetal_array::{Array, Kind};

use crate::Value;

/// A value as an array: a scalar is rank 0 (one item). A stored
/// array is shared, not copied (DS4): reading one item of it costs
/// one item, whatever its length; a caller that changes the array
/// takes its own copy (`Rc::unwrap_or_clone`).
pub fn as_array<'a>(v: &Value<'a>) -> Rc<Array<Value<'a>>> {
    match v {
        Value::Array(a) => Rc::clone(a),
        Value::Range(p) => Rc::new(range_array(p).unwrap_or_else(|_| Array::vector(Vec::new()))),
        Value::View(v) => Rc::new(v.items()),
        s => Rc::new(Array::scalar(s.clone()).with_kind(kind_of(s))),
    }
}

/// The kind of a scalar (T9): a character, a box, or a number.
pub fn kind_of(v: &Value<'_>) -> Kind {
    match v {
        Value::Char(_) => Kind::Char,
        Value::Byte(_) => Kind::Byte,
        Value::Boxed(_) | Value::Array(_) | Value::Range(_) | Value::View(_) => Kind::Box,
        _ => Kind::Number,
    }
}

/// A value as something with a leading axis: a scalar is a 1-vector.
/// Shared, not copied, as `as_array`.
pub fn as_vector<'a>(v: &Value<'a>) -> Rc<Array<Value<'a>>> {
    match v {
        Value::Array(a) => Rc::clone(a),
        Value::Range(p) => Rc::new(range_array(p).unwrap_or_else(|_| Array::vector(Vec::new()))),
        Value::View(v) => Rc::new(v.items()),
        s => Rc::new(Array::vector(vec![s.clone()]).with_kind(kind_of(s))),
    }
}

/// An array as a value: rank 0 is its one item, a scalar. An array
/// with items takes its kind from them (T9), so one built without a
/// kind (a text made from a string) still keeps it once a primitive
/// empties it.
pub fn to_value(a: Array<Value<'_>>) -> Value<'_> {
    match (a.rank(), a.data().first()) {
        (0, Some(item)) => item.clone(),
        (_, Some(item)) if a.kind() == Kind::Number => {
            let kind = kind_of(item);
            Value::Array(Rc::new(a.with_kind(kind)))
        }
        _ => Value::Array(Rc::new(a)),
    }
}

/// The major cells of `x` (a scalar is one cell), and their shape.
pub fn major_cells<'a>(x: &Value<'a>) -> (Vec<Value<'a>>, Vec<usize>) {
    let a = as_vector(x);
    let shape = a.shape()[1..].to_vec();
    let len = shape.iter().product::<usize>();
    let cells = (0..a.shape()[0])
        .map(|i| to_value(cell(&shape, &a.data()[i * len..(i + 1) * len])))
        .collect();
    (cells, shape)
}

/// One cell's items as an array of `shape`.
fn cell<'a>(shape: &[usize], items: &[Value<'a>]) -> Array<Value<'a>> {
    match Array::new(shape.to_vec(), items.to_vec()) {
        Ok(a) => a,
        Err(_) => Array::vector(items.to_vec()),
    }
}

/// A range's items as an Int vector (step 202), if an array may hold them.
pub fn range_array<'a>(
    p: &xetal_progression::Progression,
) -> Result<Array<Value<'a>>, xetal_array::ArrayError> {
    Ok(Array::vector(
        p.items()?.into_iter().map(Value::Int).collect(),
    ))
}
