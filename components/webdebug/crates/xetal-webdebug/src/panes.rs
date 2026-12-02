//! The panes: the source with its margin (a click sets a breakpoint),
//! the stack, the variables, the watches (a box to add one), the
//! breakpoints, and the output or the viewer; the source's width and
//! the output's height are the editor's splits, moved by its dividers.

use xetal_debugtui::{Session, Tab};
use xetal_layout::{Axis, Split, divider};
use yew::prelude::*;

use crate::act::Act;

/// Every pane of the session at its stop.
pub(crate) fn panes(
    s: &Session,
    act: &Callback<Act>,
    (heat, split): (&UseStateHandle<bool>, &UseStateHandle<Split>),
) -> Html {
    let out = String::from_utf8_lossy(&s.out.borrow()).into_owned();
    html! {
        <div class="dbg-panes" style={split.style()}>
            <section class="dbg-source">{ source(s, act) }</section>
            { divider(Axis::Columns, split) }
            <aside class="dbg-side">
                { list("Stack", &s.shown.frames) }
                { list("Variables", &s.shown.vars) }
                { watches(s, act) }
                { list("Breakpoints", &breakpoints(s)) }
            </aside>
            { divider(Axis::Rows, split) }
            <section class="dbg-below">
                { crate::viewer::viewer(s, act, heat) }
                <h2>{ "Output" }<button class="dbg-x dbg-clear" onclick={act.reform(|_: MouseEvent| Act::ClearOutput)} title="Shift-L: clear the output shown">{ "Clear" }</button></h2>
                <pre class="dbg-output">{ out }</pre>
            </section>
        </div>
    }
}

/// The source tabs and the tab's lines, each after its margin.
fn source(s: &Session, act: &Callback<Act>) -> Html {
    let expanded = s.dbg.expansion(&s.file).is_some();
    let tab = |t: Tab, label: &str| {
        let class = classes!("dbg-tab", (s.tab == t).then_some("current"));
        html! { <button {class} onclick={act.reform(move |_: MouseEvent| Act::Tab(t))}>{ label }</button> }
    };
    let file = match s.tab {
        Tab::Expanded => xetal_debug::expanded(&s.file),
        _ => s.file.clone(),
    };
    let marks = s.breakpoints.get(&file).cloned().unwrap_or_default();
    let stop = s.stop_line();
    let text = s.text();
    let drawn = crate::code::lines(&text, s.tab != Tab::Written);
    let lines = drawn.into_iter().enumerate().map(|(i, line)| {
        let n = i + 1;
        let class = classes!("dbg-line", (stop == Some(n)).then_some("stop"), marks.contains(&n).then_some("break"));
        let onclick = act.reform(move |_: MouseEvent| Act::Toggle(n));
        html! { <div {class}><span class="dbg-margin" {onclick} title="Set or clear a breakpoint">{ format!("{n:>4} ") }</span>{ line }</div> }
    });
    html! {
        <>
            <h2>{ format!("{} — {}", s.file, s.why()) }</h2>
            <div class="dbg-tabs">{ tab(Tab::Rendered, "Rendered") }{ tab(Tab::Written, "As written") }if expanded { { tab(Tab::Expanded, "Expanded") } }</div>
            <pre class="dbg-code">{ for lines }</pre>
        </>
    }
}

fn list(title: &str, lines: &[String]) -> Html {
    html! { <div class="dbg-list"><h2>{ title }</h2><pre>{ lines.join("\n") }</pre></div> }
}

/// The watches, each removable, and a box that adds one on Enter.
fn watches(s: &Session, act: &Callback<Act>) -> Html {
    let a = act.clone();
    let onkeydown = Callback::from(move |e: KeyboardEvent| {
        if e.key() == "Enter" {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            a.emit(Act::Watch(input.value()));
            input.set_value("");
        }
    });
    let shown = s.shown.watches.iter().enumerate().map(|(i, w)| {
        let onclick = act.reform(move |_: MouseEvent| Act::Unwatch(i));
        html! { <div>{ w }{ " " }<button class="dbg-x" {onclick} title="Remove this watch">{ "x" }</button></div> }
    });
    html! {
        <div class="dbg-list">
            <h2>{ "Watches" }</h2>
            <pre>{ for shown }</pre>
            <input {onkeydown} placeholder="an expression, then Enter" spellcheck="false"/>
        </div>
    }
}

fn breakpoints(s: &Session) -> Vec<String> {
    let each = |(f, lines): (&String, &std::collections::BTreeSet<usize>)| {
        lines
            .iter()
            .map(move |l| format!("{f}:{l}"))
            .collect::<Vec<_>>()
    };
    s.breakpoints.iter().flat_map(each).collect()
}
