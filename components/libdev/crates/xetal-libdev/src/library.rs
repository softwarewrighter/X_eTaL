//! The library being written: its name and kind, the file it is kept
//! as, and the line a program imports it with.

use crate::Kind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Library {
    pub name: String,
    pub kind: Kind,
    pub text: String,
}

impl Library {
    pub fn new(name: &str, kind: Kind) -> Library {
        Library {
            name: name.to_string(),
            kind,
            text: String::new(),
        }
    }

    /// The file `u_se<` finds it as.
    pub fn file(&self) -> String {
        format!("{}.{}", self.name, self.kind.extension())
    }

    /// The line importing it under `prefix`: `"n:" u_se< "Name"`.
    pub fn import(&self, prefix: &str) -> String {
        format!("\"{prefix}:\" u_se< \"{}\"", self.name)
    }

    /// Whether its name is a library's: a capital, then letters and
    /// digits.
    pub fn named(&self) -> bool {
        let mut chars = self.name.chars();
        chars.next().is_some_and(|c| c.is_ascii_uppercase())
            && chars.all(|c| c.is_ascii_alphanumeric())
    }
}
