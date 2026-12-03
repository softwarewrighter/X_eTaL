//! Each value form of XN6 read, with the type `xetal type` gives it.

use xetal_xtln::{Data, read};

/// The one entry of `src`, and its type as text.
fn one(src: &str) -> (Data, String) {
    let doc = read(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let v = doc.entries[0].value.clone();
    let ty = v.ty().to_string();
    (v, ty)
}

fn ty(src: &str) -> String {
    one(src).1
}

#[test]
fn scalars() {
    assert_eq!(ty("x := 3"), "Int");
    assert_eq!(ty("x := -2.5"), "Float");
    assert_eq!(ty("x := 1e-9"), "Float");
    assert_eq!(ty("x := 1 = 1"), "Bool");
    assert_eq!(ty("x := 1 = 0"), "Bool");
    assert_eq!(ty("x := f_irst \"c\""), "Char");
}

#[test]
fn vectors() {
    assert_eq!(ty("x := 1 2 3"), "Int");
    assert_eq!(ty("x := 1 2.5"), "Float");
    assert_eq!(ty("x := 1 0 1 = 1"), "Bool");
    assert_eq!(ty("x := \"ab\""), "Char");
    assert_eq!(ty("x := \"a\" \"b\""), "Box Char");
    assert_eq!(ty("x := \"\""), "Char");
    assert_eq!(ty("x := 1 r_eshape 7"), "Int");
    assert_eq!(ty("x := 1 r_eshape e_nclose \"a\""), "Box Char");
}

#[test]
fn empties_keep_their_type() {
    assert_eq!(ty("x := 0 r_eshape 0"), "Int");
    assert_eq!(ty("x := 0 r_eshape 0.0"), "Float");
    assert_eq!(ty("x := 0 r_eshape e_nclose \"\""), "Box Char");
    assert_eq!(ty("x := 0 r_eshape 1 = 1"), "Bool");
}

#[test]
fn shaped_and_boxed() {
    assert_eq!(ty("x := 2 3 r_eshape 1 2 3 4 5 6"), "Int");
    assert_eq!(
        ty("x := (e_nclose 1 2 3) c_at (e_nclose 4 5) c_at e_nclose 0 r_eshape 0"),
        "Box Int"
    );
    assert_eq!(
        ty("x := (e_nclose \"a\" \"b\") c_at e_nclose 1 r_eshape e_nclose \"c\""),
        "Box (Box Char)"
    );
    assert_eq!(ty("x := e_nclose 1 2"), "Box Int");
}

#[test]
fn tuples_across_lines() {
    let src = "db := (\n  (\"host\", \"x\"),\n  (\"port\", 5432)\n)\n";
    assert_eq!(ty(src), "((Char, Char), (Char, Int))");
    assert_eq!(ty("p := (1, \"ab\", 2.5)"), "(Int, Char, Float)");
}

#[test]
fn doc_lines_and_the_file_block() {
    let src = "## The settings.\n\n## The title.\n## table\ntitle := \"X\"\nn := 1; m := 2\n";
    let doc = read(src).expect("reads");
    assert_eq!(doc.doc, ["The settings."]);
    assert_eq!(doc.entries[0].doc, ["The title.", "table"]);
    assert_eq!(doc.entries.len(), 3);
    assert!(doc.entries[1].doc.is_empty());
}
