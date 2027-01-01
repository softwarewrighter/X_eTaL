//! The arguments of `[]R_UN`: the command's words and its input.

use xetal_base::Diagnostic;
use xetal_value::{Value, as_array};

/// The characters of a text value.
fn chars(v: &Value<'_>) -> Result<String, Diagnostic> {
    as_array(v)
        .data()
        .iter()
        .map(|c| match c {
            Value::Char(c) => Ok(*c),
            other => Err(Diagnostic::new(
                "domain",
                format!("expected text, got {other}"),
            )),
        })
        .collect()
}

/// The standard input: none for `@`, else the text.
pub(crate) fn input(v: &Value<'_>) -> Result<Option<String>, Diagnostic> {
    match v {
        Value::Unit => Ok(None),
        text => chars(text).map(Some),
    }
}

/// The command: the program and its arguments, each a boxed text.
pub(crate) fn words(v: &Value<'_>) -> Result<Vec<String>, Diagnostic> {
    let words: Vec<String> = as_array(v)
        .data()
        .iter()
        .map(|w| match w {
            Value::Boxed(text) => chars(text),
            other => Err(Diagnostic::new(
                "domain",
                format!("a command is a list of boxed texts, got {other}"),
            )),
        })
        .collect::<Result<_, _>>()?;
    match words.first().is_some_and(|program| !program.is_empty()) {
        true => Ok(words),
        false => Err(Diagnostic::new("domain", "a command names a program")),
    }
}
