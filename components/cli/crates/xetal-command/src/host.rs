//! What a command needs from where it runs: files by path, the two
//! output streams, and a seed for a run that names none.

use std::io::Write;

use xetal_base::Diagnostic;

/// Files by path, as the host keeps them: the disk, or a browser's store.
pub trait Files {
    /// The text of the file at `path`, or why it cannot be read.
    fn read(&self, path: &str) -> Result<String, String>;

    /// Whether the file at `path` is marked executable. A host with no
    /// such mark (Windows, a browser's store) says no.
    fn executable(&self, _path: &str) -> bool {
        false
    }
}

/// The process's own files: the disk.
pub struct Local;

impl Files for Local {
    fn read(&self, path: &str) -> Result<String, String> {
        std::fs::read_to_string(path).map_err(|e| e.to_string())
    }

    #[cfg(unix)]
    fn executable(&self, path: &str) -> bool {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
}

/// The host a command runs against.
pub struct Host<'h> {
    pub files: &'h dyn Files,
    pub out: &'h mut (dyn Write + Send),
    pub err: &'h mut (dyn Write + Send),
    /// The seed a run rolls from when neither `--seed` nor `XETAL_SEED`
    /// gives one; none takes a fresh one from the clock (not in a
    /// browser, which has no clock to seed from: it gives one).
    pub seed: Option<u64>,
}

impl Host<'_> {
    /// The source given inline with `-e`, or read from the file.
    pub fn input(&self, expr: Option<&str>, file: Option<&str>) -> Result<String, Diagnostic> {
        match (expr, file) {
            (Some(expr), _) => Ok(expr.to_string()),
            (None, Some(path)) => self
                .files
                .read(path)
                .map_err(|e| Diagnostic::new("io", format!("cannot read {path}: {e}"))),
            (None, None) => Err(Diagnostic::new(
                "no-input",
                "give source with -e EXPR or a FILE path",
            )),
        }
    }

    /// Whether `path` may be run (XN13): a `.xtl` file always; any
    /// other only when it is marked executable, as a script is (a
    /// shebang line), with a warning when it is spelled as a macro
    /// library or a data file, which are not meant to be run.
    pub(crate) fn runnable(&mut self, path: &str) -> Result<(), Diagnostic> {
        let ext = std::path::Path::new(path).extension();
        let ext = ext.and_then(|e| e.to_str()).unwrap_or("");
        let what = match ext {
            "xtl" => return Ok(()),
            "xtln" => "a .xtln data file; `xetal data` shows its values",
            "xtlm" => "a .xtlm macro library, imported by a program",
            _ => "",
        };
        match (self.files.executable(path), what) {
            (true, "") => Ok(()),
            (true, _) => {
                self.warn(format!("warning: running {path}, {what}"));
                Ok(())
            }
            (false, _) => Err(Diagnostic::new(
                "not-runnable",
                format!(
                    "{path} is not run: xetal runs a .xtl program, or another file \
                     marked executable (chmod +x){}",
                    match what {
                        "" => String::new(),
                        w => format!("; this is {w}"),
                    }
                ),
            )),
        }
    }

    /// Write a line to the error stream.
    pub(crate) fn warn(&mut self, line: impl std::fmt::Display) {
        let _ = writeln!(self.err, "{line}");
    }
}
