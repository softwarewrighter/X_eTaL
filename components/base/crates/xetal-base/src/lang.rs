//! The language's fixed names: its display name, and the code an exit
//! travels under.

use crate::Diagnostic;

/// Display name of the language. The only place the name is spelled in
/// code; everything else refers to this constant.
pub const LANG_NAME: &str = "X_eTaL";

/// The code of an exit (`[]E_XIT`, ER5). An exit unwinds as an error
/// does, so cleanups run, but no trap's handler sees it, it is shown
/// as `exit N`, and `xetal` exits with N. `[]S_IGNAL` refuses it.
pub const EXIT: &str = "exit";

/// An exit with `status`.
pub fn exit(status: u8) -> Diagnostic {
    Diagnostic::new(EXIT, status.to_string())
}

/// The status of an exit, or `None` for any other diagnostic.
pub fn exit_status(d: &Diagnostic) -> Option<u8> {
    (d.code == EXIT).then(|| d.message.parse().ok()).flatten()
}
