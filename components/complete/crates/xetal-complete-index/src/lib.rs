//! The library index for completion (docs/completion-design.md 2.3,
//! tier T2): every library on the search path, in the order `u_se<`
//! looks (the directories given, then the standard libraries; a name
//! found earlier hides a later one), with its exports, their doc lines
//! and the alias its header recommends. Kept in memory and refreshed
//! by each file's modification time and size; a file that cannot be
//! read is kept as failed, never an error.

mod entry;
mod scan;
mod text;

pub use entry::{Entry, Export};
pub use scan::Index;
pub use text::{defined, doc_above};
