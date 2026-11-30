//! The live demo's saved files: the browser's local storage keeps each
//! under `xetal:` and its path (xetal-web installs it as the store).
//! `u_se< "Name"` loads both `Name.xtl` and `Name.xtlm` when both are
//! saved, so a library being written is checked with any saved file of
//! the other kind and the same name: `stray` finds one the page did not
//! write itself, and `remove` deletes it when the user asks.

/// The key prefix of a saved file: `xetal:Name.xtl`.
pub const PREFIX: &str = "xetal:";

/// The same-named library of the other kind: `Twice.xtlm` for
/// `Twice.xtl` and the reverse; None for a file that is not a library.
pub fn twin(file: &str) -> Option<String> {
    let (name, extension) = file.rsplit_once('.')?;
    let other = match extension {
        "xtl" => "xtlm",
        "xtlm" => "xtl",
        _ => return None,
    };
    Some(format!("{name}.{other}"))
}

/// The saved twin of `file` that `u_se<` would load with it, unless it
/// is one of `own` (the files the page writes itself).
pub fn stray(file: &str, own: &[String], saved: impl Fn(&str) -> bool) -> Option<String> {
    twin(file).filter(|t| !own.contains(t) && saved(t))
}

/// Delete the saved file at `path`.
pub fn remove(path: &str) -> Result<(), String> {
    let storage = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .ok_or_else(|| "this browser keeps no local storage".to_string())?;
    storage
        .remove_item(&format!("{PREFIX}{path}"))
        .map_err(|_| format!("{path}: the browser refused to remove it"))
}
