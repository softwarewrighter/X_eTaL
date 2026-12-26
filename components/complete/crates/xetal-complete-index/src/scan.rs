//! The index built from directories on disk and the standard
//! libraries, and refreshed when its files change.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::entry::Entry;

/// Every library on a search path, in the order `u_se<` looks.
#[derive(Debug, Clone, Default)]
pub struct Index {
    dirs: Vec<PathBuf>,
    entries: Vec<Entry>,
}

impl Index {
    /// The libraries in `dirs`, in order, then the standard ones; a name
    /// found earlier hides the same name later, as `u_se<` finds it.
    pub fn build(dirs: &[PathBuf]) -> Index {
        let mut index = Index {
            dirs: dirs.to_vec(),
            entries: Vec::new(),
        };
        index.refresh();
        index
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The library called `name`, if the index has it.
    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.name == name)
    }

    /// Look at the directories again: an entry whose files have the same
    /// modification times and sizes is kept, any other is read again.
    pub fn refresh(&mut self) {
        let mut seen: Vec<Entry> = Vec::new();
        for dir in &self.dirs {
            for (name, files) in listed(dir) {
                if seen.iter().any(|e| e.name == name) {
                    continue;
                }
                let kept = self.entries.iter().find(|e| e.files == files);
                seen.push(kept.cloned().unwrap_or_else(|| read(&name, dir, files)));
            }
        }
        let standard = xetal_libs::LIBRARIES
            .iter()
            .chain(xetal_libs::MACROS.iter());
        for (name, _) in standard {
            if !seen.iter().any(|e| e.name == *name) {
                let texts = [
                    xetal_libs::standard(name),
                    xetal_libs::standard_macros(name),
                ];
                let texts: Vec<&str> = texts.into_iter().flatten().collect();
                seen.push(Entry::read(name, "standard", &texts));
            }
        }
        self.entries = seen;
    }
}

/// A file's files, with their modification times and sizes.
type Files = Vec<(PathBuf, Option<(SystemTime, u64)>)>;

/// The libraries in `dir`: each name with its `.xtl` and `.xtlm` files.
fn listed(dir: &Path) -> BTreeMap<String, Files> {
    let mut out: BTreeMap<String, Files> = BTreeMap::new();
    let Ok(read) = std::fs::read_dir(dir) else {
        return out;
    };
    for path in read.filter_map(|e| e.ok().map(|e| e.path())) {
        let ext = path.extension().and_then(|e| e.to_str());
        let (Some("xtl" | "xtlm"), Some(stem)) = (ext, path.file_stem().and_then(|s| s.to_str()))
        else {
            continue;
        };
        let stamp = std::fs::metadata(&path)
            .ok()
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        out.entry(stem.to_string()).or_default().push((path, stamp));
    }
    out.values_mut().for_each(|f| f.sort());
    out
}

/// The library `name` read from its files in `dir`; failed when one
/// cannot be read.
fn read(name: &str, dir: &Path, files: Files) -> Entry {
    let texts: Vec<Option<String>> = files
        .iter()
        .map(|(p, _)| std::fs::read_to_string(p).ok())
        .collect();
    let failed = texts.iter().any(Option::is_none);
    let ok: Vec<&str> = texts.iter().flatten().map(String::as_str).collect();
    Entry {
        failed,
        files,
        ..Entry::read(name, &dir.display().to_string(), &ok)
    }
}
