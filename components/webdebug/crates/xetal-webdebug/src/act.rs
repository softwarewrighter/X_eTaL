//! What the page does to the session: a key (a step), a breakpoint at
//! a line, a watch added or removed, a source tab, a view, the output
//! cleared; and the program started again, the same or a new one.

use std::cell::RefCell;
use std::rc::Rc;

use xetal_arrayview::Kind;
use xetal_debugtui::{Session, Tab};
use xetal_keys::{Code, Key};
use yew::prelude::*;

/// The program being debugged and its session (or why it did not
/// load), shared by the page.
pub(crate) struct Debugging {
    pub name: String,
    pub text: String,
    pub seed: u64,
    pub session: Result<Session, String>,
}

pub(crate) type Shared = Rc<RefCell<Debugging>>;

impl Debugging {
    /// `text` (named `name`) loaded and stopped before its first
    /// statement, its source shown rendered.
    pub(crate) fn start(name: &str, text: &str, seed: u64) -> Debugging {
        let mut session = Session::start(name, text, seed);
        if let Ok(s) = session.as_mut() {
            s.tab = Tab::Rendered;
        }
        Debugging {
            name: name.to_string(),
            text: text.to_string(),
            seed,
            session,
        }
    }

    /// Start again from the beginning: the same program keeps its
    /// breakpoints, watches and tab; a new one (`next`) starts afresh.
    fn restart(&mut self, next: Option<(String, String)>) {
        let same = next.as_ref().is_none_or(|(_, t)| *t == self.text);
        let (name, text) = next.unwrap_or_else(|| (self.name.clone(), self.text.clone()));
        let fresh = Debugging::start(&name, &text, self.seed);
        let old = std::mem::replace(self, fresh);
        if let (true, Ok(new), Ok(old)) = (same, self.session.as_mut(), old.session) {
            for (file, lines) in &old.breakpoints {
                new.dbg
                    .set_breakpoints(file, &lines.iter().copied().collect::<Vec<_>>());
            }
            (new.breakpoints, new.watches, new.tab) = (old.breakpoints, old.watches, old.tab);
            new.stopped();
        }
    }
}

/// One thing done on the page.
#[derive(Clone, PartialEq)]
pub(crate) enum Act {
    Key(Key),
    Toggle(usize),
    Watch(String),
    Unwatch(usize),
    Tab(Tab),
    View(Option<Kind>),
    ClearOutput,
    /// Back to the start of the same program.
    Restart,
    /// A new program, named and its text (pasted, typed or uploaded).
    Load(String, String),
}

/// The callback that does `Act`s, then draws the page again.
pub(crate) fn acting(session: &Shared, redraw: &UseForceUpdateHandle) -> Callback<Act> {
    let (session, redraw) = (session.clone(), redraw.clone());
    Callback::from(move |a: Act| {
        let mut d = session.borrow_mut();
        match a {
            Act::Restart => d.restart(None),
            Act::Load(name, text) => d.restart(Some((name, text))),
            a => {
                if let Ok(s) = d.session.as_mut() {
                    apply(s, a);
                }
            }
        }
        drop(d);
        redraw.force_update();
    })
}

fn apply(s: &mut Session, a: Act) {
    match a {
        Act::Key(k) => drop(s.handle(k)),
        Act::Toggle(line) => {
            s.cursor = line;
            s.handle(Key::plain(Code::F(9)));
        }
        Act::Watch(w) if !w.trim().is_empty() => {
            s.watches.push(w.trim().to_string());
            s.stopped();
        }
        Act::Watch(_) => {}
        Act::Unwatch(i) if i < s.watches.len() => {
            s.watches.remove(i);
            s.stopped();
        }
        Act::Unwatch(_) => {}
        Act::Tab(t) => {
            s.tab = t;
            if let Some(line) = s.stop_line() {
                s.cursor = line;
            }
        }
        Act::View(v) => {
            s.viewer = v;
            s.stopped();
        }
        Act::ClearOutput => s.out.borrow_mut().clear(),
        Act::Restart | Act::Load(..) => {}
    }
}

/// What a key on the page does: a step (the F keys, with Shift, and
/// the letters `xetal debug` reads), Shift-R restart, Shift-L clear
/// the output; nothing for a key typed into a field or one it does not
/// use (the browser keeps those).
pub(crate) fn act_of(e: &KeyboardEvent) -> Option<Act> {
    let typing = e
        .target()
        .and_then(|t| tag(&t))
        .is_some_and(|tag| tag == "INPUT" || tag == "TEXTAREA");
    if typing || e.ctrl_key() || e.meta_key() || e.alt_key() {
        return None;
    }
    let name = e.key();
    let code = match name.as_str() {
        "R" => return Some(Act::Restart),
        "L" => return Some(Act::ClearOutput),
        "ArrowUp" => Code::Up,
        "ArrowDown" => Code::Down,
        n if n.len() <= 3 && n.starts_with('F') => Code::F(n[1..].parse().ok()?),
        n if n.chars().count() == 1 && "cnsobr ".contains(n) => Code::Char(n.chars().next()?),
        _ => return None,
    };
    Some(Act::Key(Key {
        code,
        ctrl: false,
        alt: false,
        shift: e.shift_key(),
    }))
}

/// The tag name of an event's target, when it is an element.
fn tag(t: &web_sys::EventTarget) -> Option<String> {
    use wasm_bindgen::JsCast;
    t.dyn_ref::<web_sys::Element>()
        .map(web_sys::Element::tag_name)
}
