//! The store in use: the disk until a host installs another.

use std::sync::{Arc, RwLock};

use crate::{Disk, Store};

static CURRENT: RwLock<Option<Arc<dyn Store>>> = RwLock::new(None);

/// Use `store` for every read and write from now on.
pub fn install(store: Arc<dyn Store>) {
    if let Ok(mut current) = CURRENT.write() {
        *current = Some(store);
    }
}

pub(crate) fn current() -> Arc<dyn Store> {
    let installed = CURRENT.read().ok().and_then(|c| c.clone());
    installed.unwrap_or_else(|| Arc::new(Disk))
}

/// The text of the file at `path` in the store in use.
pub fn read(path: &str) -> Result<String, String> {
    current().get(path)
}

/// Write `text` to `path` in the store in use.
/// A run gone back to an earlier point (a debugger's step back) does
/// not write again what it wrote after that point.
pub fn write(path: &str, text: &str) -> Result<(), String> {
    match xetal_replay::admit_write(path) {
        true => current().put(path, text),
        false => Ok(()),
    }
}

/// A line typed at the keyboard, from the store in use; a replayed run
/// gets the lines its source read before (see `replay`).
pub fn read_line() -> Result<String, String> {
    xetal_replay::line(|| current().line())
}

/// Show a picture with the store in use (`[]S_HOW`), unless a replay
/// showed it before or pictures are muted (see `replay`).
pub fn show(svg: &str) -> Result<(), String> {
    match xetal_replay::admit() {
        true => current().show(svg),
        false => Ok(()),
    }
}

/// The pictures the store in use has shown since they were last taken,
/// in order (a host showing a run's pictures takes them when it ends).
pub fn take_shown() -> Vec<String> {
    current().take_shown()
}
