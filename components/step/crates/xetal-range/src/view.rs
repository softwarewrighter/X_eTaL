//! Take, drop, count, shape, first and select through a window on a
//! stored vector (step 265), so a read after a drop costs what it reads.
//! `None` declines: the caller gives the built-in the items.

use std::rc::Rc;

use xetal_array::Array;
use xetal_progression::View;
use xetal_value::Value;

pub(crate) fn call<'a>(name: &str, args: &[Value<'a>]) -> Option<Value<'a>> {
    match (name, args) {
        ("t_ake" | "d_rop", [Value::Int(n), Value::Array(a)]) => {
            let (start, len) = window(name, *n, a.data().len())?;
            View::of(a, start, len).map(Value::View)
        }
        ("t_ake" | "d_rop", [Value::Int(n), Value::View(v)]) => {
            let (start, len) = window(name, *n, v.len())?;
            Some(match v.window(start, len)? {
                Ok(w) => Value::View(w),
                Err(items) => Value::Array(Rc::new(items)),
            })
        }
        ("t_ally", [Value::View(v)]) => i64::try_from(v.len()).ok().map(Value::Int),
        ("s_hape", [Value::View(v)]) => {
            let n = Value::Int(i64::try_from(v.len()).ok()?);
            Some(Value::Array(Rc::new(Array::vector(vec![n]))))
        }
        ("f_irst", [Value::View(v)]) => v.at(0).cloned(),
        ("s_elect", [Value::Int(i), Value::View(v)]) => {
            v.at(usize::try_from(i.checked_sub(1)?).ok()?).cloned()
        }
        _ => None,
    }
}

/// Where `n t_ake` or `n d_rop` of `len` items keeps them, as a start
/// and a count; `None` for an overtake, which pads.
fn window(name: &str, n: i64, len: usize) -> Option<(usize, usize)> {
    let k = usize::try_from(n.unsigned_abs()).ok()?;
    match (name, n >= 0) {
        ("t_ake", true) => (k <= len).then_some((0, k)),
        ("t_ake", false) => (k <= len).then(|| (len - k, k)),
        (_, true) => Some((k.min(len), len - k.min(len))),
        (_, false) => Some((0, len - k.min(len))),
    }
}
