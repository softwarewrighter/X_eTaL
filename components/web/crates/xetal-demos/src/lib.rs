//! What the live demo offers, with no browser in it: the demos built in
//! (`catalog`), what Open lists and reads (`open`), the libraries of
//! your own seeded among your files and kept up to date (`seeded`), and
//! the files the terminal page's shell sees (`files`). The page itself
//! is xetal-web.

mod catalog;
mod files;
mod open;
mod seeded;

pub use catalog::{DEMOS, Demo};
pub use files::{names, read};
pub use open::{choices, open};
pub use seeded::{OWN_LIBRARIES, hash, seed, shipped};
