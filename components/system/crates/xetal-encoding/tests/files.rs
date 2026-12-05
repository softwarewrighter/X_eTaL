//! The file built-ins on runtime values, through the store in use
//! (here one in memory): a text written and read back, a missing file
//! an `io` error.

use std::sync::Arc;

use xetal_base::Span;
use xetal_encoding::call;
use xetal_value::{Value, text};

fn run(name: &str, args: &[Value<'static>]) -> Result<String, String> {
    match call(name, args, Span::new(0, 1)) {
        Some(Ok(v)) => Ok(v.to_string()),
        Some(Err(d)) => Err(d.code),
        None => Err("not a file built-in".into()),
    }
}

#[test]
fn files_round_trip_through_the_store_in_use() {
    xetal_store::install(Arc::new(xetal_store::Memory::default()));
    let path = text("work/t.txt");
    assert_eq!(run("[]N_PUT", &[text("abc"), path.clone()]).unwrap(), "3");
    assert_eq!(run("[]N_GET", &[path]).unwrap(), "abc");
    assert_eq!(run("[]N_GET", &[text("missing.txt")]).unwrap_err(), "io");
}
