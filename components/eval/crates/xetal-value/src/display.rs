//! Printed results (lang-choices 10a). A tuple prints on one line,
//! `(1 2 3, 4.5)`, when every part does; otherwise one block per part,
//! introduced by its position, a tall part's lines indented under it
//! (TU6):
//!
//! ```text
//! (1:
//!  1 2 3
//!  4 5 6
//! , 2: 4.5)
//! ```

use std::fmt;

use xetal_array::{Kind, layout};

use crate::Value;
use crate::shown::{nested, shown};

impl fmt::Display for Value<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(i) => write!(f, "{i}"),
            Value::Float(x) if x.is_finite() && x.fract() == 0.0 => write!(f, "{x}.0"),
            Value::Float(x) => write!(f, "{x}"),
            Value::Bool(b) => f.write_str(if *b { "1" } else { "0" }),
            Value::Char(c) => write!(f, "{c}"),
            Value::Byte(b) => write!(f, "0x{b:02x}"),
            Value::Tag(ty, i) => f.write_str(&crate::tags::name(ty, *i)),
            Value::Event(e) => write!(f, "{e}"),
            Value::Unit => f.write_str("@"),
            Value::Boxed(_) | Value::Array(_) if nested(self) => {
                f.write_str(&xetal_grid::display(&shown(self)).join("\n"))
            }
            Value::Boxed(x) => write!(f, "{x}"),
            Value::Array(a) => {
                let cells: Vec<String> = a.data().iter().map(ToString::to_string).collect();
                let chars = a.data().iter().all(|v| matches!(v, Value::Char(_)));
                let sep = if chars && !cells.is_empty() { "" } else { " " };
                f.write_str(&layout(a.shape(), &cells, sep))
            }
            Value::Closure(_) | Value::Prim(_) => f.write_str("<function>"),
            Value::Error(e) => write!(f, "error[{}]: {}", e.code, e.message),
            Value::Outcome(_) => f.write_str("<outcome>"),
            Value::Tuple(parts) => f.write_str(&tuple_text(parts)),
            Value::View(v) => write!(f, "{}", Value::Array(std::rc::Rc::new(v.items()))),
            Value::Range(p) => match crate::range_array(p) {
                Ok(a) => write!(f, "{}", Value::Array(std::rc::Rc::new(a))),
                Err(_) => write!(
                    f,
                    "<{} items from {} by {}>",
                    p.count(),
                    p.start(),
                    p.step()
                ),
            },
        }
    }
}

/// Any value as DISPLAY draws it, flat arrays framed too (`d_isplay`);
/// a simple scalar is its printed text.
pub fn picture(v: &Value<'_>) -> Vec<String> {
    xetal_grid::display(&shown(v))
}

/// A value as a result prints: boxed when `--box` (or Boxed) is on and
/// it is an array, else as it displays.
pub fn printed(v: &Value<'_>) -> String {
    match v {
        Value::Array(_) | Value::Boxed(_) if xetal_grid::boxed() => picture(v).join("\n"),
        other => other.to_string(),
    }
}

/// The printed text of a tuple with these parts.
fn tuple_text(parts: &[Value<'_>]) -> String {
    let texts: Vec<String> = parts.iter().map(part_text).collect();
    if texts.iter().all(|t| !t.contains('\n')) {
        return format!("({})", texts.join(", "));
    }
    let mut out = String::new();
    for (i, part) in texts.iter().enumerate() {
        let lead = if i == 0 { "(" } else { "\n, " };
        out.push_str(&format!("{lead}{}:", i + 1));
        out.push_str(&block(part));
    }
    let tall_last = texts.last().is_some_and(|t| t.contains('\n'));
    out.push_str(if tall_last { "\n)" } else { ")" });
    out
}

/// A tuple's part as printed: a text (a Char scalar or vector) quoted
/// as it is written, escapes and all, so `"10"` never reads as the Int
/// 10 beside it (the user, 2026-12-14); when boxed, its frame says so.
fn part_text(v: &Value<'_>) -> String {
    let a = crate::as_array(v);
    let chars = a.data().iter().all(|x| matches!(x, Value::Char(_)));
    let text = a.rank() <= 1 && chars && (!a.data().is_empty() || a.kind() == Kind::Char);
    if !text || xetal_grid::boxed() || matches!(v, Value::Boxed(_)) {
        return printed(v);
    }
    let mut out = String::from("\"");
    for item in a.data() {
        if let Value::Char(c) = item {
            match c {
                '"' | '\\' => out.extend(['\\', *c]),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                c => out.push(*c),
            }
        }
    }
    out.push('"');
    out
}

/// A part after its position: a line on the same line, a block on the
/// lines below, each indented by one space.
fn block(part: &str) -> String {
    if part.contains('\n') {
        part.lines().map(|l| format!("\n {l}")).collect()
    } else {
        format!(" {part}")
    }
}

/// `v` as the language sees it, for a tool that shows values (a
/// debugger's variables): a window or a range made its array; a range
/// too long for one is left as it is (it prints its ends).
pub fn settled<'a>(v: &Value<'a>) -> Value<'a> {
    match v {
        Value::View(w) => Value::Array(std::rc::Rc::new(w.items())),
        Value::Range(p) => {
            crate::range_array(p).map_or_else(|_| v.clone(), |a| Value::Array(std::rc::Rc::new(a)))
        }
        other => other.clone(),
    }
}
