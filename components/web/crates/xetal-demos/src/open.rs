//! What Open offers: the demos and the tour, built in; the standard
//! libraries, named as `u_se<` finds them (`Stats.xtl`); X_eTaL-libraries'
//! collection; and the files saved in the store (local storage, in the
//! browser).

use crate::{DEMOS, Demo};

/// The choices, as (group, value, label), group by group: Demos (the
/// tour, the empty editor, then the top folder's demos), Classics (shown
/// without their folder), Libraries, X_eTaL-libraries (the collection's
/// libraries) and its demos, Misc (any other folder), Your files;
/// each group alphabetical. A value is `demo:N`, `lib:Name` (a
/// library), `macros:Name` (a macro library), `coll:File` (one of the
/// collection's files) or `file:path`, and
/// [`open`] reads it.
pub fn choices(saved: &[String]) -> Vec<(&'static str, String, String)> {
    let by_label = |mut group: Vec<(&'static str, String, String)>| {
        group.sort_by_key(|(_, _, label)| label.to_lowercase());
        group
    };
    let demo = |(i, d): (usize, &Demo)| match d.name.split_once('/') {
        None => ("Demos", format!("demo:{i}"), d.name.to_string()),
        Some(("classics", name)) => ("Classics", format!("demo:{i}"), name.to_string()),
        Some(_) => ("Misc", format!("demo:{i}"), d.name.to_string()),
    };
    let mut demos: Vec<_> = DEMOS.iter().enumerate().map(demo).collect();
    let rest = demos.split_off(2.min(demos.len()));
    let pick = |g: &str| by_label(rest.iter().filter(|c| c.0 == g).cloned().collect());
    let lib =
        |kind: &str, ext: &str, n: &str| ("Libraries", format!("{kind}:{n}"), format!("{n}.{ext}"));
    let libs = xetal_libs::LIBRARIES
        .iter()
        .map(|(n, _)| lib("lib", "xtl", n));
    let macros = xetal_libs::MACROS
        .iter()
        .map(|(n, _)| lib("macros", "xtlm", n));
    let libs = by_label(libs.chain(macros).collect());
    let collection = xetal_collection::LIBRARIES
        .iter()
        .map(|(n, _)| ("X_eTaL-libraries", format!("coll:{n}"), n.to_string()))
        .chain(
            xetal_collection::DEMOS
                .iter()
                .map(|(n, _)| ("X_eTaL-libraries demos", format!("coll:{n}"), n.to_string())),
        );
    let collection: Vec<_> = collection.collect();
    let files = by_label(
        saved
            .iter()
            .map(|p| ("Your files", format!("file:{p}"), p.clone()))
            .collect(),
    );
    [
        demos,
        pick("Demos"),
        pick("Classics"),
        libs,
        collection,
        pick("Misc"),
        files,
    ]
    .concat()
}

/// The name and text of a choice.
pub fn open(value: &str) -> Option<(String, String)> {
    match value.split_once(':')? {
        ("demo", i) => DEMOS
            .get(i.parse::<usize>().ok()?)
            .map(|d| (d.name.into(), d.text.into())),
        ("lib", n) => xetal_libs::standard(n).map(|t| (format!("{n}.xtl"), t.into())),
        ("macros", n) => xetal_libs::standard_macros(n).map(|t| (format!("{n}.xtlm"), t.into())),
        ("file", p) => xetal_store::read(p).ok().map(|t| (p.to_string(), t)),
        ("coll", p) => xetal_collection::library(p)
            .or_else(|| xetal_collection::demo(p))
            .map(|t| (p.to_string(), t.into())),
        _ => None,
    }
}
