//! Start a program, feed it its input, wait and collect what it wrote.

use std::io::Write;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::JoinHandle;

use xetal_base::Diagnostic;

/// A finished command.
pub(crate) struct Done {
    pub(crate) status: i64,
    pub(crate) output: String,
    pub(crate) errors: String,
}

/// Run `words` (a program and its arguments) with `input` as its
/// standard input (none: it reads nothing), to its end.
pub(crate) fn run(words: &[String], input: Option<&str>) -> Result<Done, Diagnostic> {
    let program = &words[0];
    let mut child = Command::new(program)
        .args(&words[1..])
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            Diagnostic::new("run-failed", format!("{program} could not be started: {e}"))
        })?;
    let feeder = feed(&mut child, input);
    let out = child
        .wait_with_output()
        .map_err(|e| Diagnostic::new("run-failed", format!("{program}: {e}")))?;
    if let Some(feeder) = feeder {
        let _ = feeder.join();
    }
    Ok(Done {
        status: status(out.status),
        output: text(program, "output", out.stdout)?,
        errors: text(program, "standard error", out.stderr)?,
    })
}

/// Write `input` to the child from a thread of its own, so a command
/// that writes before it has read everything does not block. A command
/// that stops reading early ends the writing, which is not an error.
fn feed(child: &mut Child, input: Option<&str>) -> Option<JoinHandle<()>> {
    let (mut pipe, text) = (child.stdin.take()?, input?.to_owned());
    Some(std::thread::spawn(move || {
        let _ = pipe.write_all(text.as_bytes());
    }))
}

/// The exit status; for a command a signal ended, 128 plus the signal,
/// as a shell reports it.
fn status(status: ExitStatus) -> i64 {
    #[cfg(unix)]
    let signal = std::os::unix::process::ExitStatusExt::signal(&status);
    #[cfg(not(unix))]
    let signal: Option<i32> = None;
    let code = status.code().or(signal.map(|s| 128 + s));
    i64::from(code.unwrap_or(-1))
}

/// What the command wrote, which must be UTF-8.
fn text(program: &str, what: &str, bytes: Vec<u8>) -> Result<String, Diagnostic> {
    String::from_utf8(bytes).map_err(|_| {
        Diagnostic::new(
            "run-output",
            format!("the {what} of {program} is not UTF-8"),
        )
    })
}
