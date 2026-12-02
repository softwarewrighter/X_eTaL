//! Help: what the page shows and what a click does.

use yew::prelude::*;

/// The Help dialog; its button closes it.
pub(crate) fn dialog(close: Callback<()>) -> Html {
    let rows = [
        (
            "type",
            "an expression or a program, in ASCII; it runs again a moment after you stop",
        ),
        (
            "hover",
            "over the rendered text: the smallest expression there, and its value",
        ),
        (
            "click",
            "on the rendered text, a value or a node of the tree: select it (again: none)",
        ),
        (
            "Tree / Values",
            "the values as the expression's tree, or as a list",
        ),
        ("an error", "is shown above the last result that ran"),
        (
            "a budget",
            "a run stops after 200000 steps; the values it reached are shown",
        ),
    ];
    let rows = rows
        .iter()
        .map(|(k, d)| html! { <tr><td>{ *k }</td><td>{ *d }</td></tr> });
    html! {
        <div class="ex-help" role="dialog">
            <h2>{ "Exploring" }</h2>
            <p>{ "Every part of the expression keeps the value it had when the program ran, the first time it ran." }</p>
            <table>{ for rows }</table>
            <button onclick={close.reform(|_: MouseEvent| ())}>{ "Close" }</button>
        </div>
    }
}
