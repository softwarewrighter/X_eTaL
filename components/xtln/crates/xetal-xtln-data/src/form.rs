//! Scalars, tuples and the strings in them.

use crate::vector::array;
use crate::write::{WriteError, Written, fail};
use crate::{Atom, Data};

/// A value's form.
pub fn form(d: &Data) -> Written {
    match d {
        Data::Scalar(a) => atom(a),
        Data::Array(a) => array(a),
        Data::Tuple(ps) if ps.len() < 2 => fail("a tuple has two or more parts (TU1)"),
        Data::Tuple(ps) => {
            let parts: Result<Vec<String>, WriteError> = ps.iter().map(form).collect();
            Ok(format!("({})", parts?.join(", ")))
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
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            c => {
                return fail(format!(
                    "the character U+{:04X} has no escape in a string",
                    c as u32
                ));
            }
        }
    }
    out.push('"');
    Ok(out)
}
