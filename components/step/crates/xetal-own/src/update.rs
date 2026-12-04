//! `x! := x! a_mend (p, v)` and `x! := x! c_at y` (DS3, X1): the
//! variable's array changed where it lies when nothing else holds it,
//! so n such updates cost O(n), not O(n^2). The value is the one the
//! built-in gives: a shared array (an alias, an old version, a
//! debugger's journal) is copied as before, and on an error the
//! variable keeps its old value.

use std::cell::RefCell;
use std::io::Write;

use xetal_arith::Rng;
use xetal_base::{Diagnostic, Span};
use xetal_value::{Slot, Value};

/// A `!` variable given its new value: `v` itself, or with `update`
/// the result of that built-in with the variable on the left and `v` on
/// the right.
pub fn assign<'a>(
    slot: &RefCell<Slot<'a>>,
    update: Option<(&'static str, Span)>,
    v: Value<'a>,
    out: &mut dyn Write,
    rng: &mut Rng,
) -> Result<(), Diagnostic> {
    match update {
        Some(how) => self::update(slot, how, v, out, rng),
        None => {
            slot.replace(Slot::Value(v));
            Ok(())
        }
    }
}

/// The variable in `slot` (holding a value) given `name`'s result with
/// it on the left and `right` on the right.
pub fn update<'a>(
    slot: &RefCell<Slot<'a>>,
    (name, span): (&'static str, Span),
    right: Value<'a>,
    out: &mut dyn Write,
    rng: &mut Rng,
) -> Result<(), Diagnostic> {
    let Slot::Value(left) = slot.replace(Slot::Empty) else {
        return Err(
            Diagnostic::new("internal", "an update of a variable with no value").with_span(span),
        );
    };
    let mut args = vec![left, right];
    let result = computed(name, &mut args, span, out, rng);
    let [left, _] = <[Value<'a>; 2]>::try_from(args).map_err(|_| internal(span))?;
    match result {
        Ok(v) => {
            slot.replace(Slot::Value(v));
            Ok(())
        }
        Err(d) => {
            slot.replace(Slot::Value(left));
            Err(d)
        }
    }
}

/// `name` applied as the machine applies it, in place when it can be:
/// on an error `args` is as it was.
fn computed<'a>(
    name: &'static str,
    args: &mut [Value<'a>],
    span: Span,
    out: &mut dyn Write,
    rng: &mut Rng,
) -> Result<Value<'a>, Diagnostic> {
    if let Some(v) = xetal_range::call(name, args) {
        return Ok(v);
    }
    if let Some(done) = xetal_assemble::in_place(name, args, span) {
        return done;
    }
    let dense = xetal_range::dense_args(args.to_vec(), span)?;
    xetal_prim::call(name, &dense, span, out, rng)
}

fn internal(span: Span) -> Diagnostic {
    Diagnostic::new("internal", "an update lost its arguments").with_span(span)
}
