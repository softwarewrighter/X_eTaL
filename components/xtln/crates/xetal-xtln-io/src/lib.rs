//! `[]X_GET`, `[]X_PUT` and `[]X_TEXT` (XN12, XN15), `[]X_READ` and
//! `[]X_SHOW` (X26): `.xtln` data read and written while a program
//! runs, in files or in memory. The type of the value read or
//! written is the program's, fixed where it is compiled and passed in
//! as text (`xetal-elab`); a program run untyped gives the example
//! alone, and an example that does not say its type is refused. A
//! relative path is found beside the program (QD9).

mod get;
mod memory;
mod place;
mod put;

use xetal_base::{Diagnostic, Span};
use xetal_value::Value;

/// Call the `.xtln` built-in `name` on its arguments, if it is one.
pub fn call<'a>(
    name: &str,
    args: &[Value<'a>],
    span: Span,
) -> Option<Result<Value<'a>, Diagnostic>> {
    let at = |d: Diagnostic| d.with_span(span);
    Some(match (name, args) {
        ("[]X_GET", [left, example]) => get::get(left, example, span.start).map_err(at),
        ("[]X_TEXT", [left]) => get::text(left, span.start).map_err(at),
        ("[]X_READ", [left, example]) => memory::read(left, example).map_err(at),
        ("[]X_SHOW", [value]) => memory::show(value).map_err(at),
        ("[]X_PUT", [left, pair]) => put::put(left, pair, span.start).map_err(at),
        _ => return None,
    })
}
