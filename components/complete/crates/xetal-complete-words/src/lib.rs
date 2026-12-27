//! The words of texts for completion (docs/completion-design.md 2.5,
//! tier T3): the `u:` names a text uses but binds nowhere, and the
//! words of a text, other buffers and a history, the nearest first.
//! Plain data; the engine makes the candidates.

mod scan;

pub use scan::{tokens, unbound, word_start, words};
