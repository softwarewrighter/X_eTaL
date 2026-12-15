//! The editor's panes, which one has the focus, and Zoom's and Help's
//! toggles.

use yew::prelude::*;

/// A pane of the editor, as in `xetal edit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Source,
    Rendered,
    Output,
}

impl Pane {
    pub fn css(self) -> &'static str {
        match self {
            Pane::Source => "source",
            Pane::Rendered => "rendered",
            Pane::Output => "output",
        }
    }
}

/// Zoom's toggle, Help's opener, and the pane taking the focus.
pub fn toggles(
    zoom: &UseStateHandle<bool>,
    help: &UseStateHandle<bool>,
    current: &UseStateHandle<Pane>,
) -> (Callback<()>, Callback<bool>, Callback<Pane>) {
    let (z, h, c) = (zoom.clone(), help.clone(), current.clone());
    (
        Callback::from(move |_: ()| z.set(!*z)),
        Callback::from(move |open: bool| h.set(open)),
        Callback::from(move |p| c.set(p)),
    )
}
