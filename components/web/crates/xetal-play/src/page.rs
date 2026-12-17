//! A page's own libraries (ask D16): a page adds its `.xtl` or `.xtlm`
//! files to the store a run reads, so its programs import them by name,
//! and asks for a program after its macros expand, as `xetal expand`
//! prints it, to show what a macro wrote; and the steps of a run, each
//! operation with its value, for a page to show (ask D8).

use xetal_base::Diagnostic;
use xetal_macro::StoreLibraries;
use xetal_notate::{drawn, found};
use xetal_program::{expanded_with, name_for};
use xetal_report::{Report, report_with};
use xetal_view::{Segment, view};

use crate::engine::{Run, finish, ready};

/// Add the library file `name` (`Name.xtl` or `Name.xtlm`) with `text`
/// to the store in use; a program imports it as `"x:" u_se< "Name"`.
pub fn add_library(name: &str, text: &str) -> Result<(), String> {
    xetal_store::write(name, text)
}

/// `src` after its macros expand, its libraries found as a run finds
/// them (the store in use, then the standard libraries).
pub fn expanded(src: &str) -> Result<String, Diagnostic> {
    expanded_with(name_for(src), src, &StoreLibraries)
}

/// The lint report of `src` (the Lint button): its findings as
/// `xetal lint` prints them and the text with their fixes made, its
/// libraries found as a run finds them.
pub fn lint(src: &str) -> Report {
    report_with(name_for(src), src, &StoreLibraries)
}

/// `src` drawn decorated for the Rendered pane, its notation calls
/// (MC32) drawn as their `draws:` macros wrote them: one segment of
/// class `Notation` holding the LaTeX in place of the typed strings.
/// When `src` does not load, it is drawn as typed.
pub fn decorated(src: &str) -> Vec<Segment> {
    let notations = found(name_for(src), src, &StoreLibraries);
    drawn(view(src), &notations)
}

/// A run's operations in the order they finished, whether the list
/// stopped at its limit (the run went on to its end), and the run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trace {
    pub steps: Vec<xetal_trace::TraceStep>,
    pub truncated: bool,
    pub run: Run,
}

/// Run `src`, rolling from `seed`, and list at most `limit` of the
/// operations of its own text (xetal-trace). A library, or a program
/// that does not load or check, has no steps: its run says why.
pub fn trace(src: &str, seed: u64, limit: usize) -> Trace {
    if xetal_program::is_library(src) {
        return no_steps(crate::engine::run(src, seed));
    }
    let loaded = match ready(src) {
        Ok(l) => l,
        Err(run) => return no_steps(run),
    };
    xetal_store::take_shown();
    let warnings = xetal_lint::warnings(&loaded.program);
    let mut out = Vec::new();
    let (steps, truncated, result) = xetal_trace::run(&loaded, src, seed, limit, &mut out);
    let mut run = finish(&loaded, warnings, result);
    run.out = String::from_utf8_lossy(&out).into_owned();
    Trace {
        steps,
        truncated,
        run,
    }
}

fn no_steps(run: Run) -> Trace {
    Trace {
        run,
        ..Trace::default()
    }
}
