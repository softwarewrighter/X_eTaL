//! The live demo's engine: what the browser app asks of the language.
//! A program's libraries come from the store the host installed (the
//! browser's local storage), then the standard libraries built in, and
//! its files (`[]N_GET`, `[]N_PUT`) are in that store too. Everything
//! here also runs natively, so it is tested without a browser.

mod cells;
mod engine;
mod interactive;
mod lines;
mod notebook;
mod page;

pub use engine::{Run, check, run, run_to};
pub use interactive::{Interactive, Step};
pub use lines::Lines;
pub use notebook::{notebook_to, statements};
pub use page::{Trace, add_library, decorated, expanded, lint, trace};
pub use xetal_bindings::Binding;
pub use xetal_grid::set_boxed;
pub use xetal_program::is_library;
pub use xetal_report::{Kind, Line, Report};
pub use xetal_store::{Memory, install};
pub use xetal_trace::TraceStep;
pub use xetal_view::{Class, Segment, rainbow_class, view as decorate};
