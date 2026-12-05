//! `s a_mend (p, v)` (A8): a new array, s with its major cells at the
//! 1-origin positions p replaced by v's cells in order, or by v itself
//! when it is a single cell. An array nothing else holds is changed in
//! place instead of copied (DS3, X1): the value is the same.

use std::rc::Rc;

use xetal_array::{Array, ArrayError, Kind};
use xetal_base::Diagnostic;
use xetal_value::Value;

use xetal_value::{as_array, as_vector, kind_of, to_value};

/// Amend `s` by the tuple `pv` of positions and values.
pub fn amend<'a>(s: &Value<'a>, pv: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let mut a = Rc::unwrap_or_clone(as_vector(s));
    amend_array(&mut a, pv)?;
    Ok(to_value(a))
}

/// Amend `s` in place when it is an array nothing else holds: `None`
/// when it is shared (or not an array), so the caller copies. On an
/// error `s` is unchanged: every position is checked before any write.
pub fn amend_in_place<'a>(s: &mut Value<'a>, pv: &Value<'a>) -> Option<Result<(), Diagnostic>> {
    let Value::Array(rc) = s else {
        return None;
    };
    let a = Rc::get_mut(rc).filter(|a| a.rank() > 0)?;
    Some(amend_array(a, pv).map(|()| settle(a)))
}

/// The writes, on an array of rank 1 or more.
fn amend_array<'a>(a: &mut Array<Value<'a>>, pv: &Value<'a>) -> Result<(), Diagnostic> {
    let Value::Tuple(parts) = pv else {
        return Err(Diagnostic::new("type", "a_mend takes (positions, values)"));
    };
    let [p, v] = &parts[..] else {
        return Err(Diagnostic::new("type", "a_mend takes (positions, values)"));
    };
    let (at, v) = (ints(p)?, as_array(v));
    let (n, cell) = (a.shape()[0], a.shape()[1..].to_vec());
    let len: usize = cell.iter().product();
    let one = v.shape() == cell;
    if !one && v.shape() != [&[at.data().len()], &cell[..]].concat() {
        let left = [&[at.data().len()], &cell[..]].concat();
        let right = v.shape().to_vec();
        return Err(ArrayError::Shape { left, right }.into());
    }
    if let Some(&i) = at.data().iter().find(|&&i| i < 1 || i as usize > n) {
        return Err(ArrayError::Index { index: i, len: n }.into());
    }
    let data = a.data_mut();
    for (k, &i) in at.data().iter().enumerate() {
        let from = if one { 0 } else { k * len };
        let to = (i as usize - 1) * len;
        data[to..to + len].clone_from_slice(&v.data()[from..from + len]);
    }
    Ok(())
}

/// An array changed in place takes its kind from its items, as
/// `to_value` gives a new one (T9).
pub(crate) fn settle(a: &mut Array<Value<'_>>) {
    if let Some(item) = a.data().first()
        && a.kind() == Kind::Number
    {
        let kind = kind_of(item);
        let taken = std::mem::replace(a, Array::vector(Vec::new()));
        *a = taken.with_kind(kind);
    }
}

/// Integers (a Bool counts as 1 or 0), keeping the shape.
fn ints(v: &Value<'_>) -> Result<Array<i64>, Diagnostic> {
    as_array(v).map(|x| match x {
        Value::Int(i) => Ok(*i),
        Value::Bool(b) => Ok(i64::from(*b)),
        other => Err(Diagnostic::new(
            "not-an-integer",
            format!("expected integers, got {other}"),
        )),
    })
}
