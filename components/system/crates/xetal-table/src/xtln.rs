//! The lists and tables of a `.xtln` file (docs/xtln.md), read by the
//! reader, which runs nothing: a list is an entry holding texts
//! (`"apl" "bqn"`), a table of tables an object (XN7) whose fields are
//! objects of texts, as `[name.row] col = "..."` is in TOML.

use xetal_base::Diagnostic;
use xetal_xtln::{Atom, Data, Document};
use xetal_xtln_lib::{fields, text};

use crate::read::Cells;

/// The file read, or an error naming it and the line; a relative path
/// is found beside the file that names it, at offset `at` (QD9).
fn document(file: &str, at: usize) -> Result<Document, Diagnostic> {
    let source = xetal_store::read(&xetal_store::beside(file, at))
        .map_err(|e| Diagnostic::new("io", format!("[]T_ABLE: {e}")))?;
    xetal_xtln::read(&source).map_err(|e| {
        Diagnostic::new(
            "bad-table",
            format!("{file}:{}: {}", e.line(&source), e.message),
        )
    })
}

/// The entry `key`, a vector of texts, as texts.
fn texts(doc: &Document, file: &str, key: &str) -> Result<Vec<String>, Diagnostic> {
    let bad = |why: &str| Diagnostic::new("bad-table", format!("{file}: {key}: {why}"));
    let items = match doc.get(key) {
        None => return Err(bad("no such entry")),
        Some(Data::Array(a)) if a.shape.len() == 1 => &a.items,
        Some(_) => return Err(bad("not a list of texts")),
    };
    items
        .iter()
        .map(|i| match i {
            Atom::Box(d) => text(d),
            _ => None,
        })
        .collect::<Option<_>>()
        .ok_or_else(|| bad("an item is not a text"))
}

/// The list `key` of the file.
pub(crate) fn list(file: &str, key: &str, at: usize) -> Result<Vec<String>, Diagnostic> {
    texts(&document(file, at)?, file, key)
}

/// The object of objects `name`, its rows and columns following the
/// entries `rows` and `cols`, a missing cell the empty text.
pub(crate) fn table(file: &str, name: &str, (rows, cols): (&str, &str), at: usize) -> Cells {
    let doc = document(file, at)?;
    let (rows, cols) = (texts(&doc, file, rows)?, texts(&doc, file, cols)?);
    let bad = |why: String| Diagnostic::new("bad-table", format!("{file}: {name}: {why}"));
    let table = doc.get(name).ok_or_else(|| bad("no such entry".into()))?;
    let table = fields(table).ok_or_else(|| bad("not an object".into()))?;
    let mut cells = Vec::with_capacity(rows.len() * cols.len());
    for r in &rows {
        let row = match table.iter().find(|(k, _)| k == r) {
            None => Vec::new(),
            Some((_, v)) => fields(v).ok_or_else(|| bad(format!("{r}: not an object")))?,
        };
        for c in &cols {
            cells.push(match row.iter().find(|(k, _)| k == c) {
                None => String::new(),
                Some((_, v)) => text(v).ok_or_else(|| bad(format!("{r}.{c}: not a text")))?,
            });
        }
    }
    Ok((cells, rows.len(), cols.len()))
}
