//! Completion in the ASCII pane: after a character of a name is typed,
//! the candidates for the word at the cursor in a list under it (Tab
//! accepts the chosen one, Up and Down choose, Escape closes; any other
//! key closes it and goes on). Libraries are found as `u_se<` finds
//! them, and the exports of one on the path that the file does not
//! import come with their `u_se<` line.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use xetal_complete::{Completion, Context, complete};
use xetal_complete_index::Index;
use xetal_keys::{Code, Key};

use crate::Editor;
use crate::check::{Bottom, check};

/// The list open under the cursor, and which candidate is chosen.
#[derive(Debug, Clone)]
pub(crate) struct Suggest {
    pub completion: Completion,
    pub selected: usize,
}

thread_local! {
    /// The libraries on the search path of the file's directory (tier
    /// T2), built once and refreshed by modification time.
    static INDEX: RefCell<Option<(PathBuf, Index)>> = const { RefCell::new(None) };
}

/// Where `u_se<` looks from a file in `dir`: `dir`, then userlibs/ and
/// XETAL_PATH (the standard libraries come last in the index).
fn search(dir: &Path) -> Vec<PathBuf> {
    let path = xetal_lookup::FsLibraries::from_env();
    std::iter::once(dir.to_path_buf())
        .chain(path.search().iter().cloned())
        .collect()
}

/// The library files beside `dir`, as the store names them.
fn beside(dir: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
                .filter(|n| n.ends_with(".xtl") || n.ends_with(".xtlm"))
                .collect()
        })
        .unwrap_or_default()
}

impl Editor {
    /// Open the list for the word at the cursor, or close it when
    /// nothing is offered.
    pub(crate) fn suggest(&mut self) {
        let dir = self
            .path
            .parent()
            .map_or_else(|| ".".into(), |d| d.to_path_buf());
        let files = beside(&dir);
        let library = |name: &str| {
            let own =
                xetal_store::read(&dir.join(format!("{name}.xtl")).display().to_string()).ok();
            own.or_else(|| xetal_libs::standard(name).map(String::from))
        };
        let found = INDEX.with(|cell| {
            let mut cell = cell.borrow_mut();
            match cell.as_mut() {
                Some((d, index)) if *d == dir => index.refresh(),
                _ => *cell = Some((dir.clone(), Index::build(&search(&dir)))),
            }
            let ctx = Context {
                files: &files,
                library: &library,
                session: "",
                history: &[],
                index: cell.as_ref().map(|(_, index)| index),
                buffers: &[],
            };
            complete(&self.buffer.text(), self.buffer.offset(), &ctx)
        });
        self.suggest = found.map(|completion| Suggest {
            completion,
            selected: 0,
        });
    }

    /// A key while the list is open: Tab accepts, Up and Down choose,
    /// Escape closes (all taken); any other key closes it and is not.
    pub(crate) fn choose(&mut self, key: Key) -> bool {
        let Some(s) = self.suggest.as_mut() else {
            return false;
        };
        let n = s.completion.candidates.len();
        match key.code {
            Code::Tab => self.accept(),
            Code::Down => s.selected = (s.selected + 1) % n,
            Code::Up => s.selected = (s.selected + n - 1) % n,
            Code::Esc => self.suggest = None,
            _ => {
                self.suggest = None;
                return false;
            }
        }
        true
    }

    /// Write the chosen candidate over the word (and its import, for a
    /// library on the path nothing imports), and check the text.
    fn accept(&mut self) {
        let Some(s) = self.suggest.take() else {
            return;
        };
        let (text, cursor) = s.completion.apply(&self.buffer.text(), s.selected);
        self.buffer.replace(&text);
        self.buffer.place(cursor);
        let origin = self.path.display().to_string();
        let checked = check(&self.buffer.text(), &origin, self.libs.as_ref());
        (self.report, self.bottom) = (checked, Bottom::Types);
    }
}
