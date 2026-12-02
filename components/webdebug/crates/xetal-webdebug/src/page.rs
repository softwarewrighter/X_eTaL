//! The page: the controls (each with its keys), the panes, and the
//! dialogs (Help, and the program to debug).

use web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};
use xetal_keys::{Code, Key};
use xetal_layout::use_split;
use yew::prelude::*;

use crate::act::{Act, Debugging, Shared, act_of, acting};
use crate::dialogs::{Dialog, SourceDialog};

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
    let shared: Shared = use_mut_ref(move || Debugging::start(&name, &text, seed));
    let (redraw, dialog, heat) = (use_force_update(), use_state(|| None), use_state(|| false));
    let split = use_split();
    let d = shared.borrow();
    let at = d
        .session
        .as_ref()
        .ok()
        .map(|s| (s.stop_line(), s.out.borrow().len()));
    use_effect_with(at, |_| follow());
    let act = acting(&shared, &redraw);
    let a = act.clone();
    let onkeydown = Callback::from(move |e: KeyboardEvent| {
        if let Some(act) = act_of(&e) {
            e.prevent_default();
            a.emit(act);
        }
    });
    let body = match &d.session {
        Ok(s) => crate::panes::panes(s, &act, (&heat, &split)),
        Err(e) => html! { <pre class="dbg-error">{ e }</pre> },
    };
    let open = |which: Dialog| {
        let w = dialog.clone();
        Callback::from(move |_: MouseEvent| w.set(Some(which)))
    };
    let shown = shown(&dialog, &d, &act);
    html! {
        <div class="xetal-debugger" tabindex="0" {onkeydown}>
            { controls(&act, &p.leave, (open(Dialog::Help), open(Dialog::Source))) }
            { body }
            { shown }
        </div>
    }
}

/// The dialog open, if one is: Help, or the program to debug (which
/// starts the program written in it).
fn shown(dialog: &UseStateHandle<Option<Dialog>>, d: &Debugging, act: &Callback<Act>) -> Html {
    let w = dialog.clone();
    let close = Callback::from(move |_: ()| w.set(None));
    match **dialog {
        Some(Dialog::Help) => crate::dialogs::help(close),
        Some(Dialog::Source) => html! {
            <SourceDialog name={d.name.clone()} text={d.text.clone()}
                load={act.reform(|(n, t)| Act::Load(n, t))} {close}/>
        },
        None => Html::default(),
    }
}

/// The step buttons, Restart and Source, each with its key shown;
/// Help and Leave.
fn controls(
    act: &Callback<Act>,
    leave: &Callback<()>,
    (help, source): (Callback<MouseEvent>, Callback<MouseEvent>),
) -> Html {
    let button = |label: &str, keys: &str, title: &str, a: Act| {
        let onclick = act.reform(move |_: MouseEvent| a.clone());
        html! { <button {onclick} title={title.to_string()}>{ label }<kbd>{ keys }</kbd></button> }
    };
    let step = |code: Code, shift: bool| {
        Act::Key(Key {
            code,
            ctrl: false,
            alt: false,
            shift,
        })
    };
    html! {
        <nav class="dbg-controls">
            { button("Continue", "F5", "F5 or c: to the next breakpoint", step(Code::F(5), false)) }
            { button("Over", "F10", "F10 or n: the next statement here or outside", step(Code::F(10), false)) }
            { button("In", "F11", "F11 or s: each application, then into the call", step(Code::F(11), false)) }
            { button("Out", "\u{21e7}F11", "Shift-F11 or o: out of this call", step(Code::F(11), true)) }
            { button("Back", "\u{21e7}F5", "Shift-F5 or b: the statement before", step(Code::F(5), true)) }
            { button("Reverse", "r", "r: back to the breakpoint hit before", step(Code::Char('r'), false)) }
            { button("Restart", "\u{21e7}R", "Shift-R: from the start again, breakpoints and watches kept", Act::Restart) }
            <button onclick={source} title="Debug other code: type it, paste it or upload a file">{ "Source\u{2026}" }</button>
            <button class="help" onclick={help} title="The keys and the clicks">{ "Help" }</button>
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
