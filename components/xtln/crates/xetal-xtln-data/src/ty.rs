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

impl Ty {
    /// The type written as `xetal type` prints it (`Box (Box Char)`,
    /// `(Char, Int)`), or none for text that is not such a type: one
    /// with a variable, a function or `Unit` is not.
    pub fn parse(text: &str) -> Option<Ty> {
        let spaced = text
            .replace('(', " ( ")
            .replace(')', " ) ")
            .replace(',', " , ");
        let mut words: Vec<&str> = spaced.split_whitespace().rev().collect();
        let t = whole(&mut words)?;
        words.is_empty().then_some(t)
    }
}

/// A type, or a tuple of them, between the words left (last first).
fn whole(words: &mut Vec<&str>) -> Option<Ty> {
    Some(match words.pop()? {
        "Int" => Ty::Int,
        "Float" => Ty::Float,
        "Bool" => Ty::Bool,
        "Char" => Ty::Char,
        "Box" => Ty::Box(Box::new(whole(words)?)),
        "(" => {
            let mut parts = vec![whole(words)?];
            while words.last() == Some(&",") {
                words.pop();
                parts.push(whole(words)?);
            }
            (words.pop()? == ")").then_some(())?;
            match parts.len() {
                1 => parts.remove(0),
                _ => Ty::Tuple(parts),
            }
        }
        _ => return None,
    })
}
