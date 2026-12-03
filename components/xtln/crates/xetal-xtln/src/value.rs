//! A value: a tuple, a grouping, boxes, one character, or a strand
//! (strand.rs).

use xetal_token::TokenKind;
use xetal_xtln_data::{Array, Atom, Data};

use crate::ReadError;
use crate::cursor::Parser;

impl Parser<'_, '_, '_> {
    /// The value at the cursor, no deeper than the limit.
    pub fn value(&mut self) -> Result<Data, ReadError> {
        self.depth += 1;
        if self.depth > self.budget.limits.depth {
            let message = format!(
                "values nested more than {} deep (the reader's limit)",
                self.budget.limits.depth
            );
            return Err(ReadError::new(message, self.here()));
        }
        let v = self.value_here();
        self.depth -= 1;
        v
    }

    fn value_here(&mut self) -> Result<Data, ReadError> {
        match self.peek_at(0) {
            Some(TokenKind::LParen) => self.paren(),
            Some(TokenKind::Num(_)) => self.numbers(),
            Some(TokenKind::Str(_)) => self.strings(),
            _ if self.is_func_at(0, "f_irst") => self.first(),
            _ if self.is_func_at(0, "e_nclose") => self.enclosed().map(Data::Scalar),
            Some(_) => {
                let span = self.here();
                let text = &self.src[span.start..span.end];
                Err(ReadError::new(
                    format!("`{text}` is not part of a value form (XN6): .xtln holds values only"),
                    span,
                ))
            }
            None => Err(ReadError::new("a value was expected", self.here())),
        }
    }

    /// `f_irst "c"`: one character.
    fn first(&mut self) -> Result<Data, ReadError> {
        self.bump();
        let at = self.here();
        match self.peek_at(0) {
            Some(TokenKind::Str(s)) if !s.is_empty() => {
                let c = s.chars().next().unwrap_or(' ');
                self.bump();
                Ok(Data::Scalar(Atom::Char(c)))
            }
            _ => Err(ReadError::new(
                "`f_irst` takes a string that is not empty",
                at,
            )),
        }
    }

    /// `e_nclose value`: a box holding an array or a scalar.
    fn enclosed(&mut self) -> Result<Atom, ReadError> {
        let at = self.here();
        self.bump();
        match self.value()? {
            Data::Tuple(_) => Err(ReadError::new(
                "a box holds an array or a scalar, not a tuple",
                at,
            )),
            d => Ok(Atom::Box(Box::new(d))),
        }
    }

    /// `( ... )`: boxes joined by `c_at` when it holds one `e_nclose`,
    /// a tuple when it holds commas, else the value inside.
    fn paren(&mut self) -> Result<Data, ReadError> {
        self.bump();
        let boxed = self.is_func_at(0, "e_nclose");
        let first = self.value()?;
        if boxed && !matches!(self.peek_at(0), Some(TokenKind::Comma)) {
            self.close()?;
            return match first {
                Data::Scalar(b @ Atom::Box(_)) => self.chain(b),
                _ => Err(ReadError::new("a box was expected before `)`", self.here())),
            };
        }
        let mut parts = vec![first];
        while matches!(self.peek_at(0), Some(TokenKind::Comma)) {
            self.bump();
            parts.push(self.value()?);
        }
        self.close()?;
        Ok(if parts.len() == 1 {
            parts.remove(0)
        } else {
            Data::Tuple(parts)
        })
    }

    /// Boxes after `(e_nclose v)`: each `c_at (e_nclose v)`, until a
    /// last `c_at e_nclose v` with no parentheses; all of one type.
    fn chain(&mut self, first: Atom) -> Result<Data, ReadError> {
        let (start, ty) = (self.here(), first.ty());
        let mut items = vec![first];
        while self.is_func_at(0, "c_at") {
            self.bump();
            let parenthesized = matches!(self.peek_at(0), Some(TokenKind::LParen));
            if !(self.is_func_at(usize::from(parenthesized), "e_nclose")) {
                return Err(ReadError::new(
                    "`c_at` joins boxes: `e_nclose` was expected",
                    self.here(),
                ));
            }
            self.bump_if(parenthesized);
            items.push(self.enclosed()?);
            if !parenthesized {
                break;
            }
            self.close()?;
        }
        if items.len() == 1 {
            return Ok(Data::Scalar(items.remove(0)));
        }
        if items.iter().any(|a| a.ty() != ty) {
            return Err(ReadError::new(
                "boxes joined by `c_at` must hold values of one type",
                start,
            ));
        }
        self.budget.take(items.len(), start)?;
        Ok(Data::Array(Array::vector(ty, items)))
    }

    fn bump_if(&mut self, yes: bool) {
        if yes {
            self.bump();
        }
    }
}
