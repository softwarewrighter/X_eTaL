//! The file built-ins over the store in use (`xetal-store`): the disk
//! on the command line, the browser's local storage in the live demo.

use xetal_base::Diagnostic;
use xetal_value::{Value, as_array};

use crate::codec::{Encoding, decode, encode};

/// The characters of a text value.
pub(crate) fn chars(v: &Value<'_>) -> Result<String, Diagnostic> {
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

/// The file and its encoding: a path alone is UTF-8 (`who` is None);
/// `who` takes a (file, encoding) pair.
fn place(v: &Value<'_>, who: Option<&str>) -> Result<(String, Encoding), Diagnostic> {
    let Some(who) = who else {
        return Ok((chars(v)?, Encoding::Utf8));
    };
    match v {
        Value::Tuple(ps) if ps.len() == 2 => {
            let encoding = Encoding::named(&chars(&ps[1])?)?;
            Ok((chars(&ps[0])?, encoding))
        }
        _ => Err(Diagnostic::new(
            "domain",
            format!("{who} takes (\"file\", \"encoding\"): two texts"),
        )),
    }
}

fn io(e: String, who: &str) -> Diagnostic {
    Diagnostic::new("io", format!("{who}: {e}"))
}

/// `[]N_GET path`, `[]N_GETE (path, encoding)`: the file's text.
pub(crate) fn get<'a>(v: &Value<'a>, who: Option<&str>) -> Result<Value<'a>, Diagnostic> {
    let (path, encoding) = place(v, who)?;
    let bytes = xetal_store::read_bytes(&path).map_err(|e| io(e, who.unwrap_or("[]N_GET")))?;
    Ok(xetal_value::text(&decode(&bytes, encoding, &path)?))
}

/// `t []N_PUT path`, `t []N_PUTE (path, encoding)`: write text t
/// (the file and its directories made if missing, replaced if there);
/// how many characters. Nothing is written when a character cannot be.
pub(crate) fn put<'a>(
    t: &Value<'a>,
    v: &Value<'a>,
    who: Option<&str>,
) -> Result<Value<'a>, Diagnostic> {
    let (path, encoding) = place(v, who)?;
    let text = chars(t)?;
    let bytes = encode(&text, encoding)?;
    xetal_store::write_bytes(&path, &bytes).map_err(|e| io(e, who.unwrap_or("[]N_PUT")))?;
    Ok(Value::Int(text.chars().count() as i64))
}
