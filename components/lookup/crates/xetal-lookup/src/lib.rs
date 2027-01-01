//! Where libraries come from (MC4, MC11): a library string names a
//! library (`.xtl`), a macro library (`.xtlm`), or both found together;
//! on disk ([`FsLibraries`]), in the store the host installed
//! ([`StoreLibraries`], the live demo's), and built in (`lib/`). A host
//! that brings libraries of its own names their directories with
//! [`set_library_path`].

mod disk;
mod found;
mod fs;
mod host;
mod store;

pub use found::{Found, Libraries, MacroRun, Pair};
pub use fs::{FsLibraries, USERLIBS};
pub use host::{library_path, set_library_path};
pub use store::{StoreLibraries, add_collection, libraries_in_store};
