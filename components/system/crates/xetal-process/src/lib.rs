//! Running a command (QD12): `input []R_UN words` starts the program
//! `words` names (a list of boxed texts: the program, then each
//! argument; no shell), waits for it and gives a tuple of its exit
//! status, what it wrote to standard output and to standard error.
//! `input` is `@` (no standard input) or a text given to the command.

mod allowed;
mod args;
mod run;

use std::rc::Rc;

use xetal_base::{Diagnostic, Span};
use xetal_value::Value;

/// Call the command built-in `name` on `args`, if it is one.
pub fn call<'a>(
    name: &str,
    args: &[Value<'a>],
    span: Span,
) -> Option<Result<Value<'a>, Diagnostic>> {
    let result = match (name, args) {
        ("[]R_UN", [input, words]) => command(input, words),
        _ => return None,
    };
    Some(result.map_err(|d| d.with_span(span)))
}

/// `input []R_UN words`: the command's `(status, output, errors)`.
fn command<'a>(input: &Value<'a>, words: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    allowed::check()?;
    let (input, words) = (args::input(input)?, args::words(words)?);
    let done = run::run(&words, input.as_deref())?;
    let parts = [
        Value::Int(done.status),
        xetal_value::text(&done.output),
        xetal_value::text(&done.errors),
    ];
    Ok(Value::Tuple(Rc::from(parts)))
}
