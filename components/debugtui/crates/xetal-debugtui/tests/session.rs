//! The terminal debugger driven by keys, read from its screen: a
//! breakpoint set and hit, a watch typed and one dropped with Escape,
//! a step back, the expanded tab only where there is an expansion, keys
//! after q not pressed, a file that cannot load.

use xetal_debugtui::{Session, screen};

const DOUBLE: &str =
    "u:d_ouble := { x ->\n  y := x * 2\n  y\n}\na := 1 + 2\nb := u:d_ouble a\na + b\n";

/// The screen after `keys`, for `src` written to a file of this test's own.
fn after(test: &str, src: &str, keys: &str) -> String {
    let path =
        std::env::temp_dir().join(format!("xetal-debugtui-{}-{test}.xtl", std::process::id()));
    std::fs::write(&path, src).unwrap();
    let session = Session::open(path.to_str().unwrap(), 0, Vec::new()).expect("opens");
    let shown = screen(session, &xetal_keys::keys(keys).unwrap(), (110, 24)).join("\n");
    std::fs::remove_file(&path).unwrap();
    shown
}

#[test]
fn a_breakpoint_set_on_the_cursor_line_is_hit_by_continue() {
    let shown = after("break", DOUBLE, "<Down><Down><F9><F5>");
    assert!(shown.contains("breakpoint at line 7"), "{shown}");
    assert!(
        shown.contains("*>   7"),
        "the margin marks it and the stop: {shown}"
    );
}

#[test]
fn a_watch_is_typed_and_escape_drops_one() {
    let shown = after("watch", DOUBLE, "nwa * 100<Enter>wnope<Esc>");
    assert!(shown.contains("a * 100 = 300"), "{shown}");
    assert!(!shown.contains("nope"), "{shown}");
}

#[test]
fn shift_f5_steps_back() {
    let shown = after("back", DOUBLE, "nn<S-F5>");
    assert!(shown.contains("stepped at line 6"), "{shown}");
}

#[test]
fn no_expanded_tab_without_macro_calls() {
    let shown = after("tabs", DOUBLE, "<Tab><Tab>");
    assert!(
        shown.contains("(as written)"),
        "two tabs only, back to the first: {shown}"
    );
}

#[test]
fn keys_after_q_are_not_pressed() {
    let shown = after("quit", DOUBLE, "qnn");
    assert!(shown.contains("stopped before"), "{shown}");
}

#[test]
fn a_file_that_does_not_load_is_an_error() {
    let missing = Session::open("/no/such/file.xtl", 0, Vec::new());
    assert!(missing.err().is_some_and(|e| e.contains("cannot read")));
}
