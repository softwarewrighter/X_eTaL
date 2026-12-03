//! The type of a value, as `xetal type` prints it.

use std::fmt;

/// An item's type: an array's type is its items' (`Int` for an Int
/// vector), a box's is `Box` of what it holds, a tuple's its parts'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ty {
    Int,
    Float,
    Bool,
    Char,
    Box(Box<Ty>),
    Tuple(Vec<Ty>),
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ty::Int => f.write_str("Int"),
            Ty::Float => f.write_str("Float"),
            Ty::Bool => f.write_str("Bool"),
            Ty::Char => f.write_str("Char"),
            Ty::Box(t) if matches!(**t, Ty::Box(_)) => write!(f, "Box ({t})"),
            Ty::Box(t) => write!(f, "Box {t}"),
            Ty::Tuple(ts) => {
                let parts: Vec<String> = ts.iter().map(ToString::to_string).collect();
                write!(f, "({})", parts.join(", "))
            }
        }
    }
}
