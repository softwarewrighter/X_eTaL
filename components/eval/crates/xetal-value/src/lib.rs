//! Runtime values: scalars, arrays, closures and built-ins, the
//! persistent environment, printed results, conversions to generic
//! arrays.

mod convert;
mod display;
mod grid;
mod shown;
mod tags;
mod value;

pub use convert::{as_array, as_vector, kind_of, major_cells, range_array, to_value};
pub use display::{picture, printed, settled};
pub use grid::grid;
pub use shown::{nested, shown};
pub use tags::{COLORS, Event, KEYS, KINDS, SCALES, key_named, name as tag_name};
pub use value::{
    Closure, Env, Frame, Me, Outcome, Prim, Slot, Value, bytes, extend, knot, lookup, text,
};
