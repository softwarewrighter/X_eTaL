//! The side: the expression in focus (its value, type and runs), the
//! values as a list or as the tree, and the run's output.

use wasm_bindgen::JsCast;
use web_sys::Element;
use xetal_explore_tree::{Tree, TreeNode, at_span, nodes};
use yew::prelude::*;

use crate::page::{Marks, Span};
use crate::run::Shown;
use crate::source::code;

/// Everything beside the source.
pub(crate) fn side(shown: &Shown, marks: &Marks, as_tree: bool) -> Html {
    html! {
        <aside class="ex-side">
            { focus(shown, marks) }
            if as_tree { { drawn(&shown.tree, marks) } } else { { values(shown, marks) } }
            { output(&shown.tree) }
        </aside>
    }
}

/// The hovered (else the selected) expression: as written, its type,
/// its value and how many times it ran.
fn focus(shown: &Shown, marks: &Marks) -> Html {
    let Some(node) = marks.focus().and_then(|s| at_span(&shown.tree, s)) else {
        return html! { <div class="ex-focus ex-dim">{ "Hover over or select a part of the expression." }</div> };
    };
    let ty = node.static_type.as_ref().map(|t| format!(" : {t}"));
    let value = node
        .value
        .clone()
        .unwrap_or_else(|| "(not evaluated)".into());
    let runs = match node.runs {
        0 => String::new(),
        1 => "evaluated once".into(),
        n => format!("evaluated {n} times; the first value"),
    };
    html! {
        <div class="ex-focus" aria-label="focus">
            <div>{ code(shown.src.get(node.start..node.end).unwrap_or_default()) }<span class="ex-type">{ ty }</span></div>
            <pre class="ex-value">{ value }</pre>
            <div class="ex-dim">{ runs }</div>
        </div>
    }
}

/// Every node, in order, indented by depth: the expression and its value.
fn values(shown: &Shown, marks: &Marks) -> Html {
    let rows = nodes(&shown.tree)
        .into_iter()
        .map(|(depth, n)| row(shown, depth, n, marks));
    let leave = marks.hover.reform(|_: MouseEvent| None);
    html! { <table class="ex-values" aria-label="values" onmouseleave={leave}>{ for rows }</table> }
}

fn row(shown: &Shown, depth: usize, n: &TreeNode, marks: &Marks) -> Html {
    let span = (n.start, n.end);
    let class = classes!(
        "ex-row",
        (marks.hovered == Some(span)).then_some("ex-hover"),
        (marks.selected == Some(span)).then_some("ex-sel"),
    );
    let onclick = marks.select.reform(move |_: MouseEvent| span);
    let onmouseover = marks.hover.reform(move |_: MouseEvent| Some(span));
    let indent = format!("padding-left: {depth}em");
    html! {
        <tr {class} {onclick} {onmouseover}>
            <td class="ex-expr" style={indent}>{ code(shown.src.get(n.start..n.end).unwrap_or_default()) }</td>
            <td class="ex-val">{ n.value.clone().unwrap_or_default() }</td>
        </tr>
    }
}

/// The tree as an SVG: a click on a node selects it, the hovered and
/// selected nodes are marked by a stylesheet naming their spans.
fn drawn(tree: &Tree, marks: &Marks) -> Html {
    let svg = Html::from_html_unchecked(AttrValue::from(xetal_explore_tree::svg(tree)));
    let mark = |s: Option<Span>, color: &str| {
        s.map(|(a, b)| format!(".ex-tree g[data-start=\"{a}\"][data-end=\"{b}\"] text {{ fill: {color}; font-weight: bold; }}"))
            .unwrap_or_default()
    };
    let style = mark(marks.hovered, "#b45309") + &mark(marks.selected, "#dc2626");
    let select = marks.select.clone();
    let onclick = Callback::from(move |e: MouseEvent| {
        if let Some(s) = node_at(&e) {
            select.emit(s)
        }
    });
    let onmouseover = marks.hover.reform(|e: MouseEvent| node_at(&e));
    html! { <div class="ex-tree" aria-label="tree" {onclick} {onmouseover}><style>{ style }</style>{ svg }</div> }
}

/// The span of the tree node an event is on, from its group's data.
fn node_at(e: &MouseEvent) -> Option<Span> {
    let el = e.target()?.dyn_into::<Element>().ok()?;
    let g = el.closest("[data-start]").ok()??;
    let at = |name: &str| g.get_attribute(name)?.parse().ok();
    Some((at("data-start")?, at("data-end")?))
}

/// What the run printed, and whether it stopped at its budget.
fn output(tree: &Tree) -> Html {
    let run = &tree.run;
    let note = (!run.complete && run.error.is_none()).then(|| {
        format!(
            "stopped after {} steps: the values reached so far",
            run.steps
        )
    });
    html! {
        <>
            <h2>{ "Output" }</h2>
            <pre class="ex-output">{ run.output.clone() }</pre>
            <div class="ex-dim">{ note }</div>
        </>
    }
}
