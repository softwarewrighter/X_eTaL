//! The lists and tables of a TOML file.

use xetal_base::Diagnostic;

use crate::read::Cells;

/// The file parsed as TOML, or an error naming it; a relative path is
/// found beside the file that names it, at offset `at` (QD9).
fn parsed(file: &str, at: usize) -> Result<toml::Table, Diagnostic> {
    let source = xetal_store::read(&xetal_store::beside(file, at))
        .map_err(|e| Diagnostic::new("io", format!("[]T_ABLE: {e}")))?;
    source
        .parse::<toml::Table>()
        .map_err(|e| Diagnostic::new("bad-table", format!("{file}: {}", e.message())))
}

/// A top-level array of strings, as texts.
fn strings(doc: &toml::Table, file: &str, key: &str) -> Result<Vec<String>, Diagnostic> {
    let bad = |why: &str| Diagnostic::new("bad-table", format!("{file}: {key}: {why}"));
    let items = doc
        .get(key)
        .ok_or_else(|| bad("no such list at the top level"))?
        .as_array()
        .ok_or_else(|| bad("not a list"))?;
    items
        .iter()
        .map(|v| {
            v.as_str()
                .map(String::from)
                .ok_or_else(|| bad("an item is not a string"))
        })
        .collect()
}

/// The list `key` of the file.
pub(crate) fn list(file: &str, key: &str, at: usize) -> Result<Vec<String>, Diagnostic> {
    strings(&parsed(file, at)?, file, key)
}

/// The table of tables `name`, its rows and columns following the lists
/// `rows` and `cols`, a missing cell the empty text.
pub(crate) fn table(file: &str, name: &str, (rows, cols): (&str, &str), at: usize) -> Cells {
    let doc = parsed(file, at)?;
    let (rows, cols) = (strings(&doc, file, rows)?, strings(&doc, file, cols)?);
    let bad = |why: String| Diagnostic::new("bad-table", format!("{file}: {name}: {why}"));
    let table = doc
        .get(name)
        .ok_or_else(|| bad("no such table at the top level".into()))?
        .as_table()
        .ok_or_else(|| bad("not a table".into()))?;
    let mut cells = Vec::with_capacity(rows.len() * cols.len());
    for r in &rows {
        let row = match table.get(r) {
            None => None,
            Some(v) => Some(
                v.as_table()
                    .ok_or_else(|| bad(format!("{r}: not a table")))?,
            ),
        };
        for c in &cols {
            cells.push(match row.and_then(|t| t.get(c)) {
                None => String::new(),
                Some(v) => v
                    .as_str()
                    .map(String::from)
                    .ok_or_else(|| bad(format!("{r}.{c}: not a string")))?,
            });
        }
    }
    Ok((cells, rows.len(), cols.len()))
}
