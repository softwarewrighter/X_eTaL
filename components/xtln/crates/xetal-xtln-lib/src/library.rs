//! The library a data file is imported as.

use std::collections::BTreeMap;

use crate::Objects;

use xetal_xtln::{Document, form, read};

use crate::leaves::{Leaf, leaves};

/// One field of an object: its key, and the export it is bound to.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub key: String,
    pub name: String,
}

/// A data file as a library: its text, and the fields of each object
/// among its entries and leaves, by the object's export name.
#[derive(Debug, Clone, Default)]
pub struct DataLib {
    pub text: String,
    pub objects: Objects,
}

/// The data file `src` (named `file` in errors) as a library: a `##`
/// block, then `l:name := value` for each entry and each leaf, every
/// value written by the canonical writer. An error when the reader
/// refuses the file, when it has no entry, or when two exports would
/// have one name.
pub fn library(src: &str, file: &str) -> Result<DataLib, String> {
    let doc = read(src).map_err(|e| format!("{file}:{}: {}", e.line(src), e.message))?;
    if doc.entries.is_empty() {
        return Err(format!("{file} has no entries to import"));
    }
    let (mut all, mut index) = (Vec::new(), Vec::new());
    for e in &doc.entries {
        leaves(&e.name, &e.value, &mut all, &mut index);
    }
    distinct(&doc, &all)?;
    let mut text = format!("## The data file {file}, imported with d_ata< (XN10).\n\n");
    text += &entries(&doc, file)?;
    for leaf in &all {
        text += &format!("## The field {:?} of {}.\n", leaf.key, leaf.object);
        text += &export(&leaf.name, &form(leaf.value).map_err(|e| e.0)?);
    }
    Ok(DataLib {
        text,
        objects: index.into_iter().collect(),
    })
}

/// Each entry as an export, with its doc lines; a line that would be
/// read as an example (`>>`) or a macro's contract is not copied, so a
/// data file's text is never run.
fn entries(doc: &Document, file: &str) -> Result<String, String> {
    let mut text = String::new();
    for e in &doc.entries {
        text += &format!("## The entry {} of {file}.\n", e.name);
        for line in &e.doc {
            let line = line.trim_start();
            let contract = line
                .split_whitespace()
                .next()
                .is_some_and(|w| w.ends_with(':'));
            let kept = !(line.starts_with(">>") || contract);
            if kept && !line.is_empty() {
                text += &format!("## {line}\n");
            }
        }
        text += &export(&e.name, &form(&e.value).map_err(|e| e.0)?);
    }
    Ok(text)
}

/// `l:name := value` and a blank line.
fn export(name: &str, value: &str) -> String {
    format!("l:{name} := {value}\n\n")
}

/// No leaf named as an entry or another leaf.
fn distinct(doc: &Document, all: &[Leaf]) -> Result<(), String> {
    let mut seen: BTreeMap<&str, String> = doc
        .entries
        .iter()
        .map(|e| (e.name.as_str(), format!("the entry {}", e.name)))
        .collect();
    for leaf in all {
        let what = format!("the field {:?} of {}", leaf.key, leaf.object);
        if let Some(before) = seen.insert(&leaf.name, what.clone()) {
            return Err(format!(
                "{what} and {before} would both be named {}; rename one in the file (f_ield< finds a field by its key)",
                leaf.name
            ));
        }
    }
    Ok(())
}
