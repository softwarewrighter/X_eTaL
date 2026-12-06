//! What an example value says for `[]X_GET`: its type, when the
//! program's types did not give it, and its field names.

use xetal_array::Kind;
use xetal_value::{Value, as_array};
use xetal_xtln_data::{Data, Ty};

/// The type of the example `v`, as far as its value tells it. An empty
/// array of numbers or of boxes does not tell its items' type when the
/// program runs, so it is an error naming what to write instead.
pub fn example_ty(v: &Value<'_>) -> Result<Ty, String> {
    Ok(match v {
        Value::Int(_) | Value::Range(_) => Ty::Int,
        Value::Float(_) => Ty::Float,
        Value::Bool(_) => Ty::Bool,
        Value::Char(_) => Ty::Char,
        Value::Boxed(x) => Ty::Box(Box::new(example_ty(x)?)),
        Value::Tuple(ps) => Ty::Tuple(ps.iter().map(example_ty).collect::<Result<_, _>>()?),
        Value::Array(_) | Value::View(_) => {
            let a = as_array(v);
            match (a.data().first(), a.kind()) {
                (Some(item), _) => example_ty(item)?,
                (None, Kind::Char) => Ty::Char,
                (None, _) => {
                    return Err("an empty array does not say its items' type when the \
                                program runs: give it one item (`1 r_eshape 0.0`)"
                        .into());
                }
            }
        }
        _ => return Err("the example is not data (a function or a system value)".into()),
    })
}

/// The first field name that differs between the example and `d`, as
/// an error: a pair whose first part is a text names a field (XN7).
pub fn same_names(example: &Value<'_>, d: &Data) -> Result<(), String> {
    let (Value::Tuple(ps), Data::Tuple(ds)) = (example, d) else {
        return Ok(());
    };
    if let ([name, _], [Data::Array(a), _]) = (&ps[..], &ds[..])
        && let (Some(want), Some(got)) = (text_of(name), a_text(a))
        && want != got
    {
        return Err(format!("the field `{got}` where the example has `{want}`"));
    }
    ps.iter().zip(ds).try_for_each(|(p, d)| same_names(p, d))
}

/// The text a value is, if it is one.
fn text_of(v: &Value<'_>) -> Option<String> {
    match v {
        Value::Char(c) => Some(c.to_string()),
        Value::Array(_) | Value::View(_) => {
            let a = as_array(v);
            (a.rank() == 1 && a.kind() == Kind::Char).then(|| {
                a.data()
                    .iter()
                    .filter_map(|c| match c {
                        Value::Char(c) => Some(*c),
                        _ => None,
                    })
                    .collect()
            })
        }
        _ => None,
    }
}

/// The text an array of data is, if it is one.
fn a_text(a: &xetal_xtln_data::Array) -> Option<String> {
    (a.ty == Ty::Char && a.shape.len() == 1).then(|| {
        a.items
            .iter()
            .filter_map(|i| match i {
                xetal_xtln_data::Atom::Char(c) => Some(*c),
                _ => None,
            })
            .collect()
    })
}

/// The first place where `d` is shaped otherwise than the example: a
/// scalar for an array or an array of another rank, at the top or in a
/// tuple's parts (a type says neither).
pub fn same_shape(example: &Value<'_>, d: &Data) -> Result<(), String> {
    let rank = |v: &Value<'_>| match v {
        Value::Array(_) | Value::Range(_) | Value::View(_) => as_array(v).rank(),
        _ => 0,
    };
    let (want, got) = match (example, d) {
        (Value::Tuple(ps), Data::Tuple(ds)) => {
            return ps.iter().zip(ds).try_for_each(|(p, d)| same_shape(p, d));
        }
        (_, Data::Array(a)) => (rank(example), a.shape.len()),
        (_, _) => (rank(example), 0),
    };
    let what = |r: usize| match r {
        0 => "a scalar".to_string(),
        1 => "a vector".to_string(),
        r => format!("an array of rank {r}"),
    };
    match want == got {
        true => Ok(()),
        false => Err(format!(
            "{} where the example has {}",
            what(got),
            what(want)
        )),
    }
}
