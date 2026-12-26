//! The library index (docs/completion-design.md 2.3): the search path in
//! `u_se<` order, each library's exports, doc lines and recommended
//! alias, refreshed when a file changes, and a bad file kept as failed.

use std::path::PathBuf;

use xetal_complete_index::Index;

/// A fresh directory of its own for `test`, under the target directory.
fn dir(test: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xetal-index-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const SHAPES: &str = "## Shapes: areas. Import it: \"sh:\" u_se< \"Shapes\".\n\n## The area of a square.\nl:s_quare := { _r * _r }\nh:p_rivate := 1\nl:c_ircle := { 3.14 * _r * _r }\n";

#[test]
fn a_library_gives_its_exports_doc_lines_and_alias() {
    let d = dir("exports");
    std::fs::write(d.join("Shapes.xtl"), SHAPES).unwrap();
    std::fs::write(d.join("NoHeader.xtl"), "l:f_ := 1\n").unwrap();
    let index = Index::build(&[d]);
    let shapes = index.get("Shapes").unwrap();
    assert_eq!(shapes.alias, "sh");
    let names: Vec<&str> = shapes.exports.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["s_quare", "c_ircle"]);
    assert_eq!(
        shapes.exports[0].doc.as_deref(),
        Some("The area of a square.")
    );
    assert_eq!(index.get("NoHeader").unwrap().alias, "nh", "its initials");
    assert_eq!(index.get("Stats").unwrap().place, "standard");
    assert_eq!(index.get("Stats").unwrap().alias, "s");
}

#[test]
fn an_earlier_directory_hides_a_later_one_and_the_standard() {
    let (a, b) = (dir("first"), dir("second"));
    std::fs::write(a.join("Stats.xtl"), "l:m_ine := 1\n").unwrap();
    std::fs::write(b.join("Stats.xtl"), "l:t_heirs := 1\n").unwrap();
    let index = Index::build(&[a.clone(), b]);
    let stats: Vec<_> = index
        .entries()
        .iter()
        .filter(|e| e.name == "Stats")
        .collect();
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].place, a.display().to_string());
    assert_eq!(stats[0].exports[0].name, "m_ine");
}

#[test]
fn a_changed_file_is_read_again() {
    let d = dir("refresh");
    std::fs::write(d.join("Shapes.xtl"), "l:a_ := 1\n").unwrap();
    let mut index = Index::build(std::slice::from_ref(&d));
    std::fs::write(d.join("Shapes.xtl"), "l:a_ := 1\nl:b_ := 2\n").unwrap();
    std::fs::write(d.join("Added.xtl"), "l:c_ := 3\n").unwrap();
    index.refresh();
    assert_eq!(index.get("Shapes").unwrap().exports.len(), 2);
    assert!(index.get("Added").is_some());
}

#[test]
fn a_file_that_cannot_be_read_is_kept_as_failed() {
    let d = dir("failed");
    std::fs::write(d.join("Bad.xtl"), [0xff, 0xfe, 0x00]).unwrap();
    let index = Index::build(&[d]);
    let bad = index.get("Bad").unwrap();
    assert!(bad.failed && bad.exports.is_empty());
}
