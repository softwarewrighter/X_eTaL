//! Scalars, tuples and the strings in them.

use crate::vector::array;
use crate::write::{WriteError, Written, fail};
use crate::{Atom, Data};

/// The column a tuple's one-line form may reach before it is laid out a
/// part per line.
const WIDTH: usize = 72;

/// A value's form: on one line, or, for a tuple too long for one, a
/// part per line, each indented two spaces more than its tuple.
pub fn form(d: &Data) -> Written {
    laid(d, 0, WIDTH)
}

/// The form of `d` starting at column `at`, a tuple laid out a part
/// per line when its one-line form would pass column `width`.
fn laid(d: &Data, at: usize, width: usize) -> Written {
    match d {
        Data::Scalar(a) => atom(a),
        Data::Array(a) => array(a),
        Data::Tuple(ps) if ps.len() < 2 => fail("a tuple has two or more parts (TU1)"),
        Data::Tuple(ps) => {
            let flat: Vec<String> = ps
                .iter()
                .map(|p| laid(p, 0, usize::MAX))
                .collect::<Result<_, WriteError>>()?;
            let one = format!("({})", flat.join(", "));
            if at + one.chars().count() <= width {
                return Ok(one);
            }
            // A pair keeps its first part on the opening line when that is
            // a scalar or a text: ("key", (...)), its value laid out below.
            if let ([first, second], [head, _]) = (&ps[..], &flat[..])
                && !matches!(first, Data::Tuple(_))
                && matches!(second, Data::Tuple(_))
            {
                return Ok(format!("({head}, {})", laid(second, at, width)?));
            }
            let pad = " ".repeat(at + 2);
            let parts: Result<Vec<String>, WriteError> = ps
                .iter()
                .map(|p| Ok(format!("{pad}{}", laid(p, at + 2, width)?)))
                .collect();
            Ok(format!("(\n{}\n{})", parts?.join(",\n"), " ".repeat(at)))
        }
    }
}

/// One item's form.
pub(crate) fn atom(a: &Atom) -> Written {
    match a {
        Atom::Int(i) => int(*i),
        Atom::Float(x) => float(*x),
        Atom::Bool(b) => Ok(if *b { "1 = 1" } else { "1 = 0" }.into()),
        Atom::Char(c) => Ok(format!("f_irst {}", quoted(&c.to_string())?)),
        Atom::Box(d) if matches!(**d, Data::Tuple(_)) => {
            fail("a box holds an array or a scalar, not a tuple")
        }
        Atom::Box(d) => Ok(format!("e_nclose {}", form(d)?)),
    }
}

fn int(i: i64) -> Written {
    if i == i64::MIN {
        return fail("the least Int has no literal");
    }
    Ok(i.to_string())
}

fn float(x: f64) -> Written {
    if !x.is_finite() {
        return fail(format!("{x} has no literal"));
    }
    Ok(format!("{x:?}"))
}

/// A string literal of `s`, with the escapes X_eTaL reads.
pub(crate) fn quoted(s: &str) -> Written {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            c if c != '\r' && hidden(c).is_none() => out.push(c),
            c => {
                return fail(format!(
                    "the character U+{:04X} cannot be written in a string (XN14)",
                    c as u32
                ));
            }
        }
    }
    out.push('"');
    Ok(out)
}

/// What `c` is when a `.xtln` file may not hold it: a control character
/// (tab and line ends aside), or one that changes the direction text is
/// shown in, so that a file would display other than it is (XN14).
/// The writer escapes tab and newline and writes every other character
/// the reader accepts as itself.
pub fn hidden(c: char) -> Option<&'static str> {
    match c {
        '\t' | '\n' | '\r' => None,
        c if c.is_control() => Some("a control character"),
        '\u{061C}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{202A}'..='\u{202E}'
        | '\u{2066}'..='\u{2069}' => {
            Some("a character that changes the direction text is shown in")
        }
        _ => None,
    }
}
