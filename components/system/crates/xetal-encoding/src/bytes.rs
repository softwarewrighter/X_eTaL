//! Files of bytes (T12): `[]B_GET path` (all of a file), `[]B_GETR
//! (path, offset, length)` (a range, read without the rest),
//! `[]B_SIZE path` (its length) and `bytes []B_PUT path`, through the
//! store in use as the text files are.

use xetal_base::Diagnostic;
use xetal_value::{Value, as_array};

type Out<'a> = Result<Value<'a>, Diagnostic>;

/// `[]B_GET path`: the file's bytes.
pub(crate) fn get<'a>(path: &Value<'a>) -> Out<'a> {
    let path = crate::files::chars(path)?;
    let part = xetal_store::read_part(&path, None).map_err(|e| io(e, "[]B_GET"))?;
    Ok(xetal_value::bytes(&part.bytes))
}

/// `[]B_SIZE path`: how many bytes the file holds.
pub(crate) fn size<'a>(path: &Value<'a>) -> Out<'a> {
    let path = crate::files::chars(path)?;
    let part = xetal_store::read_part(&path, Some((0, 0))).map_err(|e| io(e, "[]B_SIZE"))?;
    Ok(Value::Int(part.size as i64))
}

/// `[]B_GETR (path, offset, length)`: `length` bytes from `offset`
/// (from 0); past the end is `error[past-end]`.
pub(crate) fn range<'a>(v: &Value<'a>) -> Out<'a> {
    let Value::Tuple(ps) = v else {
        return Err(Diagnostic::new(
            "domain",
            "[]B_GETR takes (path, offset, length)",
        ));
    };
    let [path, at, len] = &ps[..] else {
        return Err(Diagnostic::new(
            "domain",
            "[]B_GETR takes (path, offset, length)",
        ));
    };
    let path = crate::files::chars(path)?;
    let (at, len) = (count(at, "offset")?, count(len, "length")?);
    let part = xetal_store::read_part(&path, Some((at, len))).map_err(|e| io(e, "[]B_GETR"))?;
    match at.checked_add(len).is_some_and(|end| end <= part.size) {
        true => Ok(xetal_value::bytes(&part.bytes)),
        false => Err(Diagnostic::new(
            "past-end",
            format!(
                "[]B_GETR: {len} bytes from {at} go past the end of {path}, which has {}",
                part.size
            ),
        )),
    }
}

/// `bytes []B_PUT path`: write the Bytes, in row order (the file and
/// its directories made if missing, replaced if there); how many.
pub(crate) fn put<'a>(b: &Value<'a>, path: &Value<'a>) -> Out<'a> {
    let path = crate::files::chars(path)?;
    let bytes: Vec<u8> = as_array(b)
        .data()
        .iter()
        .map(|x| match x {
            Value::Byte(b) => Ok(*b),
            other => Err(Diagnostic::new(
                "domain",
                format!("[]B_PUT writes Bytes, got {other}"),
            )),
        })
        .collect::<Result<_, _>>()?;
    xetal_store::write_bytes(&path, &bytes).map_err(|e| io(e, "[]B_PUT"))?;
    Ok(Value::Int(bytes.len() as i64))
}

/// An offset or a length: 0 or more.
fn count(v: &Value<'_>, what: &str) -> Result<u64, Diagnostic> {
    match v {
        Value::Int(n) if *n >= 0 => Ok(*n as u64),
        other => Err(Diagnostic::new(
            "domain",
            format!("[]B_GETR: the {what} is 0 or more, not {other}"),
        )),
    }
}

fn io(e: String, who: &str) -> Diagnostic {
    Diagnostic::new("io", format!("{who}: {e}"))
}
