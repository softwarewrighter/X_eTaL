//! Where the running program was written (QD9): a data file named with
//! a relative path (`[]T_ABLE`, `[]L_IST`, the `.xtln` readers and
//! writer) is found beside the program, whichever file of it or of its
//! libraries reads it, so a program reads its data from any working
//! directory and may hand a path to a library.
//! The words after the program's file are kept here too (QD10).

use std::path::Path;
use std::sync::RwLock;

/// The folder of the program now loaded ("" for none: `-e` text, the
/// browser's flat names, a file named without a folder).
static PROGRAM: RwLock<String> = RwLock::new(String::new());

/// The program now loaded, by its file's name.
pub fn set_program(name: &str) {
    let folder = Path::new(name).parent().map(|p| p.to_string_lossy());
    if let Ok(mut program) = PROGRAM.write() {
        *program = folder.unwrap_or_default().into_owned();
    }
}

/// `path` as a program names it: an absolute path as written, a
/// relative one joined to the program's folder.
pub fn beside(path: &str) -> String {
    let folder = PROGRAM.read().unwrap_or_else(|e| e.into_inner());
    if Path::new(path).is_absolute() || folder.is_empty() {
        return path.to_string();
    }
    Path::new(&*folder)
        .join(path)
        .to_string_lossy()
        .into_owned()
}

/// The words given after the running program's file (QD10), empty
/// without one; read by `[]ARGS`.
static ARGS: RwLock<Vec<String>> = RwLock::new(Vec::new());

/// The running program's arguments: `xetal run FILE` sets them before
/// each run, every other command sets none, so nothing lingers from an
/// earlier run in the same process (the browser's terminal).
pub fn set_args(words: Vec<String>) {
    if let Ok(mut args) = ARGS.write() {
        *args = words;
    }
}

/// The running program's arguments, as `set_args` left them.
pub fn args() -> Vec<String> {
    ARGS.read().unwrap_or_else(|e| e.into_inner()).clone()
}
