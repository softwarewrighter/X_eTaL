//! The program and its files, built into the page, and the request
//! that runs it: the worker finds `Stone.xtl` and `Comparison.xtl` in
//! the files it is given (as `u_se<` looks beside the program) and
//! reads `data.xtln` (beside the program, QD9) through them too.

use xetal_runner::{Mode, Request};
use xetal_xtln::{Atom, Data};

const PROGRAM: &str = include_str!("../../../../../demos/rosetta/rosetta.xtl");
const STONE: &str = include_str!("../../../../../demos/rosetta/Stone.xtl");
const COMPARISON: &str = include_str!("../../../../../demos/rosetta/Comparison.xtl");
const DATA: &str = include_str!("../../../../../demos/rosetta/data.xtln");

/// A list's items as (key, display name), in order.
pub type Named = Vec<(String, String)>;

/// The idioms and languages of the data, each as (key, name), in order,
/// read from its four lists by the `.xtln` reader (the program reads
/// them through []L_IST; the page only needs them for its menus).
pub fn lists() -> (Named, Named) {
    let doc = xetal_xtln::read(DATA).unwrap_or_default();
    let list = |key: &str| -> Vec<String> {
        match doc.get(key) {
            Some(Data::Array(a)) => a
                .items
                .iter()
                .filter_map(|i| match i {
                    Atom::Box(d) => xetal_xtln_lib::text(d),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    };
    let pair = |keys: Vec<String>, names: Vec<String>| keys.into_iter().zip(names).collect();
    (
        pair(list("idioms"), list("idiomNames")),
        pair(list("languages"), list("languageNames")),
    )
}

/// The request that runs the stone: the program with its library and
/// data files, frames replacing one another.
pub fn request() -> Request {
    Request {
        src: PROGRAM.to_string(),
        seed: 1,
        mode: Mode::Run,
        boxed: false,
        frames: true,
        files: vec![
            ("Stone.xtl".into(), STONE.into()),
            ("Comparison.xtl".into(), COMPARISON.into()),
            ("data.xtln".into(), DATA.into()),
        ],
    }
}

/// Where the program says it stands, from its output: the last
/// `at IDIOM TOP BOTTOM` line, as the three keys.
/// The tour's mode as the program last printed it (`mode touring`,
/// `mode holding`, `mode paused: top`), for the page's badge.
pub fn mode(out: &str) -> Option<String> {
    let line = out.lines().rev().find(|l| l.starts_with("mode "))?;
    Some(line["mode ".len()..].to_string())
}

pub fn position(out: &str) -> Option<[String; 3]> {
    let line = out.lines().rev().find(|l| l.starts_with("at "))?;
    let mut words = line.split_whitespace().skip(1).map(String::from);
    Some([words.next()?, words.next()?, words.next()?])
}
