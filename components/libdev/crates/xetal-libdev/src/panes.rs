//! The panes: a text as typed (a text area) or rendered (decorated),
//! and the program's types below. The page's `.pane` styles frame them.

use web_sys::HtmlTextAreaElement;
use xetal_play::{check, decorated, rainbow_class};
use yew::prelude::*;

fn frame(title: String, area: &'static str, body: Html) -> Html {
    html! {
        <section class={classes!("pane", area)}>
            <h2>{ title }</h2>
            { body }
        </section>
    }
}

/// A text as typed; each edit is given to `edit`.
pub(crate) fn typed(title: String, area: &'static str, text: &str, edit: Callback<String>) -> Html {
    let oninput = Callback::from(move |e: InputEvent| {
        let typed: HtmlTextAreaElement = e.target_unchecked_into();
        edit.emit(typed.value());
    });
    let label = format!("{title}, as typed");
    let body = html! {
        <textarea value={text.to_string()} {oninput} spellcheck="false" autocomplete="off" aria-label={label}/>
    };
    frame(title, area, body)
}

/// A text drawn decorated, colored by token class.
pub(crate) fn rendered(title: String, area: &'static str, text: &str) -> Html {
    let spans = decorated(text).into_iter().map(|s| {
        let class = classes!(format!("c-{:?}", s.class).to_lowercase(), rainbow_class(&s));
        html! { <span {class}>{ s.text }</span> }
    });
    frame(title, area, html! { <pre tabindex="0">{ for spans }</pre> })
}

/// The program's types, as the editor's Types pane shows them.
pub(crate) fn types(program: &str) -> Html {
    let body = html! { <pre tabindex="0">{ check(program).join("\n") }</pre> };
    frame("Types".to_string(), "output", body)
}
