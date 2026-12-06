//! A runtime value as `.xtln` data of a known type, for `[]X_PUT`.

use xetal_value::{Value, as_array};
use xetal_xtln_data::{Array, Atom, Data, Ty};

/// The data of `v`, a value of type `ty`; an error says where it is not
/// one, or holds what `.xtln` cannot write (a box holding a tuple, a
/// function).
pub fn from_value(v: &Value<'_>, ty: &Ty) -> Result<Data, String> {
    match (ty, v) {
        (Ty::Tuple(ts), Value::Tuple(ps)) if ts.len() == ps.len() => ts
            .iter()
            .zip(ps.iter())
            .map(|(t, p)| from_value(p, t))
            .collect::<Result<_, _>>()
            .map(Data::Tuple),
        (Ty::Tuple(_), _) => Err(format!("a value that is not a tuple of type {ty}")),
        (_, Value::Array(_) | Value::Range(_) | Value::View(_)) => {
            let a = as_array(v);
            let items = a
                .data()
                .iter()
                .map(|i| atom(i, ty))
                .collect::<Result<_, _>>()?;
            Ok(Data::Array(Array {
                ty: ty.clone(),
                shape: a.shape().to_vec(),
                items,
            }))
        }
        _ => atom(v, ty).map(Data::Scalar),
    }
}

/// One item of type `ty`.
fn atom(v: &Value<'_>, ty: &Ty) -> Result<Atom, String> {
    Ok(match (ty, v) {
        (Ty::Int, Value::Int(i)) => Atom::Int(*i),
        (Ty::Float, Value::Float(x)) => Atom::Float(*x),
        (Ty::Float, Value::Int(i)) => Atom::Float(*i as f64),
        (Ty::Bool, Value::Bool(b)) => Atom::Bool(*b),
        (Ty::Char, Value::Char(c)) => Atom::Char(*c),
        (Ty::Box(t), _) if matches!(**t, Ty::Tuple(_)) => {
            return Err("a box holding a tuple, which .xtln cannot write".into());
        }
        (Ty::Box(t), Value::Boxed(x)) => Atom::Box(Box::new(from_value(x, t)?)),
        _ => return Err(format!("a value that is not of type {ty}")),
    })
}
