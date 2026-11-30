//! One draft per kind: a library and the program using it, for macros
//! and for functions, so switching kind shows that kind's own texts
//! (and switching back, the other's as they were edited).

use crate::{Kind, Library};

#[derive(Debug, Clone, PartialEq)]
pub struct Drafts {
    /// Macros' draft, then functions'.
    drafts: [(Library, String); 2],
    kind: Kind,
}

impl Default for Drafts {
    /// Each kind's starting library and program; macros shown.
    fn default() -> Self {
        let drafts = [Kind::Macros.start(), Kind::Functions.start()];
        Drafts {
            drafts,
            kind: Kind::Macros,
        }
    }
}

impl Drafts {
    /// Show `kind`'s draft.
    pub fn switch(&mut self, kind: Kind) {
        self.kind = kind;
    }

    /// The library shown.
    pub fn library(&self) -> &Library {
        &self.drafts[index(self.kind)].0
    }

    /// The program shown.
    pub fn program(&self) -> &str {
        &self.drafts[index(self.kind)].1
    }

    /// The files of both drafts' libraries, which the page writes.
    pub fn files(&self) -> [String; 2] {
        self.drafts.each_ref().map(|(lib, _)| lib.file())
    }

    /// The draft shown, to change: its library (name, text) and program.
    pub fn edit(&mut self) -> &mut (Library, String) {
        &mut self.drafts[index(self.kind)]
    }
}

fn index(kind: Kind) -> usize {
    match kind {
        Kind::Macros => 0,
        Kind::Functions => 1,
    }
}
