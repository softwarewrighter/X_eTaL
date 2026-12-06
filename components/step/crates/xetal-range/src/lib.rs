//! Built-ins that skip the items: on a range, kept a progression (step
//! 202, D211; `r_ange` and `o_ffsets` make one), and on a window of a
//! stored vector (`view`, step 265; `d_rop` and `t_ake` make one). The
//! operations here give a progression, a window or a scalar without the
//! items. `None` declines: the caller then gives the built-in the items
//! (`dense_args`) and calls it as usual, so results never differ.

mod arith;
mod dense;
mod make;
mod search;
mod shape;
mod view;

pub use dense::{dense, dense_args, dense_one, guard};

use xetal_value::Value;

/// A built-in applied to all its arguments, when a range lets it skip
/// the items; `None` otherwise.
pub fn call<'a>(name: &str, args: &[Value<'a>]) -> Option<Value<'a>> {
    make::call(name, args)
        .or_else(|| shape::call(name, args))
        .or_else(|| arith::call(name, args))
        .or_else(|| search::call(name, args))
        .or_else(|| view::call(name, args))
}
