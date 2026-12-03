//! The canonical writer (XN5): one form for every value, which the
//! reader reads back as the same value and `xetal run` evaluates to it.

use std::fmt;

use crate::{Document, form};

/// A value or a file the notation cannot hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteError(pub String);

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub(crate) type Written = Result<String, WriteError>;

pub(crate) fn fail(message: impl Into<String>) -> Written {
    Err(WriteError(message.into()))
}

/// The file: its `##` block and a blank line, then each entry's `##`
/// lines and `name := value`.
pub fn write(doc: &Document) -> Written {
    let mut out = docs(&doc.doc)?;
    if !doc.doc.is_empty() {
        out.push('\n');
    }
    for e in &doc.entries {
        if !is_name(&e.name) {
            return fail(format!(
                "`{}` is not a name: a letter, then letters and digits (N1)",
                e.name
            ));
        }
        out += &docs(&e.doc)?;
        out += &format!("{} := {}\n", e.name, form(&e.value)?);
    }
    Ok(out)
}

/// `##` lines, one for each line of `lines`.
fn docs(lines: &[String]) -> Written {
    if lines.iter().any(|l| l.contains('\n')) {
        return fail("a doc line holds a newline");
    }
    Ok(lines
        .iter()
        .map(|l| {
            if l.is_empty() {
                "##\n".into()
            } else {
                format!("## {l}\n")
            }
        })
        .collect())
}

/// Whether `s` is an X_eTaL name (N1): a letter, then letters and digits.
fn is_name(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next().is_some_and(|c| c.is_ascii_alphabetic()) && cs.all(|c| c.is_ascii_alphanumeric())
}
