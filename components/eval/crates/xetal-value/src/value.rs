//! Runtime values and the persistent environment.

use std::cell::RefCell;
use std::rc::Rc;

use xetal_array::Array;
use xetal_core::{Expr, Param};

#[derive(Debug, Clone)]
pub enum Value<'a> {
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    /// A byte, 0 to 255 (T12): printed as 0x and two hex digits.
    Byte(u8),
    /// A value of a built-in enumerated type (QD6): the type's name and
    /// the value's index (`tags`).
    Tag(&'static str, u32),
    Unit,
    /// An array of rank 1 or more (a scalar is never an `Array`).
    Array(Rc<Array<Value<'a>>>),
    /// An Int vector kept as a progression (`r_ange`, `o_ffsets`): the
    /// same value as its items, which an operation that needs them
    /// makes (`dense`); invisible to the language.
    Range(xetal_progression::Progression),
    /// A window on a stored vector, as `d_rop` and `t_ake` give it
    /// (step 265): the same value as its items, which an operation that
    /// needs them makes (`dense`); invisible to the language.
    View(xetal_progression::View<Value<'a>>),
    /// An enclosed item of a nested array (A7, B14): a scalar holding a
    /// value, which may itself be an array.
    Boxed(Rc<Value<'a>>),
    Closure(Rc<Closure<'a>>),
    Prim(Rc<Prim<'a>>),
    /// An error caught by a trap (ER2): the diagnostic as it was raised.
    Error(Rc<xetal_base::Diagnostic>),
    /// A handler's outcome (ER2): what the trap does next.
    Outcome(Rc<Outcome<'a>>),
    /// An event from the host (RS1): what `[]E_VENT` gives.
    Event(Rc<crate::Event>),
    /// A tuple (TU1): two or more values side by side, each with its
    /// own type and shape; not an array.
    Tuple(Rc<[Value<'a>]>),
}

/// What a handler asks its trap to do (ER2).
#[derive(Debug)]
pub enum Outcome<'a> {
    /// The trap's value is this one.
    Recover(Value<'a>),
    /// Run the body again.
    Retry,
    /// Let this error go on.
    Halt(Rc<xetal_base::Diagnostic>),
    /// Go on from the warning with its value (ER3); an error for an
    /// error that is not a warning.
    Continue(Rc<xetal_base::Diagnostic>),
}

#[derive(Debug)]
pub struct Closure<'a> {
    pub param: &'a Param,
    pub lazy: bool,
    pub body: &'a Expr,
    pub env: Env<'a>,
}

/// A built-in, possibly partially applied.
#[derive(Debug, Clone)]
pub struct Prim<'a> {
    pub name: &'static str,
    pub arity: usize,
    pub args: Vec<Value<'a>>,
}

/// A variable's storage: shared so closures see `!` updates (M2).
#[derive(Debug, Clone)]
pub enum Slot<'a> {
    Value(Value<'a>),
    /// A lazy argument not yet needed (E1).
    Thunk(&'a Expr, Env<'a>),
    /// Being forced right now (a cycle means infinite recursion).
    Forcing,
    /// A recursive binding before its value exists.
    Empty,
}

#[derive(Debug)]
pub struct Frame<'a> {
    pub name: &'a str,
    pub slot: Rc<RefCell<Slot<'a>>>,
    pub next: Env<'a>,
}

/// A persistent (shared-tail) list of frames.
pub type Env<'a> = Option<Rc<Frame<'a>>>;

pub fn extend<'a>(env: &Env<'a>, name: &'a str, slot: Slot<'a>) -> Env<'a> {
    Some(Rc::new(Frame {
        name,
        slot: Rc::new(RefCell::new(slot)),
        next: env.clone(),
    }))
}

pub fn lookup<'a>(env: &Env<'a>, name: &str) -> Option<Rc<RefCell<Slot<'a>>>> {
    let mut frame = env.as_ref();
    while let Some(f) = frame {
        if f.name == name {
            return Some(f.slot.clone());
        }
        frame = f.next.as_ref();
    }
    None
}

/// `s` as a character vector, of the character kind even when empty
/// (T9): what every built-in that makes a text from a string gives.
pub fn text<'a>(s: &str) -> Value<'a> {
    let chars = s.chars().map(Value::Char).collect();
    Value::Array(Rc::new(
        Array::vector(chars).with_kind(xetal_array::Kind::Char),
    ))
}

/// `b` as a Byte vector, of the Byte kind even when empty (T12): what
/// the built-ins that read files of bytes give.
pub fn bytes<'a>(b: &[u8]) -> Value<'a> {
    let items = b.iter().copied().map(Value::Byte).collect();
    Value::Array(Rc::new(
        Array::vector(items).with_kind(xetal_array::Kind::Byte),
    ))
}
