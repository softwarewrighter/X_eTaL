//! The hook: the list's state, opened after a pause, and its keys, on
//! the menu every host shares (`xetal-complete-mode`).

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::HtmlTextAreaElement;
use xetal_complete::{Completion, Context, complete};
use xetal_complete_mode::{Act, Host, Menu, Press, Settings};
use yew::prelude::*;

use crate::list::{accept, byte_offset, draw};

/// What the pane gets: the list to draw after the text area, the key
/// handler for the text area, and what to call after each input.
pub struct Suggest {
    pub list: Html,
    pub on_key: Callback<KeyboardEvent>,
    pub on_input: Callback<()>,
}

/// The list open (the completion and the chosen candidate), or closed.
pub(crate) type Open = UseStateHandle<Option<(Completion, usize)>>;

/// The menu: the mode for this page and the list's keys.
pub(crate) type Shared = Rc<RefCell<Menu>>;

/// The timers waiting for the pauses.
type Timers = Rc<RefCell<Vec<i32>>>;

/// Completion for the text area `area`; `files` are the saved files
/// (library names), `edit` takes the text after a candidate is written.
#[hook]
pub fn use_suggest(files: Vec<String>, area: NodeRef, edit: Callback<String>) -> Suggest {
    let open: Open = use_state(|| None);
    let notice = use_state(|| None::<String>);
    let menu: Shared = use_mut_ref(|| Menu::new(Settings::default_for(Host::Web)));
    let timers: Timers = use_mut_ref(Vec::new);
    let (o, a, m) = (open.clone(), area.clone(), menu.clone());
    let on_input = Callback::from(move |_: ()| schedule(&o, &m, &timers, &a, &files));
    let on_key = keys(
        open.clone(),
        menu.clone(),
        notice.clone(),
        (area.clone(), edit.clone()),
    );
    let shown = (*notice)
        .clone()
        .map(|n| html! { <div class="suggest-notice">{ n }</div> });
    let list = html! { <>{ draw(&open, &menu, &area, &edit) }{ for shown }</> };
    Suggest {
        list,
        on_key,
        on_input,
    }
}

/// After an input: the list open is refined at once; in `auto` the list
/// opens after the pause, and the libraries not imported join it after
/// the longer one; typing again restarts both.
fn schedule(open: &Open, menu: &Shared, timers: &Timers, area: &NodeRef, files: &[String]) {
    let Some(window) = web_sys::window() else {
        return;
    };
    timers
        .borrow_mut()
        .drain(..)
        .for_each(|id| window.clear_timeout_with_handle(id));
    let word = at_word(area);
    menu.borrow_mut().edited(word);
    match (open.is_some(), word) {
        (true, Some(_)) => show(open, menu, found(area, files, true)),
        (true, None) => open.set(None),
        _ => {}
    }
    let s = menu.borrow().settings;
    for wait in [s.pause_ms, s.index_pause_ms.max(s.pause_ms)] {
        let (open, menu, area, files) = (open.clone(), menu.clone(), area.clone(), files.to_vec());
        let later = Closure::once_into_js(move || {
            let due = menu.borrow_mut().due(wait);
            if let Some(index) = due {
                show(&open, &menu, found(&area, &files, index));
            }
        });
        let id = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            later.unchecked_ref(),
            wait as i32,
        );
        timers.borrow_mut().extend(id.ok());
    }
}

/// Open the list on `found`, unless the menu keeps it closed.
fn show(open: &Open, menu: &Shared, found: Option<Completion>) {
    let shown = found.filter(|c| menu.borrow_mut().show(c.start, c.candidates.len()));
    open.set(shown.map(|c| (c, 0)));
}

/// The start of the name being typed at the text area's cursor.
fn at_word(area: &NodeRef) -> Option<usize> {
    let area = area.cast::<HtmlTextAreaElement>()?;
    let text = area.value();
    let at = area.selection_start().ok().flatten().unwrap_or(0) as usize;
    xetal_complete_words::word_start(&text, byte_offset(&text, at))
}

/// The completion at the text area's cursor; libraries are the
/// standard ones and the saved files, and with `index` a standard one
/// the program does not import is offered with its import.
fn found(area: &NodeRef, files: &[String], index: bool) -> Option<Completion> {
    let area = area.cast::<HtmlTextAreaElement>()?;
    let text = area.value();
    let at = area.selection_start().ok().flatten().unwrap_or(0) as usize;
    let library = |name: &str| {
        let standard = xetal_libs::standard(name).map(String::from);
        standard.or_else(|| xetal_store::read(&format!("{name}.xtl")).ok())
    };
    STANDARD.with(|standard| {
        let ctx = Context {
            files,
            library: &library,
            session: "",
            history: &[],
            index: index.then_some(standard),
            buffers: &[],
        };
        complete(&text, byte_offset(&text, at), &ctx)
    })
}

thread_local! {
    /// The standard libraries as an index (tier T2): the page has no
    /// search path, so an export of one the program does not import is
    /// offered with its `u_se<` line.
    static STANDARD: xetal_complete_index::Index = xetal_complete_index::Index::build(&[]);
}

/// The list's keys, as in every host: Tab or Enter accepts, Up and Down
/// choose, Escape closes it for the word, Ctrl-G closes it or with no
/// list steps the mode down; Tab with no list completes at once (in
/// `tab`, or before the pause); any other key is the text area's.
fn keys(
    open: Open,
    menu: Shared,
    notice: UseStateHandle<Option<String>>,
    (area, edit): (NodeRef, Callback<String>),
) -> Callback<KeyboardEvent> {
    Callback::from(move |e: KeyboardEvent| {
        notice.set(None);
        let press = match (e.key().as_str(), e.ctrl_key()) {
            ("g", true) => Press::CtrlG,
            ("Tab", false) if !e.shift_key() => Press::Tab,
            ("Enter" | "ArrowDown" | "ArrowUp" | "Escape", _) if open.is_none() => return,
            ("Enter", _) => Press::Enter,
            ("ArrowDown", _) => Press::Down,
            ("ArrowUp", _) => Press::Up,
            ("Escape", _) => Press::Escape,
            _ => Press::Other,
        };
        let act = menu.borrow_mut().key(press);
        match (act, (*open).clone()) {
            (Act::Accept(i), Some((c, _))) => accept(&area, &c, i, &edit),
            (Act::Chose(n), Some((c, _))) => open.set(Some((c, n))),
            (Act::Complete, _) => match found(&area, &[], true) {
                Some(c) => accept(&area, &c, 0, &edit),
                None => return,
            },
            (Act::Stepped(mode), _) => notice.set(Some(format!(
                "completion: {} for this page (Ctrl-G)",
                mode.name()
            ))),
            (Act::Pass, _) => {
                open.set(None);
                return;
            }
            _ => {}
        }
        if !matches!(act, Act::Chose(_)) {
            open.set(None);
        }
        e.prevent_default();
    })
}
