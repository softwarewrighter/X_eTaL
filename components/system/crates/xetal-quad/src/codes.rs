//! Characters and their codes (QD7): `[]U_CS` and `[]U_CHAR`, item by
//! item, keeping the shape.

use xetal_base::Diagnostic;
use xetal_value::{Value, as_array, to_value};

/// `[]U_CS t`: the code of each character of `t`.
pub(crate) fn codes<'a>(t: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let codes = as_array(t).map(|c| match c {
        Value::Char(c) => Ok(Value::Int(i64::from(u32::from(*c)))),
        other => Err(Diagnostic::new(
            "domain",
            format!("[]U_CS takes characters, got {other}"),
        )),
    })?;
    Ok(to_value(codes))
}

/// `[]U_CHAR n`: the character of each code of `n`, any Unicode scalar
/// value (QD7 as amended, D221): 0 to 1114111 without the surrogates.
pub(crate) fn chars<'a>(n: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let scalar = |v: &Value<'a>| match v {
        Value::Int(i) => u32::try_from(*i).ok().and_then(char::from_u32),
        _ => None,
    };
    let chars = as_array(n).map(|v| match scalar(v) {
        Some(c) => Ok(Value::Char(c)),
        None => Err(Diagnostic::new(
            "domain",
            format!("[]U_CHAR takes Unicode scalar values (0 to 1114111, no surrogates), got {v}"),
        )),
    })?;
    Ok(to_value(chars))
}
