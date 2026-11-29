//! `e_nlist` (B23, APL2's monadic epsilon): the items of every box,
//! raveled and joined into one vector.

use xetal_array::{Array, Kind};
use xetal_base::Diagnostic;
use xetal_value::{Value, as_array, to_value};

/// `e_nlist v`: one level of boxing removed (depth is static, A7). The
/// boxes' kind is kept even when they are all empty (T9); with no boxes
/// at all the result is an empty number vector, as `m_ix` gives.
pub fn enlist<'a>(x: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let mut data = Vec::new();
    let mut kind = Kind::Number;
    for v in as_array(x).data() {
        let Value::Boxed(inner) = v else {
            let message = format!("e_nlist takes boxes, got {v}");
            return Err(Diagnostic::new("type", message));
        };
        let items = as_array(inner);
        if kind == Kind::Number {
            kind = items.kind();
        }
        data.extend_from_slice(items.data());
    }
    Ok(to_value(Array::vector(data).with_kind(kind)))
}
