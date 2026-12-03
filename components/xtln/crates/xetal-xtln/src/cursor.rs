//! The parser's place in a statement's tokens.

use xetal_base::Span;
use xetal_token::{Token, TokenKind};

use crate::ReadError;
use crate::refuse::Budget;

/// A statement's tokens being read, with the file's text (for
/// messages), how deep the reading is, and the items used so far.
pub(crate) struct Parser<'t, 'b, 'l> {
    pub src: &'t str,
    toks: &'t [Token],
    pos: usize,
    pub depth: usize,
    pub budget: &'b mut Budget<'l>,
    end: Span,
}

impl<'t, 'b, 'l> Parser<'t, 'b, 'l> {
    pub fn new(src: &'t str, toks: &'t [Token], budget: &'b mut Budget<'l>, end: Span) -> Self {
        Parser {
            src,
            toks,
            pos: 0,
            depth: 0,
            budget,
            end,
        }
    }

    /// The kind of the token `k` places ahead.
    pub fn peek_at(&self, k: usize) -> Option<&'t TokenKind> {
        self.toks.get(self.pos + k).map(|t| &t.kind)
    }

    /// Where the next token is (the statement's end past its last).
    pub fn here(&self) -> Span {
        self.toks.get(self.pos).map_or(self.end, |t| t.span)
    }

    pub fn bump(&mut self) {
        self.pos += 1;
    }

    /// Whether the token `k` ahead is the built-in `name`, undecorated
    /// by a namespace or an axis.
    pub fn is_func_at(&self, k: usize, name: &str) -> bool {
        matches!(self.peek_at(k), Some(TokenKind::Func(f)) if f.ns.is_none() && f.axes.is_empty() && f.spelled() == name)
    }

    /// Past a `)`, or an error.
    pub fn close(&mut self) -> Result<(), ReadError> {
        if matches!(self.peek_at(0), Some(TokenKind::RParen)) {
            self.bump();
            return Ok(());
        }
        Err(ReadError::new(
            "expected `)` (or `,` between a tuple's parts)",
            self.here(),
        ))
    }

    /// Nothing left of the statement, or an error.
    pub fn finish(&self) -> Result<(), ReadError> {
        match self.toks.get(self.pos) {
            None => Ok(()),
            Some(t) => {
                let text = &self.src[t.span.start..t.span.end];
                Err(ReadError::new(
                    format!("`{text}` after the value: one value to an entry"),
                    t.span,
                ))
            }
        }
    }
}
