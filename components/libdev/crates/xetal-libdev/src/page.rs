//! The page: its bar (the library's name and kind, Leave) and the five
//! panes in the splits the dividers move.

use web_sys::{HtmlInputElement, HtmlSelectElement};
use xetal_layout::{Axis, divider, use_split};
use yew::prelude::*;

use crate::panes::{rendered, typed, types};
use crate::{Kind, Library};

#[derive(Properties, PartialEq)]
pub struct Props {
    /// Back to the editor.
    pub leave: Callback<()>,
}

/// The library and the program using it; Leave goes back to the editor.
#[function_component(LibDevPage)]
pub fn page(p: &Props) -> Html {
    let start = use_memo((), |_| Kind::Macros.start());
    let lib = use_state(|| start.0.clone());
    let program = use_state(|| start.1.clone());
    let split = use_split();
    // The library in the store under its file's name, so the program's
    // u_se< finds it as it is typed.
    let _ = xetal_play::add_library(&lib.file(), &lib.text);
    let l = lib.clone();
    let edit_lib = Callback::from(move |text: String| {
        l.set(Library {
            text,
            ..(*l).clone()
        })
    });
    let p2 = program.clone();
    let edit_program = Callback::from(move |text: String| p2.set(text));
    let file = lib.file();
    html! {
        <div class="app xetal-libdev">
            { bar(&lib, &p.leave) }
            <main class="panes libdev-panes" style={split.style()}>
                { typed(format!("Library {file}"), "library", &lib.text, edit_lib) }
                { divider(Axis::Columns, &split) }
                { rendered(format!("{file} rendered"), "library-drawn", &lib.text) }
                { typed("Program".to_string(), "program", &program, edit_program) }
                { rendered("Program rendered".to_string(), "program-drawn", &program) }
                { divider(Axis::Rows, &split) }
                { types(&program) }
            </main>
        </div>
    }
}

/// The library's name (marked when it is not a library's name), its
/// kind, and Leave.
fn bar(lib: &UseStateHandle<Library>, leave: &Callback<()>) -> Html {
    let l = lib.clone();
    let rename = Callback::from(move |e: InputEvent| {
        let input: HtmlInputElement = e.target_unchecked_into();
        l.set(Library {
            name: input.value(),
            ..(*l).clone()
        });
    });
    let l = lib.clone();
    let rekind = Callback::from(move |e: Event| {
        let select: HtmlSelectElement = e.target_unchecked_into();
        let kind = Kind::of(&format!("x.{}", select.value())).unwrap_or(l.kind);
        l.set(Library {
            kind,
            ..(*l).clone()
        });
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

/// The view, shown while `shown` is set; Leave clears it.
pub fn page_on(shown: &UseStateHandle<bool>) -> Html {
    let s = shown.clone();
    let leave = Callback::from(move |_: ()| s.set(false));
    html! { <LibDevPage {leave}/> }
}
