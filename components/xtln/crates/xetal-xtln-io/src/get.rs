//! `[]X_GET` and `[]X_TEXT`: an entry read.

use xetal_base::Diagnostic;
use xetal_value::Value;
use xetal_xtln::{Data, Ty};
use xetal_xtln_value::{example_ty, same_names, same_shape, to_value};

use crate::place::{document, entry, fail, file_entry, typed};

/// `("file.xtln", "entry") []X_GET example`: the entry, which must have
/// the type the program gives (or, run untyped, the example's), and the
/// example's shape and field names; the example's values are not used.
pub(crate) fn get<'a>(
    left: &Value<'a>,
    example: &Value<'a>,
    at: usize,
) -> Result<Value<'a>, Diagnostic> {
    let given = matches!(left, Value::Tuple(ps) if matches!(ps.first(), Some(Value::Tuple(_))));
    let (place, ty) = typed(left, given);
    let (file, name) = file_entry(place, "[]X_GET")?;
    let doc = document(&file, at)?;
    let data = entry(&doc, &file, &name)?;
    let here = |why: String| fail("xtln-type", format!("{file}: entry `{name}`: {why}"));
    checked(data, example, ty, "the file").map_err(here)
}

/// `data` as a value, when it has the type `ty` the program gives (or,
/// run untyped, the example's) and the example's shape and field names;
/// what differs otherwise, `whose` naming where the data came from.
pub(crate) fn checked<'a>(
    data: &Data,
    example: &Value<'a>,
    ty: Option<Ty>,
    whose: &str,
) -> Result<Value<'a>, String> {
    let want = match ty {
        Some(t) => t,
        None => example_ty(example)?,
    };
    let got = data.ty();
    if got != want {
        return Err(format!("{whose} has type {got}, the program reads {want}"));
    }
    same_shape(example, data)?;
    same_names(example, data)?;
    Ok(to_value(data))
}

/// `[]X_TEXT ("file.xtln", "entry")`: the entry written as `.xtln`
/// writes it (`1 2 3`, `0 r_eshape 0.0`), whatever its type: text to
/// read further (`n_umbers`), with no type to know first.
pub(crate) fn text<'a>(left: &Value<'a>, at: usize) -> Result<Value<'a>, Diagnostic> {
    let (file, name) = file_entry(left, "[]X_TEXT")?;
    let doc = document(&file, at)?;
    let data = entry(&doc, &file, &name)?;
    let form = xetal_xtln::form(data).map_err(|e| fail("xtln", format!("{file}: {e}")))?;
    Ok(xetal_value::text(&form))
}
