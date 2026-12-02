//! The tree as an SVG: each statement's tree drawn top down, below the
//! one before it; a node is its label as drawn with its value under
//! it, joined to its children by lines.

use xetal_svg::palette::{INK, LINES};
use xetal_svg::svg::document;

use crate::model::{Shape, Tree, TreeNode};
use crate::text::{cells, labeled};

/// A character is this many pixels wide (monospace, 15 px: 0.6 em).
const CHAR: f64 = 9.0;
/// The space between two nodes side by side, and a level's height.
const GAP: f64 = 24.0;
const LEVEL: f64 = 64.0;

/// The whole tree as one SVG document.
pub fn svg(tree: &Tree) -> String {
    let (mut body, mut top, mut width) = (String::new(), GAP, 0.0f64);
    for root in &tree.roots {
        let w = span(root);
        place(root, (GAP, top), &mut body);
        width = width.max(w + 2.0 * GAP);
        top += depth(root) as f64 * LEVEL + GAP;
    }
    let style = "<style>text{font:15px JuliaMono,\"DejaVu Sans Mono\",monospace}\
                 .v{font-size:12px;fill:#64748b}.f{fill:#1d4ed8}.b{fill:#15803d}</style>\n";
    document(
        width.ceil() as usize,
        top.ceil() as usize,
        &format!("{style}{body}"),
        "",
    )
}

/// The width a node's own label and value take.
fn own(node: &TreeNode) -> f64 {
    let value = node.value.as_deref().unwrap_or("");
    cells(&labeled(node)).max(cells(value)) as f64 * CHAR
}

/// The width the node's whole subtree takes.
fn span(node: &TreeNode) -> f64 {
    let below: f64 = node.children.iter().map(span).sum::<f64>()
        + GAP * node.children.len().saturating_sub(1) as f64;
    own(node).max(below)
}

fn depth(node: &TreeNode) -> usize {
    1 + node.children.iter().map(depth).max().unwrap_or(0)
}

/// Draw `node`'s subtree with its left edge at x and its top at y.
fn place(node: &TreeNode, (x, y): (f64, f64), out: &mut String) {
    let (w, mid) = (span(node), x + span(node) / 2.0);
    let below: f64 = node.children.iter().map(span).sum::<f64>()
        + GAP * node.children.len().saturating_sub(1) as f64;
    let mut cx = x + (w - below) / 2.0;
    for child in &node.children {
        let (cw, cy) = (span(child), y + LEVEL);
        let line = format!(
            "M{mid:.1} {:.1}L{:.1} {:.1}",
            y + 31.0,
            cx + cw / 2.0,
            cy - 2.0
        );
        out.push_str(&format!(
            "<path d=\"{line}\" stroke=\"{LINES}\" fill=\"none\"/>\n"
        ));
        place(child, (cx, cy), out);
        cx += cw + GAP;
    }
    labels(node, (mid, y), out);
}

/// A node's label as drawn, and its value under it, centered on mid,
/// in a group naming the node's span (`data-start`, `data-end`), so a
/// page can tell which node a click is on.
fn labels(node: &TreeNode, (mid, y): (f64, f64), out: &mut String) {
    let class = match node.shape {
        Shape::Value | Shape::Tuple => "",
        Shape::Bind => " class=\"b\"",
        _ => " class=\"f\"",
    };
    let label = escape(&labeled(node));
    let (start, end) = (node.start, node.end);
    out.push_str(&format!(
        "<g class=\"node\" data-start=\"{start}\" data-end=\"{end}\">\n"
    ));
    out.push_str(&format!(
        "<text x=\"{mid:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{INK}\"{class}>{label}</text>\n",
        y + 12.0
    ));
    if let Some(v) = &node.value {
        let v = escape(v);
        let vy = y + 26.0;
        out.push_str(&format!(
            "<text x=\"{mid:.1}\" y=\"{vy:.1}\" text-anchor=\"middle\" class=\"v\">{v}</text>\n"
        ));
    }
    out.push_str("</g>\n");
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
