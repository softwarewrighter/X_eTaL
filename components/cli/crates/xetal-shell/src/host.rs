//! What the shell asks of its host and tells it back: the host's
//! files, and whether a key keeps the shell going.

/// The host's files: the text of a path, and the paths to list.
pub trait Catalog {
    fn read(&self, path: &str) -> Option<String>;
    fn list(&self) -> Vec<String>;
}

/// What a key did to the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    /// `exit`, or Ctrl-D at an empty prompt: back to the host's page.
    Exit,
}

impl crate::Shell {
    /// Typing has paused for `quiet` milliseconds (the host asks while
    /// no key comes): the editor or the line opens its completion list
    /// when due. True when the screen changed.
    pub fn idle(&mut self, quiet: u64) -> bool {
        match &mut self.mode {
            crate::shell::Mode::Edit(editor) => editor.idle(quiet),
            _ => self.line.idle(quiet),
        }
    }
}
