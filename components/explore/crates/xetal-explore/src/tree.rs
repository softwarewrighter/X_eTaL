//! The nodes of a program written in its own file: Core's tree, each
//! node's span mapped back to the written text (through a macro call's
//! expansion to the call), library code left out.

use std::collections::HashMap;

use xetal_base::{NodeId, Span};

/// Each node's static type, by id (`xetal_types::node_types`).
type Types = HashMap<NodeId, String>;
use xetal_core::{Expr, Item, Program};
use xetal_sources::Sources;

use crate::Node;

/// The program's nodes in file `name`, and each one's index by id.
pub(crate) fn nodes(
    program: &Program,
    (sources, types): (&Sources, &Types),
    name: &str,
) -> (Vec<Node>, HashMap<NodeId, usize>) {
    let mut out = (Vec::new(), HashMap::new());
    let Some(file) = (0..)
        .take_while(|&i| !sources.name(i).is_empty())
        .find(|&i| sources.name(i) == name)
    else {
        return out;
    };
    for item in &program.items {
        let (Item::Def { value, .. }
        | Item::Let { value, .. }
        | Item::Set { value, .. }
        | Item::Eval(value)) = item;
        walk(value, None, (sources, file, types), &mut out);
    }
    out
}

/// Add `e` (if written in `file`) and its children, under `parent`.
fn walk(
    e: &Expr,
    parent: Option<usize>,
    at: (&Sources, usize, &Types),
    out: &mut (Vec<Node>, HashMap<NodeId, usize>),
) {
    let here = written(e.span, (at.0, at.1)).map(|(start, end, text)| {
        out.0.push(Node {
            text,
            start,
            end,
            parent,
            runs: 0,
            value: None,
            type_name: None,
            shape: None,
            static_type: at.2.get(&e.id).cloned(),
        });
        out.1.insert(e.id, out.0.len() - 1);
        out.0.len() - 1
    });
    for child in e.children() {
        walk(child, here.or(parent), at, out);
    }
}

/// Where `span` is written in `file`, and its text: none when it is in
/// another file (a library) or covers no text.
fn written(span: Span, (sources, file): (&Sources, usize)) -> Option<(usize, usize, String)> {
    if span.end <= span.start {
        return None;
    }
    let (from, to) = (sources.locate(span.start), sources.locate(span.end - 1));
    let text = sources.written_text(file);
    let (start, end) = (from.offset, to.to.min(text.len()));
    let inside = from.index == file && to.index == file && start < end;
    inside
        .then(|| text.get(start..end).map(|t| (start, end, t.to_string())))
        .flatten()
}
