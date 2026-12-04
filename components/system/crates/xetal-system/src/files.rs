//! The keyboard and showing a picture (text files are
//! `xetal-encoding`'s). These are effects, so a program runs
//! them only when it is run (never on a keystroke in the editor).

use xetal_base::Diagnostic;
use xetal_value::Value;

use crate::text::{chars, text};

fn io(e: impl std::fmt::Display, what: &str) -> Diagnostic {
    Diagnostic::new("io", format!("{what}: {e}"))
}

/// `[]R_EAD @`: a line typed at the keyboard, without its newline
/// (standard input on the command line; in the live demo the program
/// waits for it in the terminal).
pub(crate) fn read<'a>() -> Result<Value<'a>, Diagnostic> {
    xetal_store::read_line()
        .map(|line| text(&line))
        .map_err(|e| io(e, "[]R_EAD"))
}

/// `[]S_HOW svg`: show the picture (numbered files on the command line,
/// the Draw pane in the browser) and return it.
pub(crate) fn show<'a>(v: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let svg = chars(v)?;
    xetal_store::show(&svg).map_err(|e| Diagnostic::new("io", format!("[]S_HOW: {e}")))?;
    Ok(v.clone())
}
