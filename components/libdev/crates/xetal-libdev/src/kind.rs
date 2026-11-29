//! A library's kind: macros or functions, by its file's extension.

use crate::Library;

/// A macro library (`Name.xtlm`, its exports `m:` macros) or a library
/// of functions (`Name.xtl`, its exports `l:` names).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Macros,
    Functions,
}

impl Kind {
    /// The kind a file's name says, if it names a library.
    pub fn of(file: &str) -> Option<Kind> {
        match file.rsplit_once('.')?.1 {
            "xtlm" => Some(Kind::Macros),
            "xtl" => Some(Kind::Functions),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Kind::Macros => "xtlm",
            Kind::Functions => "xtl",
        }
    }

    /// What the kind is called on the page.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Macros => "macros",
            Kind::Functions => "functions",
        }
    }

    /// A small library of this kind and a program using it, to start
    /// from.
    pub fn start(self) -> (Library, String) {
        let (name, text, program) = crate::start::texts(self);
        let lib = Library {
            name: name.to_string(),
            kind: self,
            text: text.to_string(),
        };
        let program = format!("{}\n{program}", lib.import("n"));
        (lib, program)
    }
}
