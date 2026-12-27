//! Completion in the ASCII pane: in `auto`, after typing a name pauses,
//! the candidates for the word at the cursor in a list under it (Tab or
//! Enter accepts the chosen one, Up and Down choose, Escape closes it for
//! the word, Ctrl-G closes it or steps the mode down; any other key
//! closes it and goes on); Tab completes at once. Libraries are found as `u_se<` finds
//! them, and the exports of one on the path that the file does not
//! import come with their `u_se<` line.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use xetal_complete::{Completion, Context, complete};
use xetal_complete_index::Index;
use xetal_complete_mode::{Act, Press};
use xetal_keys::{Code, Key};

use crate::Editor;
use crate::check::{Bottom, check};
use crate::focus::Pane;

/// The list open under the cursor (the chosen candidate is the
/// menu's), and whether it has the libraries on the path.
#[derive(Debug, Clone)]
pub(crate) struct Suggest {
    pub completion: Completion,
    pub index: bool,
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
    /// The completion at the cursor; the libraries on the path that the
    /// file does not import only with `index` (tier T2).
    fn found(&self, index: bool) -> Option<Completion> {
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
        INDEX.with(|cell| {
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
                index: cell.as_ref().filter(|_| index).map(|(_, index)| index),
                buffers: &[],
            };
            complete(&self.buffer.text(), self.buffer.offset(), &ctx)
        })
    }

    /// Open the list for the word at the cursor (unless Escape closed it
    /// for this word), or close it when nothing is offered.
    pub(crate) fn suggest(&mut self, index: bool) {
        let found = self.found(index);
        let shown = found
            .as_ref()
            .is_some_and(|c| self.menu.show(c.start, c.candidates.len()));
        self.suggest = found
            .filter(|_| shown)
            .map(|completion| Suggest { completion, index });
    }

    /// Typing has paused for `quiet` milliseconds (the host's loop asks
    /// while no key comes): in `auto`, open the list when it is due.
    /// True when the screen changed.
    pub fn idle(&mut self, quiet: u64) -> bool {
        match self.menu.due(quiet) {
            Some(index) if self.focus == Pane::Source => {
                self.suggest(index);
                self.suggest.is_some()
            }
            _ => false,
        }
    }

    /// A key for the list (the same in every host): Tab or Enter accepts,
    /// Up and Down choose, Escape closes it for the word, Ctrl-G closes
    /// it, or with no list steps the mode down; Tab with no list
    /// completes the word now. False when the key is not the list's.
    pub(crate) fn choose(&mut self, key: Key) -> bool {
        let press = match (key.code, key.ctrl) {
            (Code::Char('g'), true) => Press::CtrlG,
            (Code::Tab, false) if self.focus == Pane::Source => Press::Tab,
            (Code::Enter, _) if self.suggest.is_some() => Press::Enter,
            (Code::Up, _) => Press::Up,
            (Code::Down, _) => Press::Down,
            (Code::Esc, _) => Press::Escape,
            _ => Press::Other,
        };
        let act = match self.suggest {
            Some(_) => self.menu.key(press),
            None if matches!(press, Press::Up | Press::Down | Press::Escape) => Act::Pass,
            None => self.menu.key(press),
        };
        match act {
            Act::Accept(i) => self.accept(i),
            Act::Chose(_) => {}
            Act::Closed => self.suggest = None,
            Act::Complete => {
                let Some(completion) = self.found(true) else {
                    return false;
                };
                self.suggest = Some(Suggest {
                    completion,
                    index: true,
                });
                self.accept(0);
            }
            Act::Stepped(mode) => {
                self.status = format!("completion: {} for this session (Ctrl-G)", mode.name());
            }
            Act::Pass => {
                self.suggest = None;
                return false;
            }
        }
        true
    }

    /// Write candidate `i` over the word (and its import, for a library
    /// on the path nothing imports), and check the text.
    fn accept(&mut self, i: usize) {
        let Some(s) = self.suggest.take() else {
            return;
        };
        self.menu.close();
        let (text, cursor) = s.completion.apply(&self.buffer.text(), i);
        self.buffer.replace(&text);
        self.buffer.place(cursor);
        let origin = self.path.display().to_string();
        let checked = check(&self.buffer.text(), &origin, self.libs.as_ref());
        (self.report, self.bottom) = (checked, Bottom::Types);
    }
}
