//! The pages shown in place of the editor, and where the page was
//! opened: `#tui` is the terminal page; the debugger, Explore mode and
//! the library development view open on the file.

use yew::prelude::*;

/// Whether the page was opened at `#tui`: the terminal page first.
pub fn wants_terminal() -> bool {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .is_some_and(|h| h == "#tui")
}

/// The page shown in place of the editor: the terminal page (and how
/// it is left and what it opened), the debugger page, Explore mode, or
/// the library development view.
pub struct Pages {
    pub tui: UseStateHandle<bool>,
    pub leave: UseStateHandle<u32>,
    pub opened: UseStateHandle<(u32, String)>,
    pub debugging: UseStateHandle<bool>,
    pub exploring: UseStateHandle<bool>,
    pub library: UseStateHandle<bool>,
}

#[hook]
pub fn use_pages() -> Pages {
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
pub fn other_page(pages: &Pages, name: &str, text: &str) -> Option<Html> {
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
