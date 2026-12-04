//! The arguments read, the file's kind chosen by its extension (`.xtln`
//! by the `.xtln` reader, anything else as TOML), and the result made.

use std::rc::Rc;

use xetal_base::Diagnostic;
use xetal_value::{Value, as_array};

/// A table's cells row by row, with its numbers of rows and columns.
pub(crate) type Cells = Result<(Vec<String>, usize, usize), Diagnostic>;

/// The characters of a text value, or a domain error.
fn text(v: &Value<'_>) -> Result<String, Diagnostic> {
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

/// The two texts of a strand of two strings (each boxed), or a domain
/// error naming the built-in.
fn pair(v: &Value<'_>, what: &str) -> Result<(String, String), Diagnostic> {
    let items = as_array(v);
    let open = |x: &Value<'_>| match x {
        Value::Boxed(b) => text(b),
        other => text(other),
    };
    match items.data() {
        [a, b] => Ok((open(a)?, open(b)?)),
        other => Err(Diagnostic::new(
            "domain",
            format!("{what} takes two strings, got {} items", other.len()),
        )),
    }
}

/// Boxed texts as a vector value.
fn boxed<'a>(texts: impl Iterator<Item = String>) -> Vec<Value<'a>> {
    texts
        .map(|t| Value::Boxed(Rc::new(xetal_value::text(&t))))
        .collect()
}

/// `"file" []L_IST "name"`.
pub(crate) fn list<'a>(
    file: &Value<'a>,
    key: &Value<'a>,
    at: usize,
) -> Result<Value<'a>, Diagnostic> {
    let (file, key) = (text(file)?, text(key)?);
    let items = match file.ends_with(".xtln") {
        true => crate::xtln::list(&file, &key, at)?,
        false => crate::toml::list(&file, &key, at)?,
    };
    Ok(xetal_value::to_value(xetal_array::Array::vector(boxed(
        items.into_iter(),
    ))))
}

/// `("file" "name") []T_ABLE ("rows" "cols")`: the cells row by row.
pub(crate) fn table<'a>(
    what: &Value<'a>,
    axes: &Value<'a>,
    at: usize,
) -> Result<Value<'a>, Diagnostic> {
    let (file, name) = pair(what, "[]T_ABLE's left")?;
    let (rows, cols) = pair(axes, "[]T_ABLE's right")?;
    let axes = (rows.as_str(), cols.as_str());
    let (cells, rows, cols) = match file.ends_with(".xtln") {
        true => crate::xtln::table(&file, &name, axes, at)?,
        false => crate::toml::table(&file, &name, axes, at)?,
    };
    let matrix = xetal_array::Array::new(vec![rows, cols], boxed(cells.into_iter()))
        .map_err(|e| Diagnostic::new("internal", format!("{e:?}")))?;
    Ok(xetal_value::to_value(matrix))
}
