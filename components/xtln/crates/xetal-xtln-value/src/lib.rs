//! A `.xtln` value as the runtime value `xetal run` binds for it (XN1):
//! what `xetal data` prints and `[]X_GET` gives a program.

mod example;
mod from;

pub use example::{example_ty, same_names, same_shape};
pub use from::from_value;

use std::rc::Rc;

use xetal_array::Kind;
use xetal_base::Diagnostic;
use xetal_value::Value;
pub use xetal_xtln_data::Ty;
use xetal_xtln_data::{Atom, Data};

/// The runtime value of `d`.
pub fn to_value<'a>(d: &Data) -> Value<'a> {
    match d {
        Data::Scalar(a) => atom(a),
        Data::Array(a) => {
            let items = a.items.iter().map(atom).collect();
            let array = xetal_array::Array::new(a.shape.clone(), items)
                .unwrap_or_else(|_| xetal_array::Array::vector(Vec::new()))
                .with_kind(kind(&a.ty));
            Value::Array(Rc::new(array))
        }
        Data::Tuple(ps) => Value::Tuple(ps.iter().map(to_value).collect()),
    }
}

fn atom<'a>(a: &Atom) -> Value<'a> {
    match a {
        Atom::Int(i) => Value::Int(*i),
        Atom::Float(x) => Value::Float(*x),
        Atom::Bool(b) => Value::Bool(*b),
        Atom::Char(c) => Value::Char(*c),
        Atom::Box(d) => Value::Boxed(Rc::new(to_value(d))),
    }
}

/// The array kind (T9) of items of type `ty`.
fn kind(ty: &Ty) -> Kind {
    match ty {
        Ty::Char => Kind::Char,
        Ty::Box(_) | Ty::Tuple(_) => Kind::Box,
        _ => Kind::Number,
    }
}

/// What `xetal data` prints for the `.xtln` text `src`: each entry's
/// name on a line and its value below it, as `xetal run` prints the
/// value (XN1); with `types`, one `name : type` line an entry, as
/// `xetal type` writes types. Nothing in `src` is run (XN3).
pub fn listing(src: &str, types: bool) -> Result<String, Diagnostic> {
    let doc = xetal_xtln::read(src)?;
    let line = |e: &xetal_xtln::Entry| match types {
        true => format!("{} : {}", e.name, e.value.ty()),
        false => format!("{}\n{}", e.name, xetal_value::printed(&to_value(&e.value))),
    };
    Ok(doc.entries.iter().map(line).collect::<Vec<_>>().join("\n"))
}

/// The data file `src` as JSON (`xetal data --json`): an object of its
/// entries, objects as JSON objects, texts as strings.
pub fn json(src: &str) -> Result<String, Diagnostic> {
    let doc = xetal_xtln::read(src)?;
    Ok(xetal_xtln_lib::json(&doc).trim_end().to_string())
}
