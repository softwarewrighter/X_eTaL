//! Which view, and the view drawn as text and as SVG.

use crate::{Cells, Window, cubes, grid, grid_svg, slices};

/// What to show: a matrix through a window; a rank-3 array's slices
/// along an axis; or its block of cubes with one slice highlighted.
/// `fixed` gives an index for each leading axis beyond the view's rank
/// (a rank-5 array seen as slices fixes its first two axes).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    pub kind: Kind,
    pub window: Window,
    pub axis: usize,
    pub highlight: usize,
    pub heat: bool,
    pub fixed: Vec<usize>,
}

/// The view's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Grid,
    Slices,
    Cubes,
}

/// A view drawn: the text, and the SVG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visual {
    pub text: String,
    pub svg: String,
}

/// `cells` drawn as `view` says, or why it cannot be (the slices and
/// cubes want three axes once the fixed ones are taken).
pub fn render(cells: &Cells, view: &View) -> Result<Visual, String> {
    let want = match view.kind {
        Kind::Grid => 2,
        _ => 3,
    };
    let mut c = cells.clone();
    for &index in &view.fixed {
        if c.shape.len() <= want {
            break;
        }
        c = c
            .fix(0, index)
            .ok_or_else(|| format!("index {index} is outside axis 0 of {:?}", c.shape))?;
    }
    let three = || {
        format!(
            "the {:?} view wants 3 axes, the value has {}",
            view.kind,
            c.shape.len()
        )
    };
    match view.kind {
        Kind::Grid => Ok(Visual {
            text: grid(&c, view.window),
            svg: grid_svg(&c, view.window, view.heat),
        }),
        Kind::Slices | Kind::Cubes => Ok(Visual {
            text: slices(&c, view.axis, view.window).ok_or_else(three)?,
            svg: cubes(&c, view.axis, view.highlight, view.heat).ok_or_else(three)?,
        }),
    }
}
