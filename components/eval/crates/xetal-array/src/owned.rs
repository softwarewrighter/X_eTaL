//! Changing an array that nothing else holds (DS3, X1): its items
//! written in place, major cells added at its end. The storage grows as
//! a `Vec` does, geometrically, so n appends cost O(n) in all.

use crate::Array;

impl<T> Array<T> {
    /// The items, to write in place (the shape stays as it is).
    pub fn data_mut(&mut self) -> &mut [T] {
        &mut self.data
    }

    /// `items`, whole major cells, added after the last major cell: the
    /// caller checks that `items` is a whole number of cells.
    pub fn append_cells(&mut self, items: &[T])
    where
        T: Clone,
    {
        let cell: usize = self.shape[1..].iter().product();
        if let Some(n) = self.shape.first_mut() {
            *n += items.len().checked_div(cell).unwrap_or(0);
        }
        self.data.extend_from_slice(items);
    }
}
