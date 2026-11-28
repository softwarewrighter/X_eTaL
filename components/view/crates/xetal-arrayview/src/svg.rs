//! The views as SVG, for the page and the DAP clients' panels: a
//! matrix through its window as cells with their text (colored by
//! magnitude when asked), and a rank-3 array as a block of cubes, one
//! slice highlighted, the others outlined (after X_eTaL-ML's
//! microscope).

use std::fmt::Write;

use crate::{Cells, Window, color};

const CELL: (usize, usize) = (56, 22);
const CUBE: f64 = 22.0;
/// At most this many cubes along each axis.
const CUBES: usize = 8;

/// The matrix through `window` as cells, column and row indices
/// outside them; `heat` colors each cell by its number.
pub fn grid_svg(c: &Cells, window: Window, heat: bool) -> String {
    let (rows, cols) = c.matrix();
    let (r, k) = window.over(rows, cols);
    let range = c.range().filter(|_| heat);
    let (w, h) = (CELL.0 * (k.len() + 1), CELL.1 * (r.len() + 1));
    let mut s = open(w, h);
    for (x, j) in k.clone().enumerate() {
        label(
            &mut s,
            CELL.0 * (x + 1) + CELL.0 / 2,
            CELL.1 - 6,
            &j.to_string(),
        );
    }
    for (y, i) in r.clone().enumerate() {
        let top = CELL.1 * (y + 1);
        label(&mut s, CELL.0 / 2, top + CELL.1 - 6, &i.to_string());
        for (x, j) in k.clone().enumerate() {
            let at = i * cols + j;
            let fill = range
                .zip(c.numbers.get(at).copied().flatten())
                .map_or("#ffffff".into(), |((lo, hi), v)| color(v, lo, hi));
            let left = CELL.0 * (x + 1);
            let _ = write!(
                s,
                r##"<rect x="{left}" y="{top}" width="{}" height="{}" fill="{fill}" stroke="#999"/>"##,
                CELL.0, CELL.1
            );
            label(
                &mut s,
                left + CELL.0 / 2,
                top + CELL.1 - 6,
                c.items.get(at).map_or("", String::as_str),
            );
        }
    }
    s + "</svg>\n"
}

/// A rank-3 array as a block of cubes along `axis` (at most eight a
/// side), slice `highlight` filled (by magnitude when `heat`), the
/// others outlined; none for another rank.
pub fn cubes(c: &Cells, axis: usize, highlight: usize, heat: bool) -> Option<String> {
    (c.shape.len() == 3 && axis < 3).then_some(())?;
    let n = c.shape[axis].min(CUBES);
    let slices: Vec<Cells> = (0..n).filter_map(|d| c.fix(axis, d)).collect();
    let (rows, cols) = slices.first()?.matrix();
    let (rows, cols) = (rows.min(CUBES), cols.min(CUBES));
    let step = CUBE * 0.5;
    let w = (cols as f64 * CUBE + n as f64 * step + 2.0 * CUBE).ceil() as usize;
    let h = (rows as f64 * CUBE + n as f64 * step + 2.0 * CUBE).ceil() as usize;
    let mut s = open(w, h);
    let range = c.range().filter(|_| heat);
    for d in (0..n).rev() {
        let full = slices[d].matrix().1;
        for i in 0..rows {
            for j in 0..cols {
                let x = CUBE + j as f64 * CUBE + d as f64 * step;
                let y = CUBE + n as f64 * step + i as f64 * CUBE - d as f64 * step;
                let v = slices[d].numbers.get(i * full + j).copied().flatten();
                let fill = match (d == highlight, range.zip(v)) {
                    (true, Some(((lo, hi), v))) => color(v, lo, hi),
                    (true, None) => "#9ecae1".into(),
                    (false, _) => "none".into(),
                };
                cube(&mut s, (x, y), &fill, d == highlight);
            }
        }
    }
    Some(s + "</svg>\n")
}

/// One cube with its front face at `(x, y)`: the front, the top and the
/// right side.
fn cube(s: &mut String, (x, y): (f64, f64), fill: &str, solid: bool) {
    let (e, k) = (CUBE, CUBE * 0.5);
    let stroke = if solid { "#333" } else { "#bbb" };
    let faces = [
        format!("{x},{y} {},{y} {},{} {x},{}", x + e, x + e, y + e, y + e),
        format!(
            "{x},{y} {},{} {},{} {},{y}",
            x + k,
            y - k,
            x + e + k,
            y - k,
            x + e
        ),
        format!(
            "{},{y} {},{} {},{} {},{}",
            x + e,
            x + e + k,
            y - k,
            x + e + k,
            y + e - k,
            x + e,
            y + e
        ),
    ];
    for (n, f) in faces.iter().enumerate() {
        let opacity = if solid { ["1", "0.7", "0.5"][n] } else { "1" };
        let _ = write!(
            s,
            r#"<polygon points="{f}" fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}"/>"#
        );
    }
}

fn open(w: usize, h: usize) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" font-family="monospace" font-size="12">"#
    )
}

fn label(s: &mut String, x: usize, y: usize, text: &str) {
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let _ = write!(
        s,
        r#"<text x="{x}" y="{y}" text-anchor="middle">{text}</text>"#
    );
}
