//! Running a program from the page, saving it, following its output, and
//! the files the terminal page's shell sees (yours first).

use xetal_play::Run;
use xetal_runner::{Mode, Request};
use xetal_webtui::Files;
use yew::prelude::*;

/// A run of `text`, with the saved files (workers have no local
/// storage) and a fresh seed for `r_oll!`.
pub(crate) fn request(text: &str, paths: &[String], mode: Mode) -> Request {
    let files = paths
        .iter()
        .filter_map(|p| xetal_store::read(p).ok().map(|t| (p.clone(), t)));
    let seed = (js_sys::Math::random() * 4_294_967_296.0) as u64;
    Request {
        src: text.to_string(),
        seed,
        mode,
        boxed: false,
        frames: false,
        files: files.collect(),
    }
}

/// Save the text under its name, or (`true`) under a name asked for.
pub(crate) fn saving(
    text: UseStateHandle<String>,
    name: UseStateHandle<String>,
    files: UseStateHandle<Vec<String>>,
) -> Callback<bool> {
    Callback::from(move |ask: bool| {
        let chosen = match ask {
            true => web_sys::window().and_then(|w| {
                w.prompt_with_message_and_default("Save as", &name)
                    .ok()
                    .flatten()
            }),
            false => Some((*name).clone()),
        };
        let Some(path) = chosen.filter(|p| !p.trim().is_empty()) else {
            return;
        };
        if xetal_store::write(path.trim(), &text).is_ok() {
            name.set(path.trim().to_string());
            files.set(xetal_webstore::saved());
        }
    })
}

/// Keep the output pane scrolled to its end as output arrives.
#[hook]
pub(crate) fn use_follow(result: &Option<Run>, pane: NodeRef) {
    use_effect_with(result.clone(), move |_| {
        if let Some(pane) = pane.cast::<web_sys::Element>() {
            pane.set_scroll_top(pane.scroll_height());
        }
    });
}

/// The shell's files: yours in the store, then the demos, the standard
/// libraries and the collection (xetal-demos).
pub(crate) const FILES: Files = Files {
    read: xetal_demos::read,
    list,
};

fn list() -> Vec<String> {
    let mut names = xetal_webstore::saved();
    names.extend(xetal_demos::names());
    names
}
