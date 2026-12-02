//! The page: the controls, the panes, and Help.

use web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};
use xetal_debugtui::Tab;
use xetal_keys::{Code, Key};
use xetal_layout::use_split;
use yew::prelude::*;

use crate::act::{Act, Shared, acting, key};

#[derive(Properties, PartialEq)]
pub struct Props {
    /// The program's name (its file, for its libraries) and its text.
    pub name: AttrValue,
    pub text: AttrValue,
    /// The seed `r_oll!` draws from.
    #[prop_or_default]
    pub seed: u64,
    /// Back to the editor.
    pub leave: Callback<()>,
}

/// The debugger on a program; Leave goes back to the editor.
#[function_component(DebugPage)]
pub fn page(p: &Props) -> Html {
    let (name, text, seed) = (p.name.clone(), p.text.clone(), p.seed);
    let session: Shared = use_mut_ref(move || {
        let mut started = xetal_debugtui::Session::start(&name, &text, seed);
        if let Ok(s) = started.as_mut() {
            s.tab = Tab::Rendered;
        }
        started
    });
    let (redraw, help, heat) = (use_force_update(), use_state(|| false), use_state(|| false));
    let split = use_split();
    let at = match &*session.borrow() {
        Ok(s) => (s.stop_line(), s.out.borrow().len()),
        Err(_) => (None, 0),
    };
    use_effect_with(at, |_| follow());
    let act = acting(&session, &redraw);
    let a = act.clone();
    let onkeydown = Callback::from(move |e: KeyboardEvent| {
        if let Some(k) = key(&e) {
            e.prevent_default();
            a.emit(Act::Key(k));
        }
    });
    let body = match &*session.borrow() {
        Ok(s) => crate::panes::panes(s, &act, (&heat, &split)),
        Err(e) => html! { <pre class="dbg-error">{ e }</pre> },
    };
    let (h1, h2) = (help.clone(), help.clone());
    let (open, close) = (
        Callback::from(move |_: ()| h1.set(true)),
        Callback::from(move |_: ()| h2.set(false)),
    );
    html! {
        <div class="xetal-debugger" tabindex="0" {onkeydown}>
            { controls(&act, &p.leave, open) }
            { body }
            if *help { { crate::help::dialog(close) } }
        </div>
    }
}

/// The step buttons (each with its key), Help and Leave.
fn controls(act: &Callback<Act>, leave: &Callback<()>, help: Callback<()>) -> Html {
    let button = |label: &str, title: &str, code: Code, shift: bool| {
        let k = Key {
            code,
            ctrl: false,
            alt: false,
            shift,
        };
        let onclick = act.reform(move |_: MouseEvent| Act::Key(k));
        html! { <button {onclick} title={title.to_string()}>{ label }</button> }
    };
    html! {
        <nav class="dbg-controls">
            { button("Continue", "F5: to the next breakpoint", Code::F(5), false) }
            { button("Over", "F10: the next statement here or outside", Code::F(10), false) }
            { button("In", "F11: each application, then into the call", Code::F(11), false) }
            { button("Out", "Shift-F11: out of this call", Code::F(11), true) }
            { button("Back", "Shift-F5: the statement before", Code::F(5), true) }
            { button("Reverse", "r: back to the breakpoint hit before", Code::Char('r'), false) }
            <button class="help" onclick={help.reform(|_: MouseEvent| ())}>{ "Help" }</button>
            <button onclick={leave.reform(|_: MouseEvent| ())} title="Back to the editor">{ "Leave" }</button>
        </nav>
    }
}

/// The debugger page on `text` (named `name`), rolling from a seed the
/// page draws (it has no clock to seed from); Leave clears `shown`.
pub fn page_on(name: &str, text: &str, shown: &UseStateHandle<bool>) -> Html {
    let s = shown.clone();
    let leave = Callback::from(move |_: ()| s.set(false));
    let seed = (js_sys::Math::random() * 1e9) as u64;
    html! { <DebugPage name={name.to_string()} text={text.to_string()} {seed} {leave}/> }
}

/// Keep the stop and the newest output in view: the stop's line
/// scrolled into the source pane, the output pane at its end.
fn follow() {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if let Ok(Some(out)) = doc.query_selector(".dbg-output") {
        out.set_scroll_top(out.scroll_height());
    }
    if let Ok(Some(line)) = doc.query_selector(".dbg-line.stop") {
        let options = ScrollIntoViewOptions::new();
        options.set_block(ScrollLogicalPosition::Nearest);
        line.scroll_into_view_with_scroll_into_view_options(&options);
    }
}
