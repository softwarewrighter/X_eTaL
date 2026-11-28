//! The debugger's array viewer (Saga 43, docs/debugger-plan.md section
//! 6), knowing nothing of values or hosts: an array as its shape and
//! its items as text (with their numbers, for colors), shown as a 2D
//! grid through a window that pans and pages over a large array, a
//! rank-3 array as slices along a chosen axis side by side, or as a
//! block of cubes with one slice highlighted; higher ranks by fixing
//! leading axes. Each view is text (the terminal) and SVG (the page,
//! the DAP clients), with colors by magnitude as an option.

mod cells;
mod heat;
mod svg;
mod text;
mod view;

pub use cells::{Cells, Window};
pub use heat::color;
pub use svg::{cubes, grid_svg};
pub use text::{grid, slices};
pub use view::{Kind, View, Visual, render};
