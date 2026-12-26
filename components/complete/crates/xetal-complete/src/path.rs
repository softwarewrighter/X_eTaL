//! Libraries on the search path the text does not import (tier T2,
//! docs/completion-design.md 2.1, 2.2): their exports offered as
//! `alias:name`, each with the `u_se<` line as a further edit, and an
//! alias nothing imports answered by the library that recommends it.

use xetal_complete_index::{Entry, Export, Index};

use crate::library::imports;
use crate::names::offered;
use crate::word::{Candidate, Edit, Kind};

/// The exports matching `word` of every library on the path that
/// neither the text nor the session imports.
pub(crate) fn unimported(text: &str, session: &str, word: &str, index: &Index) -> Vec<Candidate> {
    let taken: Vec<(String, String)> = imports(session).chain(imports(text)).collect();
    let unused = |e: &&Entry| !taken.iter().any(|(_, name)| *name == e.name);
    index
        .entries()
        .iter()
        .filter(unused)
        .flat_map(|e| {
            let alias = free(&e.alias, &taken);
            let matching = e.exports.iter().filter(|x| offered(&x.name, word));
            matching
                .map(move |x| candidate(text, e, &alias, x))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `alias:rest` when nothing imports `alias`: the exports of the
/// libraries whose header recommends it.
pub(crate) fn missing(text: &str, alias: &str, rest: &str, index: &Index) -> Vec<Candidate> {
    index
        .entries()
        .iter()
        .filter(|e| e.alias == alias)
        .flat_map(|e| {
            let matching = e
                .exports
                .iter()
                .filter(|x| x.name.starts_with(rest) && x.name != rest);
            matching
                .map(|x| candidate(text, e, alias, x))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `alias:name` from library `e`, the import a further edit.
fn candidate(text: &str, e: &Entry, alias: &str, x: &Export) -> Candidate {
    let label = format!("{alias}:{}", x.name);
    let detail = match &x.doc {
        Some(doc) => format!("{} (adds an import): {doc}", e.name),
        None => format!("{} (adds an import)", e.name),
    };
    Candidate {
        edits: vec![import(text, alias, &e.name)],
        ..Candidate::of(&label, detail, Kind::Path)
    }
}

/// The alias `want`, or with a digit when the text or session already
/// uses it for another library (`s2`).
fn free(want: &str, taken: &[(String, String)]) -> String {
    let used = |a: &str| taken.iter().any(|(t, _)| t == a);
    match used(want) {
        false => want.to_string(),
        true => (2..)
            .map(|n| format!("{want}{n}"))
            .find(|a| !used(a))
            .unwrap_or_default(),
    }
}

/// The `u_se<` line for `name` as `alias`, where an import goes: after
/// the last import, else after the file's `##` header block and its
/// blank line, else first (after a `#!` line); never between a doc
/// block and the definition it documents.
fn import(text: &str, alias: &str, name: &str) -> Edit {
    let line = format!("\"{alias}:\" u_se< \"{name}\"");
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let lines: Vec<&str> = text.split('\n').collect();
    let after_use = lines.iter().rposition(|l| l.contains("u_se<"));
    let first = usize::from(lines.first().is_some_and(|l| l.starts_with("#!")));
    let doc = lines[first..]
        .iter()
        .take_while(|l| l.starts_with("##"))
        .count();
    let blank = doc > 0 && lines.get(first + doc).is_some_and(|l| l.trim().is_empty());
    let at_line = match (after_use, blank) {
        (Some(i), _) => i + 1,
        (None, true) => first + doc + 1,
        (None, false) => first,
    };
    match starts.get(at_line) {
        Some(&at) => Edit {
            at,
            delete: 0,
            insert: format!("{line}\n"),
        },
        None => Edit {
            at: text.len(),
            delete: 0,
            insert: format!("\n{line}"),
        },
    }
}
