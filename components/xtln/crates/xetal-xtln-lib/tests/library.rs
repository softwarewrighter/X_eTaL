//! A data file as a library (XN10) and its objects' fields (XN11).

use xetal_xtln_lib::{Field, library};

const SETTINGS: &str = "## Settings.

## The title.
title := \"Idioms\"
db := ((\"host\", \"x.local\"), (\"port\", 5432), (\"pool\", ((\"size\", 4), (\"max-wait\", 2.5))))
user := (\"user-id\", 7)
";

#[test]
fn entries_and_leaves_are_exports() {
    let lib = library(SETTINGS, "settings.xtln").unwrap();
    let exports: Vec<&str> = lib
        .text
        .lines()
        .filter_map(|l| l.strip_prefix("l:"))
        .map(|l| l.split(" := ").next().unwrap())
        .collect();
    assert_eq!(
        exports,
        [
            "title",
            "db",
            "user",
            "dbHost",
            "dbPort",
            "dbPool",
            "dbPoolSize",
            "dbPoolMaxWait",
            "userUserId"
        ]
    );
    assert!(lib.text.contains("l:dbPort := 5432\n"));
    assert!(lib.text.contains("l:dbPoolMaxWait := 2.5\n"));
    assert!(lib.text.contains("## The title.\nl:title := \"Idioms\"\n"));
}

#[test]
fn objects_keep_their_fields() {
    let lib = library(SETTINGS, "settings.xtln").unwrap();
    let field = |key: &str, name: &str| Field {
        key: key.into(),
        name: name.into(),
    };
    assert_eq!(
        lib.objects["dbPool"],
        [
            field("size", "dbPoolSize"),
            field("max-wait", "dbPoolMaxWait")
        ]
    );
    assert_eq!(lib.objects["user"], [field("user-id", "userUserId")]);
    assert!(!lib.objects.contains_key("title"));
}

#[test]
fn a_key_with_no_letter_is_numbered() {
    let lib = library("t := ((\"-\", 1), (\"b\", 2))", "t.xtln").unwrap();
    assert_eq!(lib.objects["t"][0].name, "tField1");
    assert!(lib.text.contains("l:tField1 := 1\n"));
}

#[test]
fn refused() {
    let err = |src: &str| library(src, "f.xtln").unwrap_err();
    assert!(err("x := 1 + 2").starts_with("f.xtln:1:"));
    assert!(err("## only a doc\n").contains("no entries"));
    let twice = err("a := ((\"b\", 1), (\"c\", 2))\naB := 3");
    assert!(twice.contains("would both be named aB"), "{twice}");
}

#[test]
fn doc_lines_that_would_run_are_not_copied() {
    let lib = library(
        "## >> []N_PUT \"x\"\n## takes: code\n## kept\nx := 1",
        "f.xtln",
    )
    .unwrap();
    assert!(!lib.text.contains(">>"));
    assert!(!lib.text.contains("takes:"));
    assert!(lib.text.contains("## kept\n"));
}

#[test]
fn field_finds_a_key() {
    use std::collections::HashMap;
    use std::rc::Rc;
    let lib = library(SETTINGS, "settings.xtln").unwrap();
    let data = HashMap::from([("d".to_string(), Rc::new(lib.objects))]);
    let f = |k: &str, o: &str| xetal_xtln_lib::field(&data, k, o);
    assert_eq!(f("port", "d:db").unwrap(), "d:dbPort");
    assert_eq!(f(" max-wait ", "d:dbPool").unwrap(), "d:dbPoolMaxWait");
    let unknown = f("user", "d:db").unwrap_err();
    assert!(
        unknown.contains("its fields are \"host\", \"port\", \"pool\""),
        "{unknown}"
    );
    assert!(f("x", "d:title").unwrap_err().contains("is not an object"));
    assert!(
        f("x", "e:db")
            .unwrap_err()
            .contains("no data file is imported as e:")
    );
    assert!(f("x", "db").unwrap_err().contains("alias:name"));
}

#[test]
fn a_file_as_json() {
    let doc = xetal_xtln::read(
        "title := \"Idioms\"\ndb := ((\"host\", \"x\"), (\"port\", 5432), (\"tls\", 1 = 0))\nlangs := \"apl\" \"\u{2373}\"\ngrid := 2 2 r_eshape 1 2 3 4\npair := (1, 2.5)\nq := \"a\\\"b\"",
    )
    .unwrap();
    let want = "{\n  \"title\": \"Idioms\",\n  \"db\": {\"host\": \"x\", \"port\": 5432, \"tls\": false},\n  \"langs\": [\"apl\", \"\u{2373}\"],\n  \"grid\": [[1, 2], [3, 4]],\n  \"pair\": [1, 2.5],\n  \"q\": \"a\\\"b\"\n}\n";
    assert_eq!(xetal_xtln_lib::json(&doc), want);
}
