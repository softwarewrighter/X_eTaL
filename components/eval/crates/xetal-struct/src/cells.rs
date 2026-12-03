//! Major cells: select, first, replicate, and joining along the
//! leading axis.

use xetal_array::{Array, ArrayError, Kind, size};
use xetal_base::Diagnostic;

/// Items in one major cell of `a` (rank 1 or more).
pub(crate) fn cell_len<T>(a: &Array<T>) -> usize {
    a.shape()[1..].iter().product()
}

/// The major cells of `a` at 1-origin `indices`; the result has the
/// shape of `indices` followed by the cell shape.
pub fn select<T: Clone>(indices: &Array<i64>, a: &Array<T>) -> Result<Array<T>, ArrayError> {
    let (len, cell) = (a.shape()[0], cell_len(a));
    let mut data = Vec::with_capacity(indices.data().len() * cell);
    for &index in indices.data() {
        let at = usize::try_from(index)
            .ok()
            .filter(|i| (1..=len).contains(i))
            .ok_or(ArrayError::Index { index, len })?;
        data.extend_from_slice(&a.data()[(at - 1) * cell..at * cell]);
    }
    Ok(Array::new([indices.shape(), &a.shape()[1..]].concat(), data)?.with_kind(a.kind()))
}

/// Each major cell of `a` repeated `counts` times, in order (B11);
/// one count per cell.
pub fn replicate<T: Clone>(counts: &[usize], a: &Array<T>) -> Result<Array<T>, ArrayError> {
    let (len, cell) = (a.shape()[0], cell_len(a));
    if counts.len() != len {
        return Err(ArrayError::Shape {
            left: vec![counts.len()],
            right: a.shape().to_vec(),
        });
    }
    let mut shape = a.shape().to_vec();
    shape[0] = counts
        .iter()
        .try_fold(0usize, |n, k| n.checked_add(*k))
        .ok_or(ArrayError::TooLarge)?;
    size(&shape)?;
    let mut data = Vec::new();
    for (i, k) in counts.iter().enumerate() {
        for _ in 0..*k {
            data.extend_from_slice(&a.data()[i * cell..(i + 1) * cell]);
        }
    }
    Ok(Array::new(shape, data)?.with_kind(a.kind()))
}

/// The first major cell; an empty array has none (no fill, B10).
pub fn first<T: Clone>(a: &Array<T>) -> Result<Array<T>, ArrayError> {
    if a.shape()[0] == 0 {
        return Err(ArrayError::Empty);
    }
    Ok(Array::new(a.shape()[1..].to_vec(), a.data()[..cell_len(a)].to_vec())?.with_kind(a.kind()))
}

/// Join along the leading axis (B10): an argument one rank lower than
/// the other is a single major cell; the cell shapes must match.
pub fn cat<T: Clone>(a: &Array<T>, b: &Array<T>) -> Result<Array<T>, ArrayError> {
    let rank = a.rank().max(b.rank()).max(1);
    let cells = |x: &Array<T>| match rank - x.rank() {
        0 => Some((x.shape()[0], x.shape()[1..].to_vec())),
        1 => Some((1, x.shape().to_vec())),
        _ => None,
    };
    match (cells(a), cells(b)) {
        // The kind of the one that has items (T9); of two empties, the
        // one that is not numbers, so "" c_at e is text either way round.
        (Some((na, ca)), Some((nb, cb))) if ca == cb => Ok(Array::new(
            [&[na + nb], &ca[..]].concat(),
            [a.data(), b.data()].concat(),
        )?
        .with_kind(joined_kind(a, b))),
        _ => Err(ArrayError::Shape {
            left: a.shape().to_vec(),
            right: b.shape().to_vec(),
        }),
    }
}

/// A retrieval's error (A11): an empty array has no element to give,
/// and fill is never substituted, so the message names no fill.
pub(crate) fn retrieved(e: ArrayError) -> Diagnostic {
    match e {
        ArrayError::Empty => Diagnostic::new(
            "empty",
            "the array is empty: it has no first item to retrieve",
        ),
        other => other.into(),
    }
}

/// The kind of `a c_at b` (T9): the left one's if it has items, else
/// the right one's, unless both are empty and the left is not numbers.
fn joined_kind<T>(a: &Array<T>, b: &Array<T>) -> Kind {
    let left_wins = !a.data().is_empty() || (b.data().is_empty() && a.kind() != Kind::Number);
    if left_wins { a.kind() } else { b.kind() }
}
