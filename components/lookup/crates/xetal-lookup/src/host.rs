//! The library path a host gives (X_eTaL-VizForge's ask VX1): the
//! directories of the libraries a host program brings with it, searched
//! after XETAL_PATH's and before the standard libraries. A host built on
//! X_eTaL's crates sets it once, before it runs a command, in place of
//! setting XETAL_PATH in its own environment (which a process may not
//! change once threads exist) and running itself again.

use std::path::PathBuf;
use std::sync::Mutex;

static PATH: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Gives the directories of the host's own libraries, in the order they
/// are searched: after the importing file's directory, userlibs/ and
/// XETAL_PATH's, before the standard libraries. Given again, they
/// replace the ones before; none is the start.
pub fn set_library_path(dirs: Vec<PathBuf>) {
    *PATH.lock().unwrap_or_else(|e| e.into_inner()) = dirs;
}

/// The directories the host gave with [`set_library_path`].
pub fn library_path() -> Vec<PathBuf> {
    PATH.lock().unwrap_or_else(|e| e.into_inner()).clone()
}
