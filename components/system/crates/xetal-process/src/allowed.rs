//! Where a command may run (QD12): not in a browser, and not while a
//! macro call is expanded unless the person running xetal allows it
//! with the environment variable `XETAL_MACRO_RUN=1`, so that checking
//! or opening a file runs nothing its author wrote into a macro.

use xetal_base::Diagnostic;

/// The variable that allows commands in the macro phase.
const SWITCH: &str = "XETAL_MACRO_RUN";

/// An error where a command may not run now.
pub(crate) fn check() -> Result<(), Diagnostic> {
    if cfg!(target_arch = "wasm32") {
        let what = "a command cannot run in a browser";
        return Err(Diagnostic::new("run-unavailable", what));
    }
    if xetal_system::in_expansion() && !switched_on() {
        let what = format!(
            "a command is not run while a macro call is expanded; whoever runs xetal allows it with {SWITCH}=1"
        );
        return Err(Diagnostic::new("run-refused", what));
    }
    Ok(())
}

/// Whether the person running set the switch.
fn switched_on() -> bool {
    std::env::var_os(SWITCH).is_some_and(|v| v == "1")
}
