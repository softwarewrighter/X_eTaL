//! `a c_at b` in place (DS3, X1): when nothing else holds `a`, `b`'s
//! major cells are added at `a`'s end instead of copying both, so n
//! pushes cost O(n). Only where the result keeps `a`'s rank and cell
//! shape; every other case is `c_at`'s own (xetal-struct).

use std::rc::Rc;

use xetal_array::{Array, Kind};
use xetal_base::Diagnostic;
use xetal_value::{Value, as_array};

use crate::amend::settle;

/// Join `b` to the end of `a` in place: `None` when `a` is shared or
/// the join changes `a`'s rank or cells (the caller copies). Nothing
/// here fails, so on `None` `a` is unchanged.
pub fn join_in_place<'a>(a: &mut Value<'a>, b: &Value<'a>) -> Option<Result<(), Diagnostic>> {
    let Value::Array(rc) = a else {
        return None;
    };
    let left = Rc::get_mut(rc)?;
    let cell = left.shape().get(1..)?.to_vec();
    let right = as_array(b);
    let items = cells(&right, &cell, left.rank())?;
    let kind = joined(left, &right);
    left.append_cells(&items);
    let taken = std::mem::replace(left, Array::vector(Vec::new()));
    *left = taken.with_kind(kind);
    settle(left);
    Some(Ok(()))
}

/// `b`'s items as whole cells of shape `cell`, as `c_at` reads it: a
/// scalar is one cell (repeated to its shape), an array of `a`'s rank
/// gives its major cells, one rank less is one cell.
fn cells<'a>(b: &Array<Value<'a>>, cell: &[usize], rank: usize) -> Option<Vec<Value<'a>>> {
    let len: usize = cell.iter().product();
    if len == 0 {
        return None;
    }
    match b.rank() {
        0 => Some(vec![b.data()[0].clone(); len]),
        r if r == rank && &b.shape()[1..] == cell => Some(b.data().to_vec()),
        r if r + 1 == rank && b.shape() == cell => Some(b.data().to_vec()),
        _ => None,
    }
}

/// The kind of `a c_at b` (T9), as `c_at` decides it: the left one's
/// if it has items, else the right one's, unless both are empty and
/// the left is not numbers.
fn joined<T>(a: &Array<T>, b: &Array<T>) -> Kind {
    let left_wins = !a.data().is_empty() || (b.data().is_empty() && a.kind() != Kind::Number);
    if left_wins { a.kind() } else { b.kind() }
}
