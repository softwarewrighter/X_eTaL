//! Scalars, arrays and tuples (XN2), and a file of named entries.

use crate::Ty;

/// One item: a number, a Bool, a character, or a box holding a value.
#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Box(Box<Data>),
}

/// An array of rank 1 or more: its items' type, its shape, and its
/// items in row-major order (as many as the shape holds).
#[derive(Debug, Clone, PartialEq)]
pub struct Array {
    pub ty: Ty,
    pub shape: Vec<usize>,
    pub items: Vec<Atom>,
}

/// A value: a scalar, an array, or a tuple of two or more values.
#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    Scalar(Atom),
    Array(Array),
    Tuple(Vec<Data>),
}

/// One `name := value` entry with the `##` lines just above it.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub name: String,
    pub doc: Vec<String>,
    pub value: Data,
}

/// A file: its own `##` block, then its entries in order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    pub doc: Vec<String>,
    pub entries: Vec<Entry>,
}

impl Atom {
    /// The item's type.
    pub fn ty(&self) -> Ty {
        match self {
            Atom::Int(_) => Ty::Int,
            Atom::Float(_) => Ty::Float,
            Atom::Bool(_) => Ty::Bool,
            Atom::Char(_) => Ty::Char,
            Atom::Box(d) => Ty::Box(Box::new(d.ty())),
        }
    }
}

impl Array {
    /// A vector of `items`, all of type `ty`.
    pub fn vector(ty: Ty, items: Vec<Atom>) -> Self {
        let shape = vec![items.len()];
        Array { ty, shape, items }
    }
}

impl Data {
    /// The value's type, as `xetal type` prints it.
    pub fn ty(&self) -> Ty {
        match self {
            Data::Scalar(a) => a.ty(),
            Data::Array(a) => a.ty.clone(),
            Data::Tuple(ps) => Ty::Tuple(ps.iter().map(Data::ty).collect()),
        }
    }

    /// A text: a Char vector.
    pub fn text(s: &str) -> Self {
        Data::Array(Array::vector(Ty::Char, s.chars().map(Atom::Char).collect()))
    }
}

impl Document {
    /// The value of the entry named `name`, if there is one.
    pub fn get(&self, name: &str) -> Option<&Data> {
        self.entries
            .iter()
            .find(|e| e.name == name)
            .map(|e| &e.value)
    }
}
