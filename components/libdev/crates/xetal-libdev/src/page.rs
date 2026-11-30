//! The page: its bar (the library's name and kind, Leave), the five
//! panes in the splits the dividers move, and Run with Boxed in the
//! Program pane's heading; a note when a saved library of the other
//! kind and the same name is loaded with it.

use web_sys::{HtmlInputElement, HtmlSelectElement};
use xetal_layout::{Axis, divider, use_split};
use yew::prelude::*;

use crate::panes::{output, rendered, typed, types};
use crate::{Drafts, Kind};

#[derive(Properties, PartialEq)]
pub struct Props {
    /// Back to the editor.
    pub leave: Callback<()>,
}

/// The library and the program using it, one draft per kind; Run shows
/// the program's output in place of its types until either text is
/// edited; Leave goes back to the editor.
#[function_component(LibDevPage)]
pub fn page(p: &Props) -> Html {
    let drafts = use_state(Drafts::default);
    let ran = use_state(|| None::<String>);
    let boxes = use_state(|| false);
    let split = use_split();
    let (lib, program) = (drafts.library(), drafts.program().to_string());
    // The library in the store under its file's name, so the program's
    // u_se< finds it as it is typed.
    let _ = xetal_play::add_library(&lib.file(), &lib.text);
    let edit = |f: fn(&mut (crate::Library, String), String)| {
        let (d, r) = (drafts.clone(), ran.clone());
        Callback::from(move |text: String| {
            let mut next = (*d).clone();
            f(next.edit(), text);
            d.set(next);
            r.set(None);
        })
    };
    let file = lib.file();
    let stray = xetal_saved::stray(&file, &drafts.files(), |p| xetal_store::read(p).is_ok());
    let below = match &*ran {
        Some(text) => output(text),
        None => types(&program),
    };
    html! {
        <div class="app xetal-libdev">
            { bar(&drafts, &ran, &p.leave) }
            { stray.map(|other| stray_note(&file, &other, &ran)).unwrap_or_default() }
            <main class="panes libdev-panes" style={split.style()}>
                { typed(format!("Library {file}"), "library", &lib.text, edit(|d, t| d.0.text = t), Html::default()) }
                { divider(Axis::Columns, &split) }
                { rendered(format!("{file} rendered"), "library-drawn", &lib.text) }
                { typed("Program".to_string(), "program", &program, edit(|d, t| d.1 = t), run_controls(&drafts, &ran, &boxes)) }
                { rendered("Program rendered".to_string(), "program-drawn", &program) }
                { divider(Axis::Rows, &split) }
                { below }
            </main>
        </div>
    }
}

/// The library's name (marked when it is not a library's name), its
/// kind (each kind keeps its own draft), and Leave.
fn bar(
    drafts: &UseStateHandle<Drafts>,
    ran: &UseStateHandle<Option<String>>,
    leave: &Callback<()>,
) -> Html {
    let lib = drafts.library();
    let d = drafts.clone();
    let rename = Callback::from(move |e: InputEvent| {
        let input: HtmlInputElement = e.target_unchecked_into();
        let mut next = (*d).clone();
        next.edit().0.name = input.value();
        d.set(next);
    });
    let (d, r) = (drafts.clone(), ran.clone());
    let rekind = Callback::from(move |e: Event| {
        let select: HtmlSelectElement = e.target_unchecked_into();
        if let Some(kind) = Kind::of(&format!("x.{}", select.value())) {
            let mut next = (*d).clone();
            next.switch(kind);
            d.set(next);
            r.set(None);
        }
    });
    let option = |k: Kind| {
        let label = format!("{} (.{})", k.label(), k.extension());
        html! { <option value={k.extension()} selected={lib.kind == k}>{ label }</option> }
    };
    let bad = (!lib.named()).then_some("bad");
    html! {
        <nav class="toolbar libdev-bar">
            <span class="brand">{ "Library" }</span>
            <input class={classes!("libdev-name", bad)} value={lib.name.clone()} oninput={rename}
                spellcheck="false" aria-label="the library's name" title="A capital, then letters and digits"/>
            <select class="libdev-kind" onchange={rekind} aria-label="the library's kind">
                { option(Kind::Macros) }{ option(Kind::Functions) }
            </select>
            <button class="help" onclick={leave.reform(|_: MouseEvent| ())} title="Back to the editor">{ "Leave" }</button>
        </nav>
    }
}

/// Run and Boxed, in the Program pane's heading: Run shows the program's
/// output below in place of its types; Boxed draws results boxed, as the
/// editor's Box does.
fn run_controls(
    drafts: &UseStateHandle<Drafts>,
    ran: &UseStateHandle<Option<String>>,
    boxes: &UseStateHandle<bool>,
) -> Html {
    let (d, r, b) = (drafts.clone(), ran.clone(), boxes.clone());
    let run = Callback::from(move |_: MouseEvent| {
        xetal_play::set_boxed(*b);
        let done = xetal_play::run(d.program(), 1);
        r.set(Some(format!("{}{}", done.out, done.err)));
    });
    let b = boxes.clone();
    let toggle = Callback::from(move |_: Event| b.set(!*b));
    html! {
        <>
            <button class="run" onclick={run} title="Run the program">{ "Run" }</button>
            <label class="libdev-boxes" title="Draw results boxed">
                <input type="checkbox" checked={**boxes} onchange={toggle}/>{ "Boxed" }
            </label>
        </>
    }
}

/// A saved library of the other kind and the same name, which `u_se<`
/// loads with the one being written (an earlier session's, or the
/// earlier page's, which saved a macro library as `.xtl`): named, with
/// a button that removes it.
fn stray_note(file: &str, other: &str, ran: &UseStateHandle<Option<String>>) -> Html {
    let (path, r) = (other.to_string(), ran.clone());
    let remove = Callback::from(move |_: MouseEvent| {
        let done = xetal_saved::remove(&path).err();
        r.set(done);
    });
    html! {
        <p class="libdev-stray">
            { format!("{other} is saved too, and u_se< loads it with {file}. ") }
            <button class="remove" onclick={remove} title={format!("Delete the saved {other}")}>
                { format!("Remove {other}") }
            </button>
        </p>
    }
}

/// The view, shown while `shown` is set; Leave clears it.
pub fn page_on(shown: &UseStateHandle<bool>) -> Html {
    let s = shown.clone();
    let leave = Callback::from(move |_: ()| s.set(false));
    html! { <LibDevPage {leave}/> }
}
