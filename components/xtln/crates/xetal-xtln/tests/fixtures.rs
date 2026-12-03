//! The hand-written files of demos/xtln/cases: the settings read with
//! their types, the hostile file refused on its line.

use xetal_xtln::read;

fn case(name: &str) -> String {
    let path = format!(
        "{}/../../../../demos/xtln/cases/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn settings() {
    let doc = read(&case("settings.xtln")).expect("reads");
    let types: Vec<String> = doc
        .entries
        .iter()
        .map(|e| format!("{} : {}", e.name, e.value.ty()))
        .collect();
    assert_eq!(
        types,
        [
            "title : Char",
            "version : Int",
            "languages : Box Char",
            "grid : Int",
            "ready : Bool",
            "initial : Char",
            "db : ((Char, Char), (Char, Int), (Char, Bool))",
            "idiom : ((Char, Box Char), (Char, Int), (Char, Box Char))",
            "greeting : ((Char, Box Char), (Char, Box Char))",
            "ragged : Box Int",
        ]
    );
    assert_eq!(doc.doc, ["The finder's settings and its idioms."]);
    assert_eq!(
        doc.entries[7].doc,
        [
            "One row per idiom: each field a column of one length.",
            "table"
        ]
    );
}

#[test]
fn hostile() {
    let src = case("hostile.xtln");
    let err = read(&src).expect_err("refused");
    assert_eq!(err.line(&src), 4);
    assert!(err.message.contains("[]N_PUT"), "{}", err.message);
}
