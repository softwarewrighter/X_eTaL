//! `w_ithout` (B22, APL2's dyadic tilde): the major cells of x that are
//! not among the cells of y, in x's order, duplicates kept.

use xetal_array::{Array, ArrayError};
use xetal_base::Diagnostic;
use xetal_value::{Value, as_array, as_vector, to_value};

use crate::compare::{order_cells, rows};

type Out<'a> = Result<Value<'a>, Diagnostic>;

/// `x w_ithout y`: y is read as `i_ndexOf` reads its right argument,
/// cells shaped like a major cell of x (any leading axes), so a vector
/// loses the items found in y and a matrix the rows found among y's
/// rows. The result keeps x's kind when it is empty (T9).
pub(crate) fn without<'a>(x: &Value<'a>, y: &Value<'a>) -> Out<'a> {
    let (xs, ys) = (as_vector(x), as_array(y));
    let cell = xs.shape()[1..].to_vec();
    let lead = ys.rank().checked_sub(cell.len());
    let Some(lead) = lead.filter(|k| ys.shape()[*k..] == cell[..]) else {
        let right = ys.shape().to_vec();
        return Err(ArrayError::Shape { left: cell, right }.into());
    };
    let theirs = ys.shape()[..lead].iter().product::<usize>();
    let cells = rows(&xs);
    let found = found(&cells, ys.data(), cell.iter().product(), theirs);
    let kept: Vec<&[Value<'a>]> = cells
        .into_iter()
        .zip(found)
        .filter_map(|(c, f)| (!f).then_some(c))
        .collect();
    let shape = [&[kept.len()], &cell[..]].concat();
    Ok(to_value(
        Array::new(shape, kept.concat())?.with_kind(xs.kind()),
    ))
}

/// Whether each of `cells` (each `len` items) is among the cells of
/// `ys` (`theirs` cells): hashed for items (ask G10), compared otherwise.
fn found(cells: &[&[Value<'_>]], ys: &[Value<'_>], len: usize, theirs: usize) -> Vec<bool> {
    if len == 0 {
        return vec![theirs > 0; cells.len()];
    }
    if len == 1 {
        let items: Vec<Value<'_>> = cells.iter().map(|c| c[0].clone()).collect();
        if let Some(hit) = crate::hashed::member(&items, ys) {
            return hit;
        }
    }
    let ycells: Vec<&[Value<'_>]> = ys.chunks(len).collect();
    let among = |c: &[Value<'_>]| ycells.iter().any(|t| order_cells(c, t).is_eq());
    cells.iter().map(|c| among(c)).collect()
}
