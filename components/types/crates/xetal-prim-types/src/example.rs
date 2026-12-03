//! The built-ins that read and write `.xtln` data at run time (XN12):
//! the type of the value each reads or writes, fixed where the program
//! is compiled and passed to it as text (`xetal-elab`).

use xetal_ty::Type;

/// The built-ins given their value's type when the program runs.
pub const XTLN_IO: [&str; 2] = ["[]X_GET", "[]X_PUT"];

/// Within `t`, the type of a use of `name` (one of [`XTLN_IO`]), the
/// type of the value it reads or writes: `[]X_GET`'s result, the value
/// in `[]X_PUT`'s pair.
pub fn xtln_value(name: &str, t: &Type) -> Option<Type> {
    let Type::Fn(_, rest) = t else { return None };
    let Type::Fn(right, result) = &**rest else {
        return None;
    };
    match (name, &**right) {
        ("[]X_GET", _) => Some((**result).clone()),
        ("[]X_PUT", Type::Tuple(parts)) if parts.len() == 2 => Some(parts[1].clone()),
        _ => None,
    }
}

/// `t` as `.xtln`'s types are written (`Box (Box Char)`, `(Char, Int)`),
/// or what keeps it from being one: a part still unknown where the
/// program is compiled (the use is in a function that takes any type
/// there), a box holding a tuple, or a part that is not data.
pub fn data_text(t: &Type) -> Result<String, String> {
    data(t)?;
    Ok(t.to_string())
}

fn data(t: &Type) -> Result<(), String> {
    match t {
        Type::Int | Type::Float | Type::Bool | Type::Char => Ok(()),
        Type::Box(inner) if matches!(**inner, Type::Tuple(_)) => {
            Err("a box holding a tuple, which .xtln does not write".into())
        }
        Type::Box(inner) => data(inner),
        Type::Tuple(parts) => parts.iter().try_for_each(data),
        Type::Var(_) => Err("not known where the program is compiled".into()),
        other => Err(format!("{other}, which is not data")),
    }
}
