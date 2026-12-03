//! Where a built-in reads or writes: its arguments as a file, an entry
//! and the type given, and the file read.

use xetal_base::Diagnostic;
use xetal_value::{Value, as_array};
use xetal_xtln::{Data, Document, Ty};

/// A built-in's error: its code and what it says.
pub(crate) fn fail(code: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(code, message.into())
}

/// The text `v` is, if it is one.
pub(crate) fn text(v: &Value<'_>) -> Option<String> {
    match v {
        Value::Char(c) => Some(c.to_string()),
        Value::Array(_) => as_array(v)
            .data()
            .iter()
            .map(|c| match c {
                Value::Char(c) => Some(*c),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

/// `left`, and the type elaboration put beside it: `(left, "type")`
/// when the program was type-checked (`given`), `left` alone when it
/// ran untyped.
pub(crate) fn typed<'v, 'a>(left: &'v Value<'a>, given: bool) -> (&'v Value<'a>, Option<Ty>) {
    match left {
        Value::Tuple(ps) if ps.len() == 2 && given => {
            (&ps[0], text(&ps[1]).and_then(|t| Ty::parse(&t)))
        }
        _ => (left, None),
    }
}

/// `("file.xtln", "entry")`: the file and the entry named.
pub(crate) fn file_entry(v: &Value<'_>, who: &str) -> Result<(String, String), Diagnostic> {
    match v {
        Value::Tuple(ps) if ps.len() == 2 => match (text(&ps[0]), text(&ps[1])) {
            (Some(f), Some(e)) => Ok((f, e)),
            _ => Err(fail(
                "domain",
                format!("{who} reads (\"file.xtln\", \"entry\"): two texts"),
            )),
        },
        _ => Err(fail(
            "domain",
            format!("{who} reads (\"file.xtln\", \"entry\"): two texts"),
        )),
    }
}

/// The file at `file` (beside the program when relative) read as `.xtln`,
/// or an error naming it, and the line for one it refuses.
pub(crate) fn document(file: &str, at: usize) -> Result<Document, Diagnostic> {
    let src = xetal_store::read(&xetal_store::beside(file, at))
        .map_err(|e| fail("io", format!("{file}: {e}")))?;
    xetal_xtln::read(&src)
        .map_err(|e| fail("xtln", format!("{file}:{}: {}", e.line(&src), e.message)))
}

/// The entry `name` of `doc`, or an error listing the entries there are.
pub(crate) fn entry<'d>(doc: &'d Document, file: &str, name: &str) -> Result<&'d Data, Diagnostic> {
    doc.get(name).ok_or_else(|| {
        let names: Vec<&str> = doc.entries.iter().map(|e| e.name.as_str()).collect();
        fail(
            "xtln-entry",
            format!(
                "{file}: no entry `{name}` (the entries: {})",
                names.join(", ")
            ),
        )
    })
}
