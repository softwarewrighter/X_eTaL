//! The array viewer on the page: the last watch (or the first array
//! among the variables) as a grid, slices or a block of cubes, drawn
//! by xetal-arrayview as SVG and shown as an image (nothing in it
//! runs), colored by magnitude when asked.

use xetal_arrayview::{Kind, View};
use xetal_debugtui::Session;
use yew::prelude::*;

use crate::act::Act;

/// The view's buttons and its drawing, when it is open.
pub(crate) fn viewer(s: &Session, act: &Callback<Act>, heat: &UseStateHandle<bool>) -> Html {
    let pick = |label: &str, kind: Option<Kind>| {
        let class = classes!("dbg-tab", (s.viewer == kind).then_some("current"));
        html! { <button {class} onclick={act.reform(move |_: MouseEvent| Act::View(kind))}>{ label }</button> }
    };
    let h = heat.clone();
    let toggle = Callback::from(move |_: Event| h.set(!*h));
    let drawn = s.viewer.map(|kind| {
        let view = View {
            kind,
            heat: **heat,
            ..View::default()
        };
        match s.dbg.visualize(s.shown.target.unwrap_or(0), &view) {
            Ok(v) => {
                let url = format!(
                    "data:image/svg+xml;charset=utf-8,{}",
                    js_sys::encode_uri_component(&v.svg)
                );
                html! { <img class="dbg-view" src={url} alt={v.text}/> }
            }
            Err(e) => html! { <pre>{ e }</pre> },
        }
    });
    html! {
        <div class="dbg-viewer">
            <h2>{ "Viewer" }</h2>
            <div class="dbg-tabs">
                { pick("Off", None) }{ pick("Grid", Some(Kind::Grid)) }{ pick("Slices", Some(Kind::Slices)) }{ pick("Cubes", Some(Kind::Cubes)) }
                <label><input type="checkbox" checked={**heat} onchange={toggle}/>{ " colors by magnitude" }</label>
            </div>
            { drawn.unwrap_or_default() }
        </div>
    }
}
