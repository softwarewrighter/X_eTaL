//! Arrays: vectors as literals and strands, others by `r_eshape`.

use crate::boxes::{boxes, example};
use crate::form::{atom, quoted};
use crate::write::{WriteError, Written, fail};
use crate::{Array, Atom, Ty};

/// An array's form: a vector, or its shape `r_eshape` its items.
pub(crate) fn array(a: &Array) -> Written {
    if a.shape.len() == 1 {
        return vector(&a.ty, &a.items);
    }
    let shape: Vec<String> = a.shape.iter().map(ToString::to_string).collect();
    let items = match a.items.as_slice() {
        [] => example(&a.ty)?,
        [one] => atom(one)?,
        _ => vector(&a.ty, &a.items)?,
    };
    Ok(format!("{} r_eshape {items}", shape.join(" ")))
}

/// A vector's form: a literal or strand, or `r_eshape` for none or one.
fn vector(ty: &Ty, items: &[Atom]) -> Written {
    match (ty, items) {
        (Ty::Char, _) => quoted(&chars(items)),
        (_, []) => Ok(format!("0 r_eshape {}", example(ty)?)),
        (_, [one]) => Ok(format!("1 r_eshape {}", atom(one)?)),
        (Ty::Bool, _) => Ok(format!("{} = 1", strand(items, atom_bit)?)),
        (Ty::Box(_), _) => boxes(items),
        _ => strand(items, atom),
    }
}

fn atom_bit(a: &Atom) -> Written {
    match a {
        Atom::Bool(b) => Ok(if *b { "1" } else { "0" }.into()),
        _ => fail("a Bool vector holds a non-Bool"),
    }
}

/// The items' forms side by side.
pub(crate) fn strand(items: &[Atom], one: impl Fn(&Atom) -> Written) -> Written {
    let parts: Result<Vec<String>, WriteError> = items.iter().map(one).collect();
    Ok(parts?.join(" "))
}

pub(crate) fn chars(items: &[Atom]) -> String {
    items
        .iter()
        .filter_map(|a| {
            if let Atom::Char(c) = a {
                Some(*c)
            } else {
                None
            }
        })
        .collect()
}
