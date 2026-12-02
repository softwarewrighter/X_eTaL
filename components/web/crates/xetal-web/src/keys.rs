//! The editor's keys in the browser. Browsers keep Ctrl-T (a new tab)
//! for themselves, so Zoom is Ctrl-. here; Run is Ctrl-Enter (and
//! Ctrl-R where the browser lets a page have it). Also where the page
//! was opened: `#tui` is the terminal page.

use yew::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Run,
    Zoom,
}

/// The action for a key pressed with Control (or Command) held.
pub fn action(key: &str, ctrl: bool) -> Option<Action> {
    match (ctrl, key) {
        (true, "Enter" | "r") => Some(Action::Run),
        (true, ".") => Some(Action::Zoom),
        _ => None,
    }
}

/// Keys for the whole page: Run, Zoom, and Escape to close Help.
pub(crate) fn keys(
    run: Callback<()>,
    zoom: Callback<()>,
    help: Callback<bool>,
) -> Callback<KeyboardEvent> {
    Callback::from(move |e: KeyboardEvent| {
        if e.key() == "Escape" {
            help.emit(false);
        }
        if let Some(act) = action(&e.key(), e.ctrl_key() || e.meta_key()) {
            e.prevent_default();
            match act {
                Action::Run => run.emit(()),
                Action::Zoom => zoom.emit(()),
            }
        }
    })
}

/// Whether the page was opened at `#tui`: the terminal page first.
pub(crate) fn wants_terminal() -> bool {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .is_some_and(|h| h == "#tui")
}

/// Zoom's toggle, Help's opener, and the pane taking the focus.
pub(crate) fn toggles(
    zoom: &UseStateHandle<bool>,
    help: &UseStateHandle<bool>,
    current: &UseStateHandle<crate::app::Pane>,
) -> (Callback<()>, Callback<bool>, Callback<crate::app::Pane>) {
    let (z, h, c) = (zoom.clone(), help.clone(), current.clone());
    (
        Callback::from(move |_: ()| z.set(!*z)),
        Callback::from(move |open: bool| h.set(open)),
        Callback::from(move |p| c.set(p)),
    )
}

/// The page shown in place of the editor: the terminal page (and how
/// it is left and what it opened), the debugger page, Explore mode, or
/// the library development view.
pub(crate) struct Pages {
    pub(crate) tui: UseStateHandle<bool>,
    pub(crate) leave: UseStateHandle<u32>,
    pub(crate) opened: UseStateHandle<(u32, String)>,
    pub(crate) debugging: UseStateHandle<bool>,
    pub(crate) exploring: UseStateHandle<bool>,
    pub(crate) library: UseStateHandle<bool>,
}

#[hook]
pub(crate) fn use_pages() -> Pages {
    Pages {
        tui: use_state(wants_terminal),
        leave: use_state(|| 0u32),
        opened: use_state(|| (0u32, String::new())),
        debugging: use_state(|| false),
        exploring: use_state(|| false),
        library: use_state(|| false),
    }
}

/// The page shown in place of the editor, when one is: the debugger,
/// Explore mode or the library development view, on the file.
pub(crate) fn other_page(pages: &Pages, name: &str, text: &str) -> Option<Html> {
    if *pages.debugging {
        Some(xetal_webdebug::page_on(name, text, &pages.debugging))
    } else if *pages.exploring {
        Some(xetal_webexplore::page_on(name, text, &pages.exploring))
    } else if *pages.library {
        Some(xetal_libdev::page_on(&pages.library))
    } else {
        None
    }
}
