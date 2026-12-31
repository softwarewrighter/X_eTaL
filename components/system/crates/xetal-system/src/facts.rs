//! What a macro may know besides its call (MC20, MC24): configuration
//! facts for `[]C_FG` (the platform, `cli` or `web`, and the flags given
//! with `xetal --cfg NAME`) and files read by `[]I_NCLUDE`.

use std::sync::Mutex;

use xetal_base::Diagnostic;

static FLAGS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The flags `xetal --cfg NAME` sets, for `[]C_FG`.
pub fn set_flags(flags: Vec<String>) {
    *FLAGS.lock().unwrap_or_else(|e| e.into_inner()) = flags;
}

/// Whether `name` holds: the platform this runs on (`cli`, or `web` in
/// the browser) or a flag that was set.
pub(crate) fn holds(name: &str) -> bool {
    let platform = if cfg!(target_arch = "wasm32") {
        "web"
    } else {
        "cli"
    };
    name == platform
        || FLAGS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .any(|f| f == name)
}

/// The text of `path`: beside `file` (the file the call is written in),
/// then in each directory of `XETAL_INCLUDE`, in order; from the disk at
/// the command line, from the store in the browser. An absolute path is
/// refused, so a program names its files by relative paths (MC25).
pub(crate) fn include(path: &str, file: &str) -> Result<String, Diagnostic> {
    let place = |d: Diagnostic| d.with_note("macro-place: right");
    if path.starts_with('/') || path.starts_with('\\') || path.contains(':') {
        let message =
            format!("i_nclude< reads a file by a path relative to the program, not {path:?}");
        return Err(place(Diagnostic::new("bad-include", message)));
    }
    let dir = std::path::Path::new(file)
        .parent()
        .filter(|p| !p.as_os_str().is_empty() && file != "-e");
    let within = |d: &std::path::Path| d.join(path).display().to_string();
    let beside = dir.map_or(path.to_string(), within);
    let roots = roots();
    let rooted = roots.iter().map(|r| within(std::path::Path::new(r)));
    let mut places = std::iter::once(beside.clone()).chain(rooted);
    places
        .find_map(|p| xetal_store::read(&p).ok())
        .ok_or_else(|| {
            let also = match roots.is_empty() {
                true => String::new(),
                false => format!(" (nor in XETAL_INCLUDE: {})", roots.join(", ")),
            };
            let message = format!("there is no file {beside:?} to include{also}");
            place(Diagnostic::new("missing-file", message))
        })
}

/// The directories of the environment variable `XETAL_INCLUDE`
/// (separated by `:`, as `XETAL_PATH`'s are), where an included file
/// is looked for after the folder of the file that names it: a build
/// tree, a shared tree. None in the browser.
fn roots() -> Vec<String> {
    let var = match cfg!(target_arch = "wasm32") {
        true => None,
        false => std::env::var("XETAL_INCLUDE").ok(),
    };
    let dirs = var.unwrap_or_default();
    dirs.split(':')
        .filter(|d| !d.is_empty())
        .map(String::from)
        .collect()
}
