//! A file's macro expansion as a source of its own (the debugger's
//! "expanded" source, docs/debugger-plan.md section 4): its text, and
//! where in it an offset of the combined text falls when a macro wrote
//! that code.

use crate::Sources;
use crate::sources::File;

impl Sources {
    /// File `file`'s text after its macros were expanded; none when it
    /// had none.
    pub fn expansion(&self, file: usize) -> Option<&str> {
        match self.files.get(file)? {
            File {
                origin: Some(_),
                text,
                ..
            } => Some(text.as_str()),
            _ => None,
        }
    }

    /// The number of the file named `name`.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.files.iter().position(|f| f.name == name)
    }

    /// When combined offset `at` lies in a macro call's expansion (code
    /// the macro wrote, or text it copied from the call): its file, and
    /// its line and column (from 1) in that file's expansion.
    pub fn in_expansion(&self, at: usize) -> Option<(usize, usize, usize)> {
        let p = self.pieces.iter().rev().find(|p| p.at <= at)?;
        let (_, map) = self.files.get(p.file)?.origin.as_ref()?;
        let offset = p.exact.then(|| p.from.start + at - p.at)?;
        let from = map.span(xetal_base::Span::new(offset, offset + 1));
        self.site(p.file, from.start)?;
        let (line, col) = line_col(self.expansion(p.file)?, offset);
        Some((p.file, line, col))
    }
}

/// The line and column (from 1, in characters) of byte `offset`.
fn line_col(text: &str, offset: usize) -> (usize, usize) {
    let cut = (0..=offset.min(text.len()))
        .rev()
        .find(|&i| text.is_char_boundary(i))
        .unwrap_or(0);
    let before = &text[..cut];
    let start = before.rfind('\n').map_or(0, |n| n + 1);
    (
        before.matches('\n').count() + 1,
        before[start..].chars().count() + 1,
    )
}
