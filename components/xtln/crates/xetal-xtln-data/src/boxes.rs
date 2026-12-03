//! Boxes, and the example value an empty array is shaped from.

use crate::form::{atom, quoted};
use crate::vector::chars;
use crate::write::{WriteError, Written, fail};
use crate::{Array, Atom, Data, Ty};

/// Boxes: a strand of strings when each holds a text, else each
/// enclosed and joined by `c_at`.
pub(crate) fn boxes(items: &[Atom]) -> Written {
    let texts: Option<Vec<&Array>> = items.iter().map(text_in).collect();
    if let Some(texts) = texts {
        return strand_texts(&texts);
    }
    let mut parts: Vec<String> = Vec::new();
    for a in &items[..items.len() - 1] {
        parts.push(format!("({})", atom(a)?));
    }
    parts.push(atom(&items[items.len() - 1])?);
    Ok(parts.join(" c_at "))
}

/// The text a box holds, when it holds a Char vector.
fn text_in(a: &Atom) -> Option<&Array> {
    match a {
        Atom::Box(d) => match &**d {
            Data::Array(t) if t.ty == Ty::Char && t.shape.len() == 1 => Some(t),
            _ => None,
        },
        _ => None,
    }
}

fn strand_texts(texts: &[&Array]) -> Written {
    let parts: Result<Vec<String>, WriteError> =
        texts.iter().map(|t| quoted(&chars(&t.items))).collect();
    Ok(parts?.join(" "))
}

/// A value of the item type `ty`, for an empty array's `r_eshape`.
pub(crate) fn example(ty: &Ty) -> Written {
    match ty {
        Ty::Int => Ok("0".into()),
        Ty::Float => Ok("0.0".into()),
        Ty::Bool => Ok("1 = 1".into()),
        Ty::Char => Ok("\"\"".into()),
        Ty::Box(t) => Ok(format!("e_nclose {}", example(t)?)),
        Ty::Tuple(_) => fail("an array of tuples has no form"),
    }
}
