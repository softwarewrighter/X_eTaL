//! The Help dialog's frame: closed by its X, a click outside it, or
//! Escape (the app's keys); and its section on the views beside the
//! editor.

use yew::prelude::*;

/// The Help dialog; closed by its X, a click outside it, or Escape.
pub fn help(close: Callback<()>) -> Html {
    let outside = close.reform(|_: MouseEvent| ());
    let inside = Callback::from(|e: MouseEvent| e.stop_propagation());
    html! {
        <div class="overlay" onclick={outside}>
            <div class="dialog" onclick={inside} role="dialog" aria-label="Help">
                <button class="close" onclick={close.reform(|_| ())} title="Close (Escape)">
                    { "\u{00d7}" }
                </button>
                { crate::help::help_text() }
            </div>
        </div>
    }
}

/// The other views: Terminal, Debug and Library.
pub(crate) fn views() -> Html {
    html! {
        <>
            <h2>{ "Other views" }</h2>
            <ul>
                <li><b>{ "Terminal" }</b>{ " opens a shell, as at a terminal, on the file in xetal edit (also at #tui): \
                       the editor's keys (Ctrl-S save, Ctrl-R or F5 run, Ctrl-L lint, Ctrl-Q quit to the prompt); at the \
                       $ prompt xetal's commands run (xetal run life.xtl, xetal repl, help, ls); exit returns." }</li>
                <li><b>{ "Debug" }</b>{ " steps through the file: Continue (F5), Over (F10), In (F11), Out (Shift-F11), \
                       Back (Shift-F5); a click in the margin sets a breakpoint; the variables, watches (type one) \
                       and the viewer (a grid, slices or cubes of an array) at each stop; Leave returns." }</li>
                <li><b>{ "Explore" }</b>{ " runs an expression (the file, to begin with) and keeps every part's \
                       value: type it in ASCII, see it rendered, and it runs again a moment after you stop (an \
                       error is shown above the last result that ran); hover over or click a part to see its \
                       value and type, click a value to mark its expression; Tree draws the values as the \
                       expression's tree; Leave returns." }</li>
                <li><b>{ "Library" }</b>{ " writes a library beside a program using it: the library's name and \
                       kind (macros, Name.xtlm, or functions, Name.xtl) above, its text typed and rendered, the \
                       program (\"n:\" u_se< \"Name\") typed and rendered under it, and the program's types below; \
                       the library is kept under its name as it is typed, so u_se< finds it; Leave returns." }</li>
            </ul>
        </>
    }
}
