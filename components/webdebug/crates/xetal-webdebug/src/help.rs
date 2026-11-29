//! Help: the keys and the clicks.

use yew::prelude::*;

/// The Help dialog; its button closes it.
pub(crate) fn dialog(close: Callback<()>) -> Html {
    let rows = [
        ("F5 or c", "continue to the next breakpoint"),
        ("F10 or n", "step over: the next statement here or outside"),
        ("F11 or s", "step in: each application, then into the call"),
        ("Shift-F11 or o", "step out of this call"),
        ("Shift-F5 or b", "step back to the statement before"),
        ("r", "reverse continue: back to the breakpoint hit before"),
        (
            "a click in the margin",
            "a breakpoint on that line, or off again",
        ),
        ("the Watches box", "an expression, evaluated at every stop"),
        (
            "Viewer",
            "the last watch, or the first array among the variables, as a grid, slices or cubes",
        ),
    ];
    let rows = rows
        .iter()
        .map(|(k, d)| html! { <tr><td>{ *k }</td><td>{ *d }</td></tr> });
    html! {
        <div class="dbg-help" role="dialog">
            <h2>{ "Debugging" }</h2>
            <p>{ "The program stops before its first statement. Stepping back goes to the statement before; output already shown is not shown again." }</p>
            <table>{ for rows }</table>
            <button onclick={close.reform(|_: MouseEvent| ())}>{ "Close" }</button>
        </div>
    }
}
