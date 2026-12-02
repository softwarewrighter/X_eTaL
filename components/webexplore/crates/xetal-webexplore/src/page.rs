//! The page: the controls, the source and the side, Help; the text run
//! again a moment after typing stops.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::prelude::*;

use crate::run::{self, PAUSE_MS, Shown};

/// A subexpression's place: its byte offsets in the text.
pub(crate) type Span = (usize, usize);

/// The hovered and the selected expression, and how to change them.
#[derive(Clone)]
pub(crate) struct Marks {
    pub hovered: Option<Span>,
    pub selected: Option<Span>,
    pub hover: Callback<Option<Span>>,
    pub select: Callback<Span>,
}

impl Marks {
    /// The expression in focus: the hovered one, else the selected.
    pub(crate) fn focus(&self) -> Option<Span> {
        self.hovered.or(self.selected)
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    /// The program's name (its file, for its libraries) and its text.
    pub name: AttrValue,
    pub text: AttrValue,
    /// Back to the editor.
    pub leave: Callback<()>,
}

/// Explore mode on a text; Leave goes back to the editor.
#[function_component(ExplorePage)]
pub fn page(p: &Props) -> Html {
    let (name, start) = (p.name.to_string(), p.text.to_string());
    let shown = use_mut_ref(|| run::first(&name, &start));
    let (text, generation) = (use_state(|| start.clone()), use_mut_ref(|| 0u32));
    let (hovered, selected) = (use_state(|| None::<Span>), use_state(|| None::<Span>));
    let (as_tree, help) = (use_state(|| false), use_state(|| false));
    let input = typed(&text, &generation, &shown, name, use_force_update());
    let marks = marks(&hovered, &selected);
    let s = shown.borrow();
    let live = (*text == s.src).then_some(&*s.tree);
    let h = help.clone();
    let close = Callback::from(move |_: ()| h.set(false));
    html! {
        <div class="xetal-explorer">
            { controls(&as_tree, &help, &p.leave) }
            if let Some(e) = &s.error {
                <div class="ex-error" role="status">{ e }{ s.earlier.then_some("\n(the values shown are from the last run without an error)") }</div>
            }
            <div class="ex-panes">
                { crate::source::source(&text, live, &marks, input) }
                { crate::side::side(&s, &marks, *as_tree) }
            </div>
            if *help { { crate::help::dialog(close) } }
        </div>
    }
}

/// Hover and select: a second click on the selected expression clears it.
fn marks(hovered: &UseStateHandle<Option<Span>>, selected: &UseStateHandle<Option<Span>>) -> Marks {
    let (h, s) = (hovered.clone(), selected.clone());
    Marks {
        hovered: **hovered,
        selected: **selected,
        hover: Callback::from(move |span| h.set(span)),
        select: Callback::from(move |span| s.set((*s != Some(span)).then_some(span))),
    }
}

/// Typing: the text changes now, and is run when no key has come for
/// `PAUSE_MS` (a later key makes an earlier wait do nothing).
fn typed(
    text: &UseStateHandle<String>,
    generation: &Rc<RefCell<u32>>,
    shown: &Rc<RefCell<Shown>>,
    name: String,
    redraw: UseForceUpdateHandle,
) -> Callback<String> {
    let (text, generation, shown) = (text.clone(), generation.clone(), shown.clone());
    Callback::from(move |v: String| {
        text.set(v.clone());
        *generation.borrow_mut() += 1;
        let mine = *generation.borrow();
        let (generation, shown, name, redraw) = (
            generation.clone(),
            shown.clone(),
            name.clone(),
            redraw.clone(),
        );
        later(move || {
            if *generation.borrow() == mine {
                let next = run::next(&shown.borrow(), &name, &v);
                *shown.borrow_mut() = next;
                redraw.force_update();
            }
        });
    })
}

/// Run `f` after the pause.
fn later(f: impl FnOnce() + 'static) {
    let f = Closure::once_into_js(f);
    if let Some(w) = web_sys::window() {
        let _ =
            w.set_timeout_with_callback_and_timeout_and_arguments_0(f.unchecked_ref(), PAUSE_MS);
    }
}

/// Values or Tree, Help, Leave.
fn controls(
    as_tree: &UseStateHandle<bool>,
    help: &UseStateHandle<bool>,
    leave: &Callback<()>,
) -> Html {
    let (t, h) = (as_tree.clone(), help.clone());
    let flip = Callback::from(move |_: MouseEvent| t.set(!*t));
    let open = Callback::from(move |_: MouseEvent| h.set(true));
    let pressed = if **as_tree { "true" } else { "false" };
    html! {
        <nav class="ex-controls">
            <button onclick={flip} aria-pressed={pressed} title="the values as the expression's tree, or as a list">{ "Tree" }</button>
            <button class="help" onclick={open}>{ "Help" }</button>
            <button onclick={leave.reform(|_: MouseEvent| ())} title="Back to the editor">{ "Leave" }</button>
        </nav>
    }
}

/// Explore mode on `text` (named `name`); Leave clears `shown`.
pub fn page_on(name: &str, text: &str, shown: &UseStateHandle<bool>) -> Html {
    let s = shown.clone();
    let leave = Callback::from(move |_: ()| s.set(false));
    html! { <ExplorePage name={name.to_string()} text={text.to_string()} {leave}/> }
}
