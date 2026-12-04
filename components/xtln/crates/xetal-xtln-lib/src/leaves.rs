//! The objects of a value (XN7) and their fields, as leaves.

use xetal_xtln::{Atom, Data, Ty};

use crate::Field;
use crate::names::camel;

/// One leaf: its export name, the key and object it comes from, and its
/// value.
pub(crate) struct Leaf<'d> {
    pub name: String,
    pub key: String,
    pub object: String,
    pub value: &'d Data,
}

/// The fields of `d` when it is an object: a tuple of two or more
/// `("name", value)` pairs with distinct names, or one such pair.
pub(crate) fn fields(d: &Data) -> Option<Vec<(String, &Data)>> {
    let Data::Tuple(ps) = d else { return None };
    if let Some(one) = pair(d) {
        return Some(vec![one]);
    }
    let fs: Vec<_> = ps.iter().map(pair).collect::<Option<_>>()?;
    let mut keys: Vec<&String> = fs.iter().map(|(k, _)| k).collect();
    keys.sort();
    keys.dedup();
    (keys.len() == fs.len()).then_some(fs)
}

/// `d` as a `("name", value)` pair, if it is one.
fn pair(d: &Data) -> Option<(String, &Data)> {
    match d {
        Data::Tuple(ps) if ps.len() == 2 => Some((text(&ps[0])?, &ps[1])),
        _ => None,
    }
}

/// The text `d` is, if it is one: a Char vector.
fn text(d: &Data) -> Option<String> {
    match d {
        Data::Array(a) if a.ty == Ty::Char && a.shape.len() == 1 => a
            .items
            .iter()
            .map(|i| match i {
                Atom::Char(c) => Some(*c),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

/// Every leaf under the value `d` named `name`, depth first, and the
/// fields of each object in `index` (by the object's name).
pub(crate) fn leaves<'d>(
    name: &str,
    d: &'d Data,
    out: &mut Vec<Leaf<'d>>,
    index: &mut Vec<(String, Vec<Field>)>,
) {
    let Some(fs) = fields(d) else { return };
    let mut own = Vec::new();
    for (i, (key, value)) in fs.into_iter().enumerate() {
        let leaf = match camel(&key) {
            Some(c) => format!("{name}{c}"),
            None => format!("{name}Field{}", i + 1),
        };
        own.push(Field {
            key: key.clone(),
            name: leaf.clone(),
        });
        out.push(Leaf {
            name: leaf.clone(),
            key,
            object: name.to_string(),
            value,
        });
        leaves(&leaf, value, out, index);
    }
    index.push((name.to_string(), own));
}
