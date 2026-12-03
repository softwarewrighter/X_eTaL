//! `[]X_PUT`: an entry written.

use xetal_base::Diagnostic;
use xetal_value::Value;
use xetal_xtln::{Document, Entry};
use xetal_xtln_value::{example_ty, from_value};

use crate::place::{fail, text, typed};

/// `"file.xtln" []X_PUT ("entry", value)`: the entry written in the
/// canonical form, replacing one of that name or added after the
/// others; the rest of the file is kept (rewritten canonically, its
/// doc lines with it). The file's length in characters.
pub(crate) fn put<'a>(
    left: &Value<'a>,
    pair: &Value<'a>,
    at: usize,
) -> Result<Value<'a>, Diagnostic> {
    let (place, ty) = typed(left, matches!(left, Value::Tuple(_)));
    let file =
        text(place).ok_or_else(|| fail("domain", "[]X_PUT writes to a file named by a text"))?;
    let (name, value) = match pair {
        Value::Tuple(ps) if ps.len() == 2 => (text(&ps[0]), &ps[1]),
        _ => (None, pair),
    };
    let name = name.ok_or_else(|| fail("domain", "[]X_PUT writes a pair: (\"entry\", value)"))?;
    let here = |why: String| fail("xtln-type", format!("{file}: entry `{name}`: {why}"));
    let ty = match ty {
        Some(t) => t,
        None => example_ty(value).map_err(|w| here(format!("run untyped: {w}")))?,
    };
    let value = from_value(value, &ty).map_err(here)?;
    let path = xetal_store::beside(&file, at);
    let mut doc = match xetal_store::read(&path) {
        Ok(src) => xetal_xtln::read(&src)
            .map_err(|e| fail("xtln", format!("{file}:{}: {}", e.line(&src), e.message)))?,
        Err(_) => Document::default(),
    };
    match doc.entries.iter_mut().find(|e| e.name == name) {
        Some(e) => e.value = value,
        None => doc.entries.push(Entry {
            name,
            doc: Vec::new(),
            value,
        }),
    }
    let written = xetal_xtln::write(&doc).map_err(|e| fail("xtln", format!("{file}: {e}")))?;
    xetal_store::write(&path, &written).map_err(|e| fail("io", format!("{file}: {e}")))?;
    Ok(Value::Int(written.chars().count() as i64))
}
