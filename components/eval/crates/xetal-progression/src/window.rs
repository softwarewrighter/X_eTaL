//! A window on a stored vector (step 265): what `d_rop` and `t_ake`
//! give without copying, so reading one item of the result costs one
//! item. Invisible to the language, as a progression is: a built-in that
//! cannot read it directly is given its items (`items`).

use std::rc::Rc;

use xetal_array::Array;

/// Items `start .. start + len` of the vector `base`.
#[derive(Debug, Clone)]
pub struct View<T> {
    base: Rc<Array<T>>,
    start: usize,
    len: usize,
}

impl<T: Clone> View<T> {
    /// A window on `base`, if it is a vector, the window lies inside it,
    /// and it keeps at least half its items: a window on a little of a
    /// large array would keep the whole alive, so that is copied
    /// instead, and a loop that drops item after item copies only when
    /// half is gone (amortized one item a drop).
    pub fn of(base: &Rc<Array<T>>, start: usize, len: usize) -> Option<Self> {
        let total = base.data().len();
        let inside = base.rank() == 1 && start.checked_add(len)? <= total;
        (inside && len * 2 >= total).then(|| View {
            base: Rc::clone(base),
            start,
            len,
        })
    }

    /// Items `start .. start + len` of this window: a window again
    /// while it keeps half the base (`Ok`), else a copy of just those
    /// items (`Err`); `None` when they are not all inside.
    pub fn window(&self, start: usize, len: usize) -> Option<Result<Self, Array<T>>> {
        if start.checked_add(len)? > self.len {
            return None;
        }
        let from = self.start + start;
        Some(View::of(&self.base, from, len).ok_or_else(|| self.copy(from, len)))
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Item `i`, counted from 0.
    pub fn at(&self, i: usize) -> Option<&T> {
        (i < self.len).then(|| &self.base.data()[self.start + i])
    }

    /// The items, a vector of the base's kind.
    pub fn items(&self) -> Array<T> {
        self.copy(self.start, self.len)
    }

    /// Items `from .. from + len` of the base, a vector of its kind.
    fn copy(&self, from: usize, len: usize) -> Array<T> {
        let data = self.base.data()[from..from + len].to_vec();
        Array::vector(data).with_kind(self.base.kind())
    }
}
