//! Arrays with one owner, changed in place (DS3, X1; D236). Values stay
//! values: an array is changed only when nothing else can see it, so
//! aliases, old versions and a debugger's journal see what they saw.
//!
//! - A `!` variable updated from itself, `x! := x! a_mend (p, v)` or
//!   `x! := x! c_at y`, changes its array where it lies (`update`).
//! - A local's last use, found in Core (`last_uses`), moves its value
//!   out of the variable instead of sharing it, so a recursive loop's
//!   `u:f (s c_at k, k - 1)` hands `c_at` an array it alone holds.

mod backward;
mod lambdas;
mod scope;
mod strict;
mod update;

pub use lambdas::last_uses;
pub use update::{assign, update};

/// The built-ins a `!` variable is updated from itself by.
pub fn updates(name: &str) -> Option<&'static str> {
    ["a_mend", "c_at"].into_iter().find(|n| *n == name)
}

/// A node's identity while its program lives: where it is.
pub fn at(e: &xetal_core::Expr) -> usize {
    e as *const xetal_core::Expr as usize
}

/// A tuple's part `index`, taken when nothing else holds the tuple (a
/// moved pattern argument), else copied.
pub fn part<'a>(
    mut parts: std::rc::Rc<[xetal_value::Value<'a>]>,
    index: usize,
) -> xetal_value::Value<'a> {
    match std::rc::Rc::get_mut(&mut parts) {
        Some(parts) => std::mem::replace(&mut parts[index], xetal_value::Value::Unit),
        None => parts[index].clone(),
    }
}
