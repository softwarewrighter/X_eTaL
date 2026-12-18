//! A per-operation trace (ask D8 from X_eTaL-demos, Saga 17): a loaded
//! program run on the steppable machine (D50) a transition at a time,
//! and each operation of its own text (a built-in or a function
//! applied) listed with the value it gave, in the order it finishes.
//! An operation begins when the machine evaluates an application and
//! finishes when a value comes back to the stack depth it began at.
//! `xetal_play::trace` gives it to a page with the run's output.

use std::io::Write;

use xetal_arith::Rng;
use xetal_base::{Diagnostic, Span};
use xetal_core::{Expr, Kind};
use xetal_program::Loaded;
use xetal_step::{Control, Machine, Status};
use xetal_value::Value;

/// One operation: where it was written (line and column from 1, in
/// characters), its text, and the value it gave (as it prints, and its
/// shape: empty for a scalar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceStep {
    pub line: usize,
    pub col: usize,
    pub text: String,
    pub value: String,
    pub shape: Vec<usize>,
}

/// Run `loaded` (written as `src`), rolling from `seed` and printing to
/// `out`; list at most `limit` of its operations. Gives the steps,
/// whether the list stopped at its limit (the run went on to its end),
/// and how the run ended.
pub fn run(
    loaded: &Loaded,
    src: &str,
    seed: u64,
    limit: usize,
    out: &mut dyn Write,
) -> (Vec<TraceStep>, bool, Result<(), Diagnostic>) {
    let mut machine = Machine::new(&loaded.program, out, Rng::seeded(seed));
    let mut tracer = Tracer::new(loaded, src, limit);
    let result = tracer
        .drive(&mut machine)
        .map_err(|e| loaded.program.annotate(e));
    (tracer.steps, tracer.truncated, result)
}

/// The operations begun and not yet finished (each with the depth of
/// the stack it began at: it finishes when a value comes back there),
/// and those listed.
struct Tracer<'l> {
    loaded: &'l Loaded,
    /// The program as written: a step's text comes from it, not from
    /// the combined text (where an alias is renamed).
    src: &'l str,
    open: Vec<(usize, Span)>,
    steps: Vec<TraceStep>,
    limit: usize,
    truncated: bool,
}

impl<'l> Tracer<'l> {
    fn new(loaded: &'l Loaded, src: &'l str, limit: usize) -> Self {
        Tracer {
            loaded,
            src,
            open: Vec::new(),
            steps: Vec::new(),
            limit,
            truncated: false,
        }
    }

    /// One transition at a time while listing, then the rest at once.
    fn drive(&mut self, machine: &mut Machine<'_, '_>) -> Result<(), Diagnostic> {
        while !self.truncated {
            self.look(machine);
            if machine.run(1)? == Status::Done {
                return Ok(());
            }
        }
        machine.finish()
    }

    /// Before a transition: an operation of the program's text begins,
    /// or a value comes back to where operations began.
    fn look(&mut self, machine: &Machine<'_, '_>) {
        let view = machine.view();
        let depth = view.stack.len();
        // a trap unwound past them: they never finish
        while self.open.last().is_some_and(|(d, _)| *d > depth) {
            self.open.pop();
        }
        match view.control {
            Some(Control::Eval(e, _)) if self.listed(e) => self.open.push((depth, e.span)),
            Some(Control::Return(v)) => {
                while self.open.last().is_some_and(|(d, _)| *d == depth) {
                    let (_, span) = self.open.pop().unwrap_or_default();
                    self.record(span, v);
                }
            }
            _ => {}
        }
    }

    /// An application written in the program's own text.
    fn listed(&self, e: &Expr) -> bool {
        matches!(e.kind, Kind::App(..) | Kind::App2 { .. })
            && self.loaded.sources.locate(e.span.start).index == 0
    }

    /// A value comes back to an operation: listed unless it is a
    /// function (a function given only some of its arguments, as
    /// `u:f x` before its right argument: not an operation's result).
    fn record(&mut self, span: Span, v: &Value<'_>) {
        if matches!(v, Value::Closure(_) | Value::Prim(_)) {
            return;
        }
        if self.steps.len() == self.limit {
            self.truncated = true;
            return;
        }
        let at = self.loaded.sources.locate(span.start);
        let end = self.loaded.sources.locate(span.end.max(span.start + 1) - 1);
        let text = self.src.get(at.offset..end.to.max(at.offset));
        self.steps.push(TraceStep {
            line: at.line,
            col: at.col,
            text: text.unwrap_or_default().trim().to_string(),
            value: xetal_value::printed(v).trim_end().to_string(),
            shape: match xetal_value::settled(v) {
                Value::Array(a) => a.shape().to_vec(),
                _ => Vec::new(),
            },
        });
    }
}
