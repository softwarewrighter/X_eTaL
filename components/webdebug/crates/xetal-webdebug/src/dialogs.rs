//! The dialogs: Help (the keys and the clicks), and the program to
//! debug, typed, pasted or uploaded in place of the editor's file.

use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{HtmlInputElement, HtmlTextAreaElement};
use yew::prelude::*;

/// Which dialog is open.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Dialog {
    Help,
    Source,
}

/// The Help dialog; its button closes it.
pub(crate) fn help(close: Callback<()>) -> Html {
    let rows = [
        ("F5 or c", "continue to the next breakpoint"),
        ("F10 or n", "step over: the next statement here or outside"),
        ("F11 or s", "step in: each application, then into the call"),
        ("Shift-F11 or o", "step out of this call"),
        ("Shift-F5 or b", "step back to the statement before"),
        ("r", "reverse continue: back to the breakpoint hit before"),
        (
            "Shift-R, Restart",
            "the program again from its start, breakpoints and watches kept",
        ),
        ("Shift-L, Clear", "clear the output shown"),
        (
            "Source",
            "debug other code: type it, paste it or upload a file",
        ),
        (
            "a click in the margin",
            "a breakpoint on that line, or off again",
        ),
        ("the Watches box", "an expression, evaluated at every stop"),
        (
            "Viewer",
            "the last watch, or the first array among the variables, as a grid, slices or cubes",
        ),
        ("Rendered, As written", "the source decorated, or as typed"),
    ];
    let rows = rows
        .iter()
        .map(|(k, d)| html! { <tr><td><kbd>{ *k }</kbd></td><td>{ *d }</td></tr> });
    html! {
        <div class="dbg-help" role="dialog">
            <h2>{ "Debugging" }</h2>
            <p>{ "The program stops before its first statement. Stepping back goes to the statement before; output already shown is not shown again." }</p>
            <table>{ for rows }</table>
            <button onclick={close.reform(|_: MouseEvent| ())}>{ "Close" }</button>
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct SourceProps {
    /// The program being debugged: its name and its text.
    pub name: AttrValue,
    pub text: AttrValue,
    /// Debug a program: its name and text.
    pub load: Callback<(String, String)>,
    pub close: Callback<()>,
}

/// A program, its name and its text, being written.
type Draft = UseStateHandle<(String, String)>;

/// The program to debug: the one being debugged to begin with; typed,
/// cleared, pasted or uploaded; Debug starts it (the editor's file is
/// left as it is).
#[function_component(SourceDialog)]
pub(crate) fn source_dialog(p: &SourceProps) -> Html {
    let draft: Draft = use_state(|| (p.name.to_string(), p.text.to_string()));
    let edit = |f: fn(&HtmlTextAreaElement) -> String| {
        let d = draft.clone();
        move |e: InputEvent| d.set((d.0.clone(), f(&e.target_unchecked_into())))
    };
    let d = draft.clone();
    let clear = Callback::from(move |_: MouseEvent| d.set((d.0.clone(), String::new())));
    let (load, close, d) = (p.load.clone(), p.close.clone(), draft.clone());
    let debug = Callback::from(move |_: MouseEvent| {
        load.emit((*d).clone());
        close.emit(());
    });
    html! {
        <div class="dbg-help dbg-sourcebox" role="dialog" aria-label="the program to debug">
            <h2>{ format!("The program to debug ({})", draft.0) }</h2>
            <p>{ "Type or paste a program, or upload a file; Debug starts it from its first statement. The editor's file is not changed." }</p>
            <textarea aria-label="program to debug, as typed" spellcheck="false"
                value={draft.1.clone()} oninput={edit(|t| t.value())}/>
            <div class="dbg-sourcebar">
                <button class="dbg-go" onclick={debug}>{ "Debug" }</button>
                <button onclick={clear} title="An empty program, to type or paste into">{ "Clear" }</button>
                <button onclick={pasting(&draft)} title="The clipboard's text in place of the program">{ "Paste" }</button>
                <label class="dbg-upload" title="A file from this computer in place of the program">
                    { "Upload a file " }<input type="file" accept=".xtl,.txt,text/plain" onchange={uploading(&draft)}/>
                </label>
                <button onclick={p.close.reform(|_: MouseEvent| ())}>{ "Cancel" }</button>
            </div>
        </div>
    }
}

/// Paste: the clipboard's text becomes the program (the browser may
/// ask first).
fn pasting(draft: &Draft) -> Callback<MouseEvent> {
    let d = draft.clone();
    Callback::from(move |_: MouseEvent| {
        let Some(window) = web_sys::window() else {
            return;
        };
        let (d, read) = (d.clone(), window.navigator().clipboard().read_text());
        spawn_local(async move {
            if let Some(text) = JsFuture::from(read).await.ok().and_then(|v| v.as_string()) {
                d.set((d.0.clone(), text));
            }
        });
    })
}

/// Upload: the chosen file becomes the program, under its own name.
fn uploading(draft: &Draft) -> Callback<Event> {
    let d = draft.clone();
    Callback::from(move |e: Event| {
        let input: HtmlInputElement = e.target_unchecked_into();
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        let (d, name, read) = (d.clone(), file.name(), file.text());
        spawn_local(async move {
            if let Some(text) = JsFuture::from(read).await.ok().and_then(|v| v.as_string()) {
                d.set((name, text));
            }
        });
    })
}
