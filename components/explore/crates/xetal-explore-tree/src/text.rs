//! The tree as text for a terminal: an outline, each node's label as
//! drawn, then its value and its static type in aligned columns.

use crate::model::{Shape, Tree, TreeNode};

/// One row: the outline's prefix and label, the value, the type.
type Row = (String, String, String);

/// The whole tree as text: every statement's outline, then how the
/// run ended when it did not finish.
pub fn text(tree: &Tree) -> String {
    let mut rows = Vec::new();
    for root in &tree.roots {
        outline(root, ("", ""), &mut rows);
    }
    let width = |i: usize| rows.iter().map(|r| columns(r, i)).max().unwrap_or(0);
    let (w0, w1) = (width(0), width(1));
    let mut out = String::new();
    for (label, value, ty) in &rows {
        let line = format!(
            "{}{}  {}{}  {ty}",
            label,
            pad(label, w0),
            value,
            pad(value, w1)
        );
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.push_str(&ending(tree));
    out
}

/// `node` and its children, `lead` before its own label and `rest`
/// before its children's.
fn outline(node: &TreeNode, (lead, rest): (&str, &str), rows: &mut Vec<Row>) {
    let mut value = node.value.clone().unwrap_or_default();
    if node.runs > 1 {
        value.push_str(&format!(" ({} runs)", node.runs));
    }
    let ty = node.static_type.clone().unwrap_or_default();
    rows.push((format!("{lead}{}", labeled(node)), value, ty));
    let last = node.children.len().saturating_sub(1);
    for (i, child) in node.children.iter().enumerate() {
        let (stem, more) = if i == last {
            ("└─ ", "   ")
        } else {
            ("├─ ", "│  ")
        };
        outline(
            child,
            (&format!("{rest}{stem}"), &format!("{rest}{more}")),
            rows,
        );
    }
}

/// The label as drawn, a train's node named by its shape.
pub(crate) fn labeled(node: &TreeNode) -> String {
    match node.shape {
        Shape::Fork => format!("{} (fork)", node.drawn),
        Shape::Hook => format!("{} (hook)", node.drawn),
        Shape::Atop => format!("{} (atop)", node.drawn),
        _ => node.drawn.clone(),
    }
}

/// How the run ended, when it did not end well.
fn ending(tree: &Tree) -> String {
    match (&tree.run.error, tree.run.complete) {
        (Some(e), _) => format!("error: {}: {}\n", e.code, e.message),
        (None, false) => format!("stopped after {} steps\n", tree.run.steps),
        (None, true) => String::new(),
    }
}

/// Column `i` of a row, in the cells it takes on a terminal.
fn columns(row: &Row, i: usize) -> usize {
    cells([&row.0, &row.1][i])
}

/// The cells `s` takes: a combining mark (an underline) takes none.
pub(crate) fn cells(s: &str) -> usize {
    s.chars()
        .filter(|c| !matches!(*c as u32, 0x300..=0x36f | 0x20d0..=0x20ff))
        .count()
}

fn pad(s: &str, width: usize) -> String {
    " ".repeat(width.saturating_sub(cells(s)))
}
