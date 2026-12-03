//! What the reader refuses (XN3, XN6, XN14), each with its place.

use xetal_xtln::{Limits, read, read_with};

fn refused(src: &str) -> String {
    match read(src) {
        Ok(d) => panic!("{src:?} was read: {d:?}"),
        Err(e) => format!("line {}: {}", e.line(src), e.message),
    }
}

#[test]
fn code_is_not_data() {
    let hostile = [
        "x := \"/tmp/owned\" []N_PUT \"x\"",
        "f := { x -> x }",
        "x := 1 + 2",
        "x := s_um 1 2 3",
        "\"m:\" u_se< \"Lib\"",
        "x := y",
        "x := 'r_ev",
        "x := (1, 2) c_at 3",
        "x := 3 r_ev 1 2 3",
    ];
    for src in hostile {
        assert!(refused(src).starts_with("line 1"), "{src}");
    }
    assert!(refused("t := 1\nx := []N_GET \"f\"").contains("is not part of a value form"));
    assert_eq!(
        refused("t := 1\nx := []N_GET \"f\"").split(':').next(),
        Some("line 2")
    );
}

#[test]
fn forms_that_mean_something_else_in_xtl() {
    // e_nclose without parentheses before c_at would enclose the rest.
    refused("x := (e_nclose 1) c_at e_nclose 2 c_at e_nclose 3");
    refused("x := 2 r_eshape 1 2 3");
    refused("x := 3 r_eshape 1");
    refused("x := -1 r_eshape 1");
    refused("x := 1 2 = 1 2");
    refused("x := (e_nclose 1) c_at e_nclose \"a\"");
    refused("x := e_nclose (1, 2)");
}

#[test]
fn entries_are_names_bound_once() {
    refused("1 + 2");
    refused("x! := 1");
    refused("x := 1\nx := 2");
    refused("x :=");
    refused("x := 1 2 )");
    refused("x := (1, 2");
}

#[test]
fn limits() {
    let small = Limits {
        bytes: 100,
        depth: 4,
        items: 10,
        string: 5,
    };
    assert!(read_with("x := (((1, 2), 3), 4)", &small).is_ok());
    assert!(read_with("x := ((((1, 2), 3), 4), 5)", &small).is_err());
    assert!(read_with("x := 1 2 3 4 5 6 7 8 9 10 11", &small).is_err());
    assert!(read_with("x := 1000000 1000000 r_eshape 0", &small).is_err());
    assert!(read_with("x := \"abcdef\"", &small).is_err());
    assert!(read_with(&format!("x := \"{}\"", "a".repeat(200)), &small).is_err());
    // The default limits refuse a shape too large to allocate before
    // reading its items.
    refused("x := 4000000000 4000000000 r_eshape 0");
    refused("x := 99999999999 r_eshape 1");
}

#[test]
fn control_characters() {
    refused("x := \"a\u{1b}[31m\"");
    refused("x := 1\u{0}");
    refused("x := \"a\u{85}b\"");
}

#[test]
fn direction_changing_characters() {
    // Text that would display other than it is: a right-to-left
    // override, an isolate, a mark, in a string or a comment.
    refused("x := \"a\u{202E}b\"");
    refused("## a\u{2067}b\n\nx := 1");
    refused("x := \"\u{200F}\"");
    assert!(xetal_xtln::read("x := \"caf\u{e9}\"").is_ok());
}
