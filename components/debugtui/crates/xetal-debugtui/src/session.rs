//! A debugging session: the program loaded and checked, the debugger
//! over it, where it stopped, and what the panes show there (taken
//! once a stop, since reading the stop's variables needs the debugger).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use crate::io::{Kept, Typed};

use xetal_debug::{Debugger, Reason, Stop};

/// Which text the source pane shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Written,
    Rendered,
    Expanded,
}

/// Whether the session goes on after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Go,
    Quit,
}

/// What the panes show at the stop.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    pub frames: Vec<String>,
    pub vars: Vec<String>,
    pub watches: Vec<String>,
    pub viewer: Option<String>,
    /// The value the viewer draws (the last watch's, or the first array
    /// among the variables), by its id at this stop.
    pub target: Option<usize>,
}

/// A program being debugged in the terminal.
pub struct Session {
    pub dbg: Debugger<'static, 'static>,
    pub out: Rc<RefCell<Vec<u8>>>,
    pub file: String,
    pub written: String,
    pub stop: Stop,
    pub tab: Tab,
    /// The line the cursor is on (from 1), in the tab's text.
    pub cursor: usize,
    pub breakpoints: BTreeMap<String, BTreeSet<usize>>,
    pub watches: Vec<String>,
    /// A watch being typed.
    pub prompt: Option<String>,
    /// The viewer's kind, when it is open (in place of the output).
    pub viewer: Option<xetal_arrayview::Kind>,
    pub shown: Shown,
}

impl Session {
    /// The program in `file` loaded, checked and stopped before its first
    /// statement; `r_oll!` draws from `seed`, `[]R_EAD` reads `input`
    /// (the disk is the store). One session a process: the program lives
    /// as long as it (leaked).
    pub fn open(file: &str, seed: u64, input: Vec<String>) -> Result<Session, String> {
        let written =
            std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
        xetal_store::install(Arc::new(Typed(Mutex::new(input.into()))));
        Session::start(file, &written, seed)
    }

    /// The program `written`, named `file`, loaded with the store as it
    /// is (the browser's, in the live demo), checked and stopped before
    /// its first statement.
    pub fn start(file: &str, written: &str, seed: u64) -> Result<Session, String> {
        let mut loaded = xetal_program::load(file, written).map_err(|d| d.to_string())?;
        xetal_types::check_program(&mut loaded.program).map_err(|d| d.to_string())?;
        let loaded = Box::leak(Box::new(loaded));
        let out = Rc::new(RefCell::new(Vec::new()));
        let sink: &'static mut dyn Write = Box::leak(Box::new(Kept(out.clone())));
        let mut dbg = Debugger::new(&loaded.program, &loaded.sources, sink, seed);
        let stop = dbg.start();
        let mut session = Session {
            dbg,
            out,
            file: file.to_string(),
            written: written.to_string(),
            stop,
            tab: Tab::Written,
            cursor: 1,
            breakpoints: BTreeMap::new(),
            watches: Vec::new(),
            prompt: None,
            viewer: None,
            shown: Shown::default(),
        };
        session.stopped();
        Ok(session)
    }

    /// The panes read again at a new stop; the cursor follows the stop.
    pub fn stopped(&mut self) {
        if let Some(line) = self.stop_line() {
            self.cursor = line;
        }
        let frames = self.dbg.stack().into_iter().map(|f| {
            let at = f
                .place
                .expanded
                .map_or(String::new(), |(l, _)| format!(" (expanded {l})"));
            format!("{}  line {}{at}", f.name, f.place.line)
        });
        self.shown.frames = frames.collect();
        let mut vars = Vec::new();
        let mut first = None;
        for scope in self.dbg.scopes() {
            vars.push(format!("{}:", scope.name));
            for v in &scope.vars {
                first = first.or((v.children > 0).then_some(v.id));
                vars.push(format!("  {} = {}", v.name, v.value));
            }
        }
        self.shown.vars = vars;
        self.watched(first);
    }

    /// The watches' values, and the viewer on the last watch (or the
    /// first array among the variables).
    fn watched(&mut self, first: Option<usize>) {
        let mut target = first;
        let mut shown = Vec::new();
        for w in self.watches.clone() {
            match self.dbg.evaluate(&w) {
                Ok(v) => {
                    target = (v.children > 0).then_some(v.id).or(target);
                    shown.push(format!("{w} = {}", v.value));
                }
                Err(e) => shown.push(format!("{w}: {e}")),
            }
        }
        self.shown.watches = shown;
        self.shown.target = target;
        self.shown.viewer = self.viewer.map(|kind| {
            let view = xetal_arrayview::View {
                kind,
                ..Default::default()
            };
            let id = target.unwrap_or(0);
            self.dbg.visualize(id, &view).map_or_else(|e| e, |v| v.text)
        });
    }

    /// The stop's line in the tab shown: in the expansion when it shows
    /// it and the stop is inside a macro call.
    pub fn stop_line(&self) -> Option<usize> {
        let p = self.stop.place.as_ref()?;
        match (self.tab, p.expanded) {
            (Tab::Expanded, Some((line, _))) => Some(line),
            _ => Some(p.line),
        }
    }

    /// Why and where it stopped, in words.
    pub fn why(&self) -> String {
        let at = self
            .stop
            .place
            .as_ref()
            .map_or(String::new(), |p| format!(" at line {}", p.line));
        match &self.stop.reason {
            Reason::Entry => format!("stopped before the first statement{at}"),
            Reason::Step => format!("stepped{at}"),
            Reason::Breakpoint => format!("breakpoint{at}"),
            Reason::Waiting => "waiting for input: give the lines with --input".into(),
            Reason::End => "the program has finished".into(),
            Reason::Error(d) => format!("error[{}]: {}", d.code, d.message),
        }
    }
}
