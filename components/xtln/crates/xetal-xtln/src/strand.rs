//! Strands: numbers side by side (and `= n` for Bools, `r_eshape` for a
//! shape), and strings side by side.

use xetal_base::Span;
use xetal_token::{Number, TokenKind};
use xetal_xtln_data::{Array, Atom, Data, Ty};

use crate::ReadError;
use crate::cursor::Parser;

impl Parser<'_, '_, '_> {
    /// Numbers side by side, then maybe `= n` or `r_eshape value`.
    pub fn numbers(&mut self) -> Result<Data, ReadError> {
        let start = self.here();
        let mut nums = Vec::new();
        while let Some(TokenKind::Num(n)) = self.peek_at(0) {
            nums.push(*n);
            self.bump();
        }
        if self.is_func_at(0, "r_eshape") {
            return self.reshape(&nums, start);
        }
        if matches!(
            self.peek_at(0),
            Some(TokenKind::Sym(xetal_token::Symbol::Eq))
        ) {
            return self.bools(&nums);
        }
        self.budget.take(nums.len(), start)?;
        let float = nums.iter().any(|n| matches!(n, Number::Float(_)));
        let items: Vec<Atom> = nums
            .iter()
            .map(|n| match *n {
                Number::Int(i) if float => Atom::Float(i as f64),
                Number::Int(i) => Atom::Int(i),
                Number::Float(x) => Atom::Float(x),
            })
            .collect();
        Ok(one_or_vector(
            if float { Ty::Float } else { Ty::Int },
            items,
        ))
    }

    /// `numbers = n`: each number compared with n, as Bools.
    fn bools(&mut self, nums: &[Number]) -> Result<Data, ReadError> {
        self.bump();
        let at = self.here();
        let Some(TokenKind::Num(rhs)) = self.peek_at(0) else {
            return Err(ReadError::new("`=` takes one number on its right", at));
        };
        let rhs = *rhs;
        self.bump();
        if matches!(self.peek_at(0), Some(TokenKind::Num(_))) {
            return Err(ReadError::new("`=` takes one number on its right", at));
        }
        self.budget.take(nums.len(), at)?;
        let items = nums.iter().map(|n| Atom::Bool(same(*n, rhs))).collect();
        Ok(one_or_vector(Ty::Bool, items))
    }

    /// `shape r_eshape value`: the value's items, exactly as many as the
    /// shape holds (never repeated), or none for an empty shape.
    fn reshape(&mut self, nums: &[Number], start: Span) -> Result<Data, ReadError> {
        let shape = shape(nums, start)?;
        let count = shape.iter().try_fold(1usize, |a, n| a.checked_mul(*n));
        let count = count.ok_or_else(|| ReadError::new("a shape too large to hold", start))?;
        self.budget.take(count, start)?;
        self.bump();
        let at = self.here();
        let (ty, items) = match self.value()? {
            Data::Scalar(a) => (a.ty(), vec![a]),
            Data::Array(a) => (a.ty, a.items),
            Data::Tuple(_) => {
                return Err(ReadError::new("`r_eshape` takes an array, not a tuple", at));
            }
        };
        if count > 0 && items.len() != count {
            let message = format!(
                "`r_eshape` takes as many items as its shape holds, {count}, not {} (the reader never repeats items)",
                items.len()
            );
            return Err(ReadError::new(message, at));
        }
        let items = if count == 0 { Vec::new() } else { items };
        Ok(Data::Array(Array { ty, shape, items }))
    }

    /// Strings side by side: one is a text, more are boxes of texts.
    pub fn strings(&mut self) -> Result<Data, ReadError> {
        let start = self.here();
        let mut texts: Vec<Data> = Vec::new();
        while let Some(TokenKind::Str(s)) = self.peek_at(0) {
            self.budget.take(s.chars().count().max(1), start)?;
            texts.push(Data::text(s));
            self.bump();
        }
        if texts.len() == 1 {
            return Ok(texts.remove(0));
        }
        let items = texts.into_iter().map(|t| Atom::Box(Box::new(t))).collect();
        Ok(Data::Array(Array::vector(
            Ty::Box(Box::new(Ty::Char)),
            items,
        )))
    }
}

/// A shape: counts, Ints of 0 or more.
fn shape(nums: &[Number], at: Span) -> Result<Vec<usize>, ReadError> {
    nums.iter()
        .map(|n| match n {
            Number::Int(i) if *i >= 0 => {
                usize::try_from(*i).map_err(|_| ReadError::new("a shape too large", at))
            }
            _ => Err(ReadError::new("a shape is counts: Ints of 0 or more", at)),
        })
        .collect()
}

/// Whether two numbers are equal, as X_eTaL's `=` compares them.
fn same(a: Number, b: Number) -> bool {
    match (a, b) {
        (Number::Int(x), Number::Int(y)) => x == y,
        (Number::Int(x), Number::Float(y)) | (Number::Float(y), Number::Int(x)) => x as f64 == y,
        (Number::Float(x), Number::Float(y)) => x == y,
    }
}

/// One item as a scalar, more as a vector.
fn one_or_vector(ty: Ty, mut items: Vec<Atom>) -> Data {
    if items.len() == 1 {
        return Data::Scalar(items.remove(0));
    }
    Data::Array(Array::vector(ty, items))
}
