//! The checked cuts and the index check (D242): t_akeExact and
//! d_ropExact fail past the end instead of padding or emptying, and
//! i_nBounds? says which indices s_elect would find.

use xetal_array::Array;
use xetal_base::Diagnostic;
use xetal_value::Value;

use crate::calls::count;
use crate::values::{as_vector, ints, to_value};
use crate::{drop, take};

type Out<'a> = Result<Value<'a>, Diagnostic>;

/// Call `name` if it is one of the checked built-ins.
pub(crate) fn call<'a>(name: &str, args: &[Value<'a>]) -> Option<Out<'a>> {
    let result = match (name, args) {
        ("t_akeExact", [n, x]) => count(n).and_then(|k| {
            let a = as_vector(x);
            exact(name, k, &a)?;
            Ok(to_value(take(k, &a, None)?))
        }),
        ("d_ropExact", [n, x]) => count(n).and_then(|k| {
            let a = as_vector(x);
            exact(name, k, &a)?;
            Ok(to_value(drop(k, &a)))
        }),
        ("i_nBounds?", [i, x]) => ints(i).map(|i| to_value(in_bounds(&i, &as_vector(x)))),
        _ => return None,
    };
    Some(result)
}

/// Ok when `n` major cells (from either end) fit in `a`; past
/// the end is an error naming the built-in, never padding or an empty
/// result (D242: t_akeExact, d_ropExact).
fn exact<T>(name: &str, n: i64, a: &Array<T>) -> Result<(), Diagnostic> {
    let len = a.shape()[0];
    if usize::try_from(n.unsigned_abs()).is_ok_and(|k| k <= len) {
        return Ok(());
    }
    Err(Diagnostic::new(
        "index",
        format!(
            "{n} {name}: the array has {len} major cells, not {}",
            n.unsigned_abs()
        ),
    )
    .with_help(format!(
        "{name} never cuts past the end; t_ake pads and d_rop empties, if that is what is meant"
    )))
}

/// 1 for each 1-origin index that s_elect would find among the major
/// cells of `a`, else 0; the result has the shape of `indices` (D242:
/// i_nBounds?).
fn in_bounds<'a, T>(indices: &Array<i64>, a: &Array<T>) -> Array<Value<'a>> {
    let len = a.shape()[0];
    let data = indices
        .data()
        .iter()
        .map(|&i| Value::Bool(usize::try_from(i).is_ok_and(|i| (1..=len).contains(&i))))
        .collect();
    Array::new(indices.shape().to_vec(), data).unwrap_or_else(|_| unreachable!("same shape"))
}
