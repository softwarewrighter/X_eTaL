//! Libraries on the search path that the text does not import
//! (docs/completion-design.md 2.1, 2.2, tier T2): their exports
//! offered as `alias:name` with the `u_se<` line as a further edit,
//! never first while anything else is offered; an alias nothing
//! imports; the `u_se<` string from the whole path.

use std::path::PathBuf;

use xetal_complete::{Completion, Context, Kind, complete};
use xetal_complete_index::Index;

fn library(name: &str) -> Option<String> {
    xetal_libs::standard(name).map(String::from)
}

/// The path of test `name`: a directory of its own with `Shapes`
/// (alias `sh`).
fn index(name: &str) -> Index {
    let d = std::env::temp_dir().join(format!("xetal-path-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let shapes = "## Shapes. Import it: \"sh:\" u_se< \"Shapes\".\n\n## A square.\nl:s_quare := { _r * _r }\n";
    std::fs::write(d.join("Shapes.xtl"), shapes).unwrap();
    Index::build(&[PathBuf::from(&d)])
}

fn at(text: &str, index: &Index) -> Option<Completion> {
    let cursor = text.find('|').expect("a cursor");
    let text = text.replacen('|', "", 1);
    let ctx = Context {
        files: &[],
        library: &library,
        session: "",
        history: &[],
        index: Some(index),
        buffers: &[],
    };
    complete(&text, cursor, &ctx)
}

fn labels(c: &Completion) -> Vec<String> {
    c.candidates.iter().map(|k| k.label.clone()).collect()
}

#[test]
fn an_unimported_export_comes_with_its_import() {
    let index = index("an_unimported_export_comes_with_its_import");
    let c = at("x := s_qu|", &index).unwrap();
    let square = c
        .candidates
        .iter()
        .find(|k| k.label == "sh:s_quare")
        .unwrap();
    assert_eq!(square.kind, Kind::Path);
    assert_eq!(square.detail, "Shapes (adds an import): A square.");
    let (text, cursor) = c.apply("x := s_qu", 0);
    assert_eq!(text, "\"sh:\" u_se< \"Shapes\"\nx := sh:s_quare");
    assert_eq!(&text[..cursor], "\"sh:\" u_se< \"Shapes\"\nx := sh:s_quare");
}

#[test]
fn the_import_goes_after_the_others_or_the_header() {
    let index = index("the_import_goes_after_the_others_or_the_header");
    let text = "## A program.\n\n\"c:\" u_se< \"Combinators\"\nx := s_qu|";
    let c = at(text, &index).unwrap();
    let (out, _) = c.apply(&text.replace('|', ""), 0);
    assert_eq!(
        out,
        "## A program.\n\n\"c:\" u_se< \"Combinators\"\n\"sh:\" u_se< \"Shapes\"\nx := sh:s_quare"
    );
    let text = "#!/usr/bin/env xetal\n## A program.\n\nx := s_qu|";
    let (out, _) = at(text, &index).unwrap().apply(&text.replace('|', ""), 0);
    assert_eq!(
        out,
        "#!/usr/bin/env xetal\n## A program.\n\n\"sh:\" u_se< \"Shapes\"\nx := sh:s_quare"
    );
    let text = "## The square of x.\nu:f_ := { s_qu| }";
    let (out, _) = at(text, &index).unwrap().apply(&text.replace('|', ""), 0);
    assert!(
        out.starts_with("\"sh:\" u_se< \"Shapes\"\n## The square"),
        "never inside a doc block: {out}"
    );
}

#[test]
fn an_import_never_comes_first_while_anything_else_is_offered() {
    let index = index("an_import_never_comes_first_while_anything_else_is_offered");
    let c = at("s_q|", &index).unwrap();
    assert_eq!(labels(&c)[0], "s_qrt", "{:?}", labels(&c));
    assert!(labels(&c).contains(&"sh:s_quare".to_string()));
    let c = at("s_quar|", &index).unwrap();
    assert_eq!(labels(&c), ["sh:s_quare"], "the only one, so first");
}

#[test]
fn an_alias_nothing_imports_offers_the_library_that_recommends_it() {
    let index = index("an_alias_nothing_imports_offers_the_library_that_recommends_it");
    let c = at("sh:s|", &index).unwrap();
    assert_eq!(labels(&c), ["sh:s_quare"]);
    assert_eq!(c.candidates[0].edits.len(), 1);
}

#[test]
fn a_taken_alias_gets_a_digit() {
    let index = index("a_taken_alias_gets_a_digit");
    let text = "\"sh:\" u_se< \"Stats\"\nx := s_quar|";
    let c = at(text, &index).unwrap();
    assert_eq!(labels(&c), ["sh2:s_quare"]);
}

#[test]
fn the_use_string_completes_from_the_whole_path() {
    let index = index("the_use_string_completes_from_the_whole_path");
    let c = at("\"x:\" u_se< \"Sh|", &index).unwrap();
    assert_eq!(labels(&c), ["Shapes"]);
    assert!(
        c.candidates[0].detail.starts_with("on the path: "),
        "{:?}",
        c.candidates[0]
    );
}

#[test]
fn a_candidate_without_edits_applies_as_before() {
    let index = index("a_candidate_without_edits_applies_as_before");
    let text = "x := r_ang| 3";
    let c = at(text, &index).unwrap();
    let (out, cursor) = c.apply(&text.replace('|', ""), 0);
    assert_eq!(out, "x := r_ange 3");
    assert_eq!(cursor, "x := r_ange".len());
}
