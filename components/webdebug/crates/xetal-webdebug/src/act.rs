//! What the page does to the session: a key (a step), a breakpoint at
//! a line, a watch added or removed, a source tab, a view.

use std::cell::RefCell;
use std::rc::Rc;

use xetal_arrayview::Kind;
use xetal_debugtui::{Session, Tab};
use xetal_keys::{Code, Key};
use yew::prelude::*;

/// The session (or why the program did not load), shared by the page.
pub(crate) type Shared = Rc<RefCell<Result<Session, String>>>;

/// One thing done on the page.
#[derive(Clone, PartialEq)]
pub(crate) enum Act {
    Key(Key),
    Toggle(usize),
    Watch(String),
    Unwatch(usize),
    Tab(Tab),
    View(Option<Kind>),
}

/// The callback that does `Act`s, then draws the page again.
pub(crate) fn acting(session: &Shared, redraw: &UseForceUpdateHandle) -> Callback<Act> {
    let (session, redraw) = (session.clone(), redraw.clone());
    Callback::from(move |a: Act| {
        if let Ok(s) = session.borrow_mut().as_mut() {
            apply(s, a);
        }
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
    }
}

/// A page key as the debugger's key: the F keys (with Shift) and the
/// letters `xetal debug` reads; none for a key typed into a field or
/// one it does not use (the browser keeps those).
pub(crate) fn key(e: &KeyboardEvent) -> Option<Key> {
    let typing = e
        .target()
        .and_then(|t| tag(&t))
        .is_some_and(|tag| tag == "INPUT");
    if typing || e.ctrl_key() || e.meta_key() || e.alt_key() {
        return None;
    }
    let name = e.key();
    let code = match name.as_str() {
        "ArrowUp" => Code::Up,
        "ArrowDown" => Code::Down,
        n if n.len() <= 3 && n.starts_with('F') => Code::F(n[1..].parse().ok()?),
        n if n.chars().count() == 1 && "cnsobr ".contains(n) => Code::Char(n.chars().next()?),
        _ => return None,
    };
    Some(Key {
        code,
        ctrl: false,
        alt: false,
        shift: e.shift_key(),
    })
}

/// The tag name of an event's target, when it is an element.
fn tag(t: &web_sys::EventTarget) -> Option<String> {
    use wasm_bindgen::JsCast;
    t.dyn_ref::<web_sys::Element>()
        .map(web_sys::Element::tag_name)
}
