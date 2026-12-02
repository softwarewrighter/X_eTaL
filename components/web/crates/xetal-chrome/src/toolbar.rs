//! The editor's toolbar: the yellow logo and the name, Open, the file's name, Save, Save
//! as, Clear, the run buttons (Run or Stop, Notebook, Step, Reset), Zoom,
//! Terminal, Debug, Explore, Library and Help; and the terminal page's bar.

use xetal_base::LANG_NAME;
use yew::prelude::*;

use crate::menu::OpenMenu;
use crate::running::{RunButtons, run_buttons};

/// What the toolbar's controls do.
pub struct Bar {
    pub load: Callback<(String, String)>,
    pub save: Callback<bool>,
    pub runs: RunButtons,
    pub zoom: Callback<()>,
    /// Switch to the terminal page (xetal edit as in the terminal), and back.
    pub terminal: Callback<()>,
    /// Switch to the debugger page on the file, and back.
    pub debug: Callback<()>,
    /// Switch to Explore mode on the file (each subexpression's value), and back.
    pub explore: Callback<()>,
    /// Switch to the library development view, and back.
    pub library: Callback<()>,
    pub help: Callback<bool>,
    /// What Open offers, as (group, value, label), and how a value opens.
    pub options: Vec<(&'static str, String, String)>,
    pub open: fn(&str) -> Option<(String, String)>,
    /// The file's name, and whether a pane is zoomed.
    pub name: String,
    pub zoomed: bool,
}

/// The logo, Open (demos, libraries, your files), the file's name,
/// Save, Save as, Clear, Run, Zoom, Terminal, Debug, Explore, Library and Help.
pub fn toolbar(bar: Bar) -> Html {
    let (load, open) = (bar.load.clone(), bar.open);
    let pick = Callback::from(move |value: String| {
        if let Some(opened) = open(&value) {
            load.emit(opened);
        }
    });
    html! {
        <nav class="toolbar">
            <img class="logo" src="xetal-logo-yellow.png" alt={LANG_NAME}/>
            <span class="brand">{ LANG_NAME }</span>
            <OpenMenu options={bar.options.clone()} {pick}/>
            <span class="name" title="The file being edited">{ &bar.name }</span>
            <button onclick={bar.save.reform(|_| false)} title="Save in this browser">{ "Save" }</button>
            <button onclick={bar.save.reform(|_| true)} title="Save under another name">{ "Save as" }</button>
            <button onclick={clearing(&bar)} title="Stop any run, and an empty editor">{ "Clear" }</button>
            { run_buttons(&bar.runs) }
            <button onclick={bar.zoom.reform(|_| ())} title="Zoom the current pane (Ctrl-.)">
                { if bar.zoomed { "Unzoom" } else { "Zoom" } }
            </button>
            <button onclick={bar.terminal.reform(|_| ())} title="The same file in xetal edit, the terminal editor, drawn in the page">{ "Terminal" }</button>
            <button onclick={bar.debug.reform(|_| ())} title="Step through the program: breakpoints, variables, watches, stepping back">{ "Debug" }</button>
            <button onclick={bar.explore.reform(|_| ())} title="Every part of an expression with its value: type, hover, select">{ "Explore" }</button>
            <button onclick={bar.library.reform(|_| ())} title="Write a library and a program using it, side by side">{ "Library" }</button>
            <button class="help" onclick={bar.help.reform(|_| true)} title="How it works">{ "Help" }</button>
        </nav>
    }
}

/// The terminal page's bar: the logo, the page's name, Open (a file
/// in the editor), the file's name, the way back to the three panes,
/// and Help.
pub fn terminal_bar(
    name: &str,
    back: Callback<()>,
    help: Callback<bool>,
    (options, pick): (Vec<(&'static str, String, String)>, Callback<String>),
) -> Html {
    html! {
        <nav class="toolbar">
            <img class="logo" src="xetal-logo-yellow.png" alt={LANG_NAME}/>
            <span class="brand">{ LANG_NAME }</span>
            <OpenMenu {options} {pick}/>
            <span class="name" title="The file last opened in xetal edit">{ name }</span>
            <button onclick={back.reform(|_| ())} title="Back to the three panes with this file (exit, or Ctrl-D at the prompt, does the same)">{ "Three panes" }</button>
            <button class="help" onclick={help.reform(|_| true)} title="How it works">{ "Help" }</button>
        </nav>
    }
}

/// Clear: stop any run, then an empty editor.
fn clearing(bar: &Bar) -> Callback<MouseEvent> {
    let (clear, load) = (bar.runs.clear.clone(), bar.load.clone());
    Callback::from(move |_| {
        clear.emit(());
        load.emit(("untitled.xtl".to_string(), String::new()));
    })
}
