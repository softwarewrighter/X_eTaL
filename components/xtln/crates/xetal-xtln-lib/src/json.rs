//! A data file as JSON (`xetal data --json`), for tools in other
//! languages: one reader, whatever reads its output.

use xetal_xtln::{Atom, Data, Document, Ty};

use crate::leaves::fields;

/// The document as a JSON object of its entries, an entry a line. An
/// object (XN7) is a JSON object; a text, or each row of a Char matrix,
/// a JSON string; any other array nested JSON arrays by its shape; a
/// tuple an array; a box its content; a Bool `true` or `false`.
pub fn json(doc: &Document) -> String {
    let entries: Vec<String> = doc
        .entries
        .iter()
        .map(|e| format!("  {}: {}", string(&e.name), value(&e.value)))
        .collect();
    match entries.is_empty() {
        true => "{}\n".into(),
        false => format!("{{\n{}\n}}\n", entries.join(",\n")),
    }
}

fn value(d: &Data) -> String {
    if let Some(fs) = fields(d) {
        let fs: Vec<String> = fs
            .iter()
            .map(|(k, v)| format!("{}: {}", string(k), value(v)))
            .collect();
        return format!("{{{}}}", fs.join(", "));
    }
    match d {
        Data::Scalar(a) => atom(a),
        Data::Tuple(ps) => list(ps.iter().map(value)),
        Data::Array(a) => nested(&a.ty, &a.shape, &a.items),
    }
}

/// Items in row-major order as arrays nested by `shape`; the last axis
/// of characters a string.
fn nested(ty: &Ty, shape: &[usize], items: &[Atom]) -> String {
    match shape {
        [_] if *ty == Ty::Char => {
            let s: String = items
                .iter()
                .filter_map(|i| match i {
                    Atom::Char(c) => Some(*c),
                    _ => None,
                })
                .collect();
            string(&s)
        }
        [_] => list(items.iter().map(atom)),
        [n, rest @ ..] => {
            let size: usize = rest.iter().product();
            list((0..*n).map(|i| nested(ty, rest, &items[i * size..(i + 1) * size])))
        }
        [] => "[]".into(),
    }
}

fn atom(a: &Atom) -> String {
    match a {
        Atom::Int(i) => i.to_string(),
        Atom::Float(x) => format!("{x:?}"),
        Atom::Bool(b) => b.to_string(),
        Atom::Char(c) => string(&c.to_string()),
        Atom::Box(d) => value(d),
    }
}

fn list(items: impl Iterator<Item = String>) -> String {
    format!("[{}]", items.collect::<Vec<_>>().join(", "))
}

/// `s` as a JSON string.
fn string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\t' => out += "\\t",
            c if (c as u32) < 0x20 => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
