//! The expression explorer's tree (Saga 45, step explore-tree): each
//! statement of a program as a tree, an application's function above
//! its arguments and a train drawn by its shape (fork, hook, atop),
//! every node with the value it had in one run within a step budget
//! (`xetal-explore`) and its static type; laid out as text for a
//! terminal and as an SVG; and the node at a place in the text, which
//! the live demo's Explore mode and `xetal explore` point at.

mod build;
mod find;
mod funs;
mod model;
mod svg;
mod text;

pub use find::{at_span, innermost, nodes};
pub use model::{BUDGET, Kept, Shape, Tree, TreeNode};
pub use svg::svg;
pub use text::text;

/// Explore `src` (named `name`) within `budget` steps, and its tree: a
/// program that does not parse has no tree, only the run's error.
pub fn tree(name: &str, src: &str, budget: usize) -> Tree {
    let run = xetal_explore::explore(name, src, budget);
    let roots = match xetal_syntax::parse(src) {
        Ok(program) => {
            let cx = build::Cx {
                src,
                nodes: &run.nodes,
            };
            build::statements(&program.stmts, cx)
        }
        Err(_) => Vec::new(),
    };
    Tree { roots, run }
}
