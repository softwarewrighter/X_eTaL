//! The source drawn line by line from the view model, colored by token
//! class as the editor's panes are (the page's `.c-*` classes, and the
//! brackets' rainbow): as written, or rendered (decorated).

use xetal_view::Segment;
use yew::prelude::*;

/// Each line of `text`, as rendered or as written.
pub(crate) fn lines(text: &str, rendered: bool) -> Vec<Html> {
    let segments = xetal_view::view(text);
    let mut lines = xetal_view::lines(&segments);
    if text.ends_with('\n') && lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    lines
        .iter()
        .map(|line| {
            let spans = line.iter().map(|s| span(text, s, rendered));
            html! { <>{ for spans }</> }
        })
        .collect()
}

/// One token, in its class's color.
fn span(text: &str, s: &Segment, rendered: bool) -> Html {
    let shown = match rendered {
        true => s.text.clone(),
        false => text.get(s.raw.start..s.raw.end).unwrap_or("").to_string(),
    };
    let class = classes!(xetal_view::css(s.class), xetal_view::rainbow_class(s));
    html! { <span {class}>{ shown }</span> }
}
