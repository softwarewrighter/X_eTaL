//! `g_lyphs` (ST8): a text's glyphs, one box each, as Unicode's extended
//! grapheme clusters (UAX 29) mark them: what a reader sees as one
//! character, though it may be several code points.

use std::rc::Rc;

use unicode_segmentation::UnicodeSegmentation;
use xetal_array::{Array, Kind};
use xetal_base::Diagnostic;
use xetal_value::{Value, as_array, to_value};

/// `g_lyphs t`: the glyphs of a text (a vector of characters, or one),
/// each a boxed Char vector, in order; `e_nlist` joins them back. A
/// character matrix is a rank error: it has no one reading order.
pub fn glyphs<'a>(x: &Value<'a>) -> Result<Value<'a>, Diagnostic> {
    let a = as_array(x);
    if a.rank() > 1 {
        let message = format!(
            "g_lyphs takes a text, a vector of characters; got rank {}",
            a.rank()
        );
        return Err(Diagnostic::new("rank", message));
    }
    let text: String = a.data().iter().map(character).collect::<Result<_, _>>()?;
    let boxes = text.graphemes(true).map(|g| {
        let chars = g.chars().map(Value::Char).collect();
        Value::Boxed(Rc::new(to_value(
            Array::vector(chars).with_kind(Kind::Char),
        )))
    });
    Ok(to_value(
        Array::vector(boxes.collect()).with_kind(Kind::Box),
    ))
}

/// One character of the text, or a type error (the checker rules this
/// out; the evaluator still never panics, rule 11).
fn character(v: &Value<'_>) -> Result<char, Diagnostic> {
    match v {
        Value::Char(c) => Ok(*c),
        other => Err(Diagnostic::new(
            "type",
            format!("g_lyphs takes characters, got {other}"),
        )),
    }
}
