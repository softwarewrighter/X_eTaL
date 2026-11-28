//! An array as the viewer sees it, and the window onto its rows and
//! columns.

/// An array: its shape, its items in row-major order as they print,
/// and each item's number when it has one (for colors by magnitude).
#[derive(Debug, Clone, PartialEq)]
pub struct Cells {
    pub shape: Vec<usize>,
    pub items: Vec<String>,
    pub numbers: Vec<Option<f64>>,
}

/// The part of a matrix shown: the first row and column, and how many
/// of each (a page).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub top: usize,
    pub left: usize,
    pub rows: usize,
    pub cols: usize,
}

impl Default for Window {
    fn default() -> Self {
        Window {
            top: 0,
            left: 0,
            rows: 20,
            cols: 10,
        }
    }
}

impl Window {
    /// The rows and columns shown of a `rows` by `cols` matrix, moved in
    /// so the window never starts past the end.
    pub fn over(
        &self,
        rows: usize,
        cols: usize,
    ) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
        let top = self.top.min(rows.saturating_sub(1));
        let left = self.left.min(cols.saturating_sub(1));
        let r = top..(top + self.rows.max(1)).min(rows);
        let c = left..(left + self.cols.max(1)).min(cols);
        (r, c)
    }
}

impl Cells {
    /// Items as text with no numbers (characters, boxes).
    pub fn text(shape: Vec<usize>, items: Vec<String>) -> Self {
        let numbers = vec![None; items.len()];
        Cells {
            shape,
            items,
            numbers,
        }
    }

    /// The array as a matrix: a scalar is 1 by 1, a vector one row.
    pub fn matrix(&self) -> (usize, usize) {
        match self.shape.as_slice() {
            [] => (1, 1),
            [n] => (1, *n),
            [r, c] => (*r, *c),
            more => (
                more[..more.len() - 1].iter().product(),
                more[more.len() - 1],
            ),
        }
    }

    /// The array with axis `axis` fixed at `index` (one rank less);
    /// none when either is out of range.
    pub fn fix(&self, axis: usize, index: usize) -> Option<Cells> {
        let n = *self.shape.get(axis)?;
        (index < n).then_some(())?;
        let inner: usize = self.shape[axis + 1..].iter().product();
        let outer: usize = self.shape[..axis].iter().product();
        let picks = (0..outer).flat_map(|o| (0..inner).map(move |i| (o * n + index) * inner + i));
        let (mut items, mut numbers) = (Vec::new(), Vec::new());
        for k in picks {
            items.push(self.items[k].clone());
            numbers.push(self.numbers[k]);
        }
        let mut shape = self.shape.clone();
        shape.remove(axis);
        Some(Cells {
            shape,
            items,
            numbers,
        })
    }

    /// The lowest and highest number, when there is one.
    pub fn range(&self) -> Option<(f64, f64)> {
        let ns = self.numbers.iter().flatten().filter(|x| x.is_finite());
        ns.fold(None, |r, &x| {
            Some(r.map_or((x, x), |(lo, hi): (f64, f64)| (lo.min(x), hi.max(x))))
        })
    }
}
