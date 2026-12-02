//! The source: the text as typed, in a box, and as rendered under it,
//! where a hover or a click picks the smallest expression at that place.

use web_sys::HtmlTextAreaElement;
use xetal_explore_tree::{Tree, innermost};
use xetal_view::Segment;
use yew::prelude::*;

use crate::page::{Marks, Span};

/// The box to type in and the text rendered under it; when the text is
/// the one `tree` ran from, a place in it picks a node.
pub(crate) fn source(
    text: &str,
    tree: Option<&Tree>,
    marks: &Marks,
    input: Callback<String>,
) -> Html {
    let oninput =
        input.reform(|e: InputEvent| e.target_unchecked_into::<HtmlTextAreaElement>().value());
    let leave = marks.hover.reform(|_: MouseEvent| None);
    let spans = xetal_view::view(text)
        .into_iter()
        .map(|s| segment(s, tree, marks));
    html! {
        <section class="ex-source">
            <textarea aria-label="expression, as typed" spellcheck="false"
                value={text.to_string()} {oninput}/>
            <pre class="ex-rendered" aria-label="expression, as rendered" onmouseleave={leave}>
                { for spans }
            </pre>
        </section>
    }
}

/// One rendered token, marked when it lies in the hovered or the
/// selected expression.
fn segment(s: Segment, tree: Option<&Tree>, marks: &Marks) -> Html {
    let (a, b) = (s.raw.start, s.raw.end);
    let within = |span: Option<Span>| span.is_some_and(|(x, y)| x <= a && b <= y && a < y);
    let class = classes!(
        xetal_view::css(s.class),
        within(marks.hovered).then_some("ex-hover"),
        within(marks.selected).then_some("ex-sel"),
    );
    let Some(node) = tree.and_then(|t| innermost(t, a)) else {
        return html! { <span {class}>{ s.text }</span> };
    };
    let span = (node.start, node.end);
    let onmouseover = marks.hover.reform(move |_: MouseEvent| Some(span));
    let onclick = marks.select.reform(move |_: MouseEvent| span);
    html! { <span {class} {onmouseover} {onclick}>{ s.text }</span> }
}

/// A piece of source, rendered (decorated and colored), on one line.
pub(crate) fn code(text: &str) -> Html {
    let spans = xetal_view::view(text).into_iter().map(|s| {
        let class = classes!(xetal_view::css(s.class));
        html! { <span {class}>{ s.text.replace('\n', " ") }</span> }
    });
    html! { <code>{ for spans }</code> }
}
