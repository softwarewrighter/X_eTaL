//! Tab completes the word at the cursor: the first candidate, the
//! likeliest, is written over it, and Tab again cycles through the
//! others; any other key ends the cycle. The session's accepted inputs
//! and the history are passed to the ranking, and libraries are found
//! as `u_se<` finds them: beside the working directory, in userlibs/,
//! on XETAL_PATH, then the standard ones.

use std::path::PathBuf;

use xetal_complete::{Completion, Context, complete};
use xetal_complete_index::Index;
use xetal_lookup::{FsLibraries, Libraries};

use crate::Line;

impl Line {
    /// What the session has accepted so far: Tab offers its names and
    /// the exports of its imports, and ranks by their uses.
    pub fn set_session(&mut self, accepted: &str) {
        self.session = accepted.to_string();
    }

    /// The imports the line needs, to run before it (a candidate from a
    /// library nothing imported brings its `u_se<` line); the history
    /// already has them, before the line.
    pub fn take_imports(&mut self) -> Vec<String> {
        std::mem::take(&mut self.imports)
    }

    /// Tab: complete, or cycle to the next candidate.
    pub(crate) fn complete(&mut self) {
        let (completion, next) = match self.cycle.take() {
            Some((c, i)) => {
                let shown = c.candidates[i].insert.chars().count();
                for _ in 0..shown {
                    self.buffer.backspace();
                }
                let next = (i + 1) % c.candidates.len();
                (c, next)
            }
            None => {
                let Some(c) = self.found(true) else {
                    return;
                };
                let typed = self.buffer.text()[c.start..c.end].chars().count();
                for _ in 0..typed {
                    self.buffer.backspace();
                }
                (c, 0)
            }
        };
        let chosen = &completion.candidates[next];
        for ch in chosen.insert.chars() {
            self.buffer.insert(ch);
        }
        self.imports = chosen
            .edits
            .iter()
            .map(|e| e.insert.trim().to_string())
            .collect();
        self.cycle = Some((completion, next));
    }

    /// The completion at the cursor, the library index built at the
    /// first Tab and refreshed at the next; libraries on the path not
    /// imported only with `index`.
    pub(crate) fn found(&mut self, index: bool) -> Option<Completion> {
        let path = FsLibraries::from_env();
        let mut dirs = vec![PathBuf::from(".")];
        dirs.extend(path.search().iter().cloned());
        match self.index.as_mut() {
            Some(index) => index.refresh(),
            None => self.index = Some(Index::build(&dirs)),
        }
        let library = |name: &str| {
            let (lib, macros) = path.find_both(name, "repl");
            lib.or(macros).map(|found| found.text)
        };
        let ctx = Context {
            files: &[],
            library: &library,
            session: &self.session,
            history: &self.history,
            index: self.index.as_ref().filter(|_| index),
            buffers: &[],
        };
        complete(&self.buffer.text(), self.buffer.offset(), &ctx)
    }

    /// Write candidate `i` of the list over the word; its imports run
    /// before the line.
    pub(crate) fn write(&mut self, i: usize) {
        let Some((c, _)) = self.list.take() else {
            return;
        };
        let typed = self.text()[c.start..c.end].chars().count();
        (0..typed).for_each(|_| self.buffer.backspace());
        let chosen = &c.candidates[i];
        chosen.insert.chars().for_each(|ch| self.buffer.insert(ch));
        self.imports = chosen
            .edits
            .iter()
            .map(|e| e.insert.trim().to_string())
            .collect();
    }
}
