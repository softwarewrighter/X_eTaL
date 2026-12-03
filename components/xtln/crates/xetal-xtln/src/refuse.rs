//! What the reader refuses: errors, each with its place, and the
//! limits a file must keep within (XN14), so a hostile one cannot
//! exhaust memory or the stack.

use std::fmt;

use xetal_base::{Diagnostic, Span};
/// A reason the file was refused and the text it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadError {
    pub message: String,
    pub span: Span,
}

impl ReadError {
    pub(crate) fn new(message: impl Into<String>, span: Span) -> Self {
        ReadError {
            message: message.into(),
            span,
        }
    }

    /// The line of `src` the error is on, counting from 1.
    pub fn line(&self, src: &str) -> usize {
        let at = self.span.start.min(src.len());
        1 + src.as_bytes()[..at].iter().filter(|b| **b == b'\n').count()
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<ReadError> for Diagnostic {
    fn from(err: ReadError) -> Self {
        Diagnostic::new("xtln", err.message).with_span(err.span)
    }
}
/// The most a file may hold. The defaults are generous; a caller that
/// reads files from elsewhere may set smaller ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Bytes in the file.
    pub bytes: usize,
    /// Values nested in values (parentheses, boxes).
    pub depth: usize,
    /// Items in all its arrays together.
    pub items: usize,
    /// Characters in one string.
    pub string: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            bytes: 64 << 20,
            depth: 64,
            items: 16 << 20,
            string: 1 << 20,
        }
    }
}

/// What a file has used of its limits so far.
pub(crate) struct Budget<'l> {
    pub limits: &'l Limits,
    pub items: usize,
}

impl Budget<'_> {
    /// `n` more items, refused past the limit.
    pub fn take(&mut self, n: usize, span: Span) -> Result<(), ReadError> {
        match self.items.checked_add(n) {
            Some(total) if total <= self.limits.items => {
                self.items = total;
                Ok(())
            }
            _ => Err(ReadError::new(
                format!("more than {} items (the reader's limit)", self.limits.items),
                span,
            )),
        }
    }
}
