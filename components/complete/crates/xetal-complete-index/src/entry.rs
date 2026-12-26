//! One library of the index: its exports and its recommended alias.

use std::path::PathBuf;
use std::time::SystemTime;

use crate::text::{defined, doc_above};

/// An export (`l:` or `m:`), without its prefix, and its doc line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub name: String,
    pub doc: Option<String>,
}

/// A library: its name, where it was found (a directory, or
/// `standard`), the alias its header recommends, its exports, and
/// whether a file of it could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub place: String,
    pub alias: String,
    pub exports: Vec<Export>,
    pub failed: bool,
    /// Its files with their modification time and size, when on disk.
    pub(crate) files: Vec<(PathBuf, Option<(SystemTime, u64)>)>,
}

impl Entry {
    /// The library `name` from its texts (the `.xtl`, the `.xtlm`).
    pub fn read(name: &str, place: &str, texts: &[&str]) -> Entry {
        let exports = texts.iter().flat_map(|t| exports(t)).collect();
        let alias = texts
            .iter()
            .find_map(|t| recommended(name, t))
            .unwrap_or_else(|| initials(name));
        Entry {
            name: name.to_string(),
            place: place.to_string(),
            alias,
            exports,
            failed: false,
            files: Vec::new(),
        }
    }
}

/// The `l:` and `m:` definitions of `text`, with their doc lines.
fn exports(text: &str) -> Vec<Export> {
    let lines: Vec<&str> = text.lines().collect();
    defined(text)
        .into_iter()
        .filter_map(|(name, line)| {
            let bare = name
                .strip_prefix("l:")
                .or_else(|| name.strip_prefix("m:"))?;
            let doc = doc_above(&lines, line);
            Some(Export {
                name: bare.to_string(),
                doc,
            })
        })
        .collect()
}

/// The alias the header's import of `name` uses (`## "s:" u_se<
/// "Stats"`, or in a `## >>` example), if it has one.
fn recommended(name: &str, text: &str) -> Option<String> {
    let want = format!(":\" u_se< \"{name}\"");
    text.lines()
        .take_while(|l| l.starts_with('#'))
        .find_map(|line| {
            let end = line.find(&want)?;
            let open = line[..end].rfind('"')?;
            let alias = &line[open + 1..end];
            let ok = !alias.is_empty() && alias.chars().all(|c| c.is_ascii_alphanumeric());
            ok.then(|| alias.to_string())
        })
}

/// A name's initials, lowercase (`RayTrace` is `rt`); its first letter
/// when it has no capitals.
fn initials(name: &str) -> String {
    let caps: String = name.chars().filter(char::is_ascii_uppercase).collect();
    match caps.is_empty() {
        true => name.chars().take(1).collect(),
        false => caps,
    }
    .to_lowercase()
}
