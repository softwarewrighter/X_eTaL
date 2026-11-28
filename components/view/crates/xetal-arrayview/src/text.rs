//! The views as text, for the terminal debugger and any DAP client:
//! a matrix through its window, right-aligned columns under their
//! indices; a rank-3 array's slices side by side.

use crate::{Cells, Window};

/// The array's matrix through `window`: a line saying which rows and
/// columns of how many are shown, the column indices, then each row
/// after its index.
pub fn grid(c: &Cells, window: Window) -> String {
    let (rows, cols) = c.matrix();
    let (r, k) = window.over(rows, cols);
    let mut out = format!(
        "rows {}..{} of {rows}, columns {}..{} of {cols}\n",
        r.start,
        r.end.saturating_sub(1),
        k.start,
        k.end.saturating_sub(1)
    );
    out.push_str(&table(c, cols, r, k).join("\n"));
    out.push('\n');
    out
}

/// The window's lines: a header of column indices, then the rows.
fn table(
    c: &Cells,
    cols: usize,
    r: std::ops::Range<usize>,
    k: std::ops::Range<usize>,
) -> Vec<String> {
    let item = |i: usize, j: usize| c.items.get(i * cols + j).map_or("", String::as_str);
    let width = |j: usize| {
        r.clone()
            .map(|i| item(i, j).chars().count())
            .max()
            .unwrap_or(0)
            .max(j.to_string().len())
    };
    let label = r.end.saturating_sub(1).to_string().len();
    let cell = |s: &str, w: usize| format!(" {s:>w$}");
    let mut head = " ".repeat(label + 1);
    head.extend(k.clone().map(|j| cell(&j.to_string(), width(j))));
    let mut lines = vec![head.trim_end().to_string()];
    for i in r.clone() {
        let mut line = format!("{i:>label$} ");
        line.extend(k.clone().map(|j| cell(item(i, j), width(j))));
        lines.push(line);
    }
    lines
}

/// A rank-3 array as its slices along `axis`, side by side, each a
/// matrix through `window` under `axis A = k`; none for another rank.
pub fn slices(c: &Cells, axis: usize, window: Window) -> Option<String> {
    (c.shape.len() == 3 && axis < 3).then_some(())?;
    let n = c.shape[axis];
    let blocks: Vec<Vec<String>> = (0..n)
        .filter_map(|k| c.fix(axis, k).map(|s| (k, s)))
        .map(|(k, s)| {
            let (rows, cols) = s.matrix();
            let (r, j) = window.over(rows, cols);
            let mut lines = vec![format!("axis {axis} = {k}")];
            lines.extend(table(&s, cols, r, j));
            lines
        })
        .collect();
    let width = |b: &Vec<String>| b.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let height = blocks.iter().map(Vec::len).max().unwrap_or(0);
    let lines = (0..height).map(|i| {
        let parts = blocks
            .iter()
            .map(|b| format!("{:<w$}", b.get(i).map_or("", String::as_str), w = width(b)));
        parts.collect::<Vec<_>>().join("   ").trim_end().to_string()
    });
    Some(format!(
        "shape {}\n{}\n",
        shape(c),
        lines.collect::<Vec<_>>().join("\n")
    ))
}

fn shape(c: &Cells) -> String {
    c.shape
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}
