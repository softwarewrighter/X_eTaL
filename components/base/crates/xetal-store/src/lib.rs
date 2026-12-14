//! Where a program's files live. The command line reads and writes the
//! disk; a host can install another store instead (the live demo
//! installs the browser's local storage), and both the system
//! built-ins (`[]N_GET`, `[]N_PUT`) and library lookup go through it,
//! as do pictures shown with `[]S_HOW`.

mod current;
mod drawing;
mod files;
mod memory;
mod memory_store;
mod stores;

pub use current::{install, read, read_line, show, take_shown, write};
pub use drawing::Drawing;
pub use files::Disk;
pub use files::{read_bytes, read_part, write_bytes};
pub use memory::Memory;
pub use stores::Store;
pub use xetal_binary::Part;
pub use xetal_program_origin::{args, beside, set_args, set_origins};
pub use xetal_replay::{Mark, forget_lines, mark, muted, replay, rewind, shown, written};
