//! The commands that take the terminal and draw a screen on it: `xetal
//! edit`, `xetal debug` and `xetal explore`, each with `--screen` for
//! its screen as text after given keys (which the goldens pin).

use xetal_base::Diagnostic;
use xetal_command::Command;

/// A command that takes the terminal, run; `None` for any other.
pub(crate) fn run(command: &Command) -> Option<Result<String, Diagnostic>> {
    Some(match command {
        Command::Debug {
            file,
            seed,
            input,
            screen,
            keys,
            size,
        } => debug(
            file,
            *seed,
            input.clone(),
            (*screen, keys.as_deref().unwrap_or(""), size),
        ),
        Command::Explore {
            file,
            screen,
            keys,
            size,
        } => explore(file, (*screen, keys.as_deref().unwrap_or(""), size)),
        Command::Edit {
            file,
            screen: true,
            keys,
            size,
        } => edit_screen(file, keys.as_deref().unwrap_or(""), size),
        Command::Edit { file, .. } => edit(file),
        _ => return None,
    })
}

/// `xetal edit FILE` on this terminal.
fn edit(file: &str) -> Result<String, Diagnostic> {
    needs_terminal("xetal edit needs a terminal")?;
    xetal_edit::run(std::path::Path::new(file))
        .map_err(|e| Diagnostic::new("io", e.to_string()))?;
    Ok(String::new())
}

/// `xetal edit FILE --screen --keys KEYS --size COLSxROWS`: the
/// editor's screen after the keys, as text.
fn edit_screen(file: &str, keys: &str, size: &str) -> Result<String, Diagnostic> {
    let (keys, size) = screen_args(keys, size)?;
    let editor = xetal_edit::Editor::open(std::path::Path::new(file))
        .map_err(|e| Diagnostic::new("io", format!("cannot read {file}: {e}")))?;
    Ok(xetal_shell::screen(editor, &keys, size).join("\n"))
}

/// `xetal debug FILE`: on this terminal, or with --screen the screen
/// as text after the keys.
fn debug(
    file: &str,
    seed: u64,
    input: Vec<String>,
    (screen, keys, size): (bool, &str, &str),
) -> Result<String, Diagnostic> {
    let session = xetal_debugtui::Session::open(file, seed, input)
        .map_err(|m| Diagnostic::new("debug", m))?;
    if screen {
        let (keys, size) = screen_args(keys, size)?;
        return Ok(xetal_debugtui::screen(session, &keys, size).join("\n"));
    }
    needs_terminal("xetal debug needs a terminal (or --screen)")?;
    xetal_debugtui::run(session).map_err(|e| Diagnostic::new("io", e.to_string()))?;
    Ok(String::new())
}

/// `xetal explore FILE`: on this terminal, or with --screen the screen
/// as text after the keys and the pause after them.
fn explore(file: &str, (screen, keys, size): (bool, &str, &str)) -> Result<String, Diagnostic> {
    let session =
        xetal_exploretui::Session::open(file).map_err(|m| Diagnostic::new("explore", m))?;
    if screen {
        let (keys, size) = screen_args(keys, size)?;
        return Ok(xetal_exploretui::screen(session, &keys, size).join("\n"));
    }
    needs_terminal("xetal explore needs a terminal (or --screen)")?;
    xetal_exploretui::run(session).map_err(|e| Diagnostic::new("io", e.to_string()))?;
    Ok(String::new())
}

/// `--keys` and `--size COLSxROWS` (both above zero).
fn screen_args(keys: &str, size: &str) -> Result<(Vec<xetal_keys::Key>, (u16, u16)), Diagnostic> {
    let bad = |m: String| Diagnostic::new("bad-screen", m);
    let size = size
        .split_once('x')
        .and_then(|(c, r)| Some((c.parse::<u16>().ok()?, r.parse::<u16>().ok()?)))
        .filter(|(c, r)| *c > 0 && *r > 0)
        .ok_or_else(|| bad(format!("--size must be COLSxROWS, as 120x32, got {size:?}")))?;
    Ok((xetal_keys::keys(keys).map_err(bad)?, size))
}

/// An error unless standard input and output are a terminal.
fn needs_terminal(message: &str) -> Result<(), Diagnostic> {
    use std::io::IsTerminal;
    match std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        true => Ok(()),
        false => Err(Diagnostic::new("no-terminal", message)),
    }
}
