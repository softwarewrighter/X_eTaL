//! The likeliest candidate first (docs/completion-design.md 2.4), so
//! Tab takes it: an exact prefix before an underline-free match, then
//! the names used most, then the nearest definition, then by kind
//! (the text's and the session's names, imported exports, built-ins,
//! system macros), then the shorter, then by label. And the situations
//! of 2.1 step 1 adds: the session's names, an alias, `l:` and `h:`.

use xetal_complete::{Completion, Context, Kind, complete};

fn library(name: &str) -> Option<String> {
    xetal_libs::standard(name).map(String::from)
}

/// The completion at `|` in `text`, after `session`, with `history`.
fn at(text: &str, session: &str, history: &[String]) -> Completion {
    let cursor = text.find('|').expect("a cursor");
    let text = text.replacen('|', "", 1);
    let ctx = Context {
        files: &[],
        library: &library,
        session,
        history,
        index: None,
        buffers: &[],
    };
    complete(&text, cursor, &ctx).expect("candidates")
}

fn first(text: &str) -> Vec<String> {
    labels(&at(text, "", &[])).into_iter().take(3).collect()
}

fn labels(c: &Completion) -> Vec<String> {
    c.candidates.iter().map(|k| k.label.clone()).collect()
}

#[test]
fn an_exact_prefix_comes_before_the_letters_alone() {
    // `rax` matches `r_a` by its letters, the built-ins by their prefix.
    let found = labels(&at("rax := 1\nr_a|", "", &[]));
    assert_eq!(found[..2], ["r_ank", "r_ange"]);
    assert!(found.contains(&"rax".to_string()), "{found:?}");
}

#[test]
fn the_shorter_comes_first_among_equals() {
    assert_eq!(first("r_a|")[..2], ["r_ank", "r_ange"]);
}

#[test]
fn a_name_used_more_comes_first() {
    assert_eq!(first("x := r_ange 3\nr_a|")[0], "r_ange");
    let history = ["r_ange 5".to_string(), "r_ange 6".to_string()];
    assert_eq!(labels(&at("r_a|", "", &history))[0], "r_ange");
    assert_eq!(labels(&at("r_a|", "y := r_ange 2", &[]))[0], "r_ange");
}

#[test]
fn a_definition_above_the_cursor_comes_before_one_below() {
    let text = "u:a_bd := 1\nu:a|\nu:a_bc := 2";
    assert_eq!(first(text)[..2], ["u:a_bd", "u:a_bc"]);
    let text = "u:a_bc := 1\nu:a_bd := 2\nu:a|";
    assert_eq!(
        first(text)[..2],
        ["u:a_bd", "u:a_bc"],
        "the nearer above first"
    );
}

#[test]
fn the_texts_own_names_come_before_the_built_ins() {
    let c = at("rotation := 1\nr|", "", &[]);
    assert_eq!(labels(&c)[0], "rotation");
    assert_eq!(c.candidates[0].kind, Kind::Local);
    let range = c.candidates.iter().find(|k| k.label == "r_ange").unwrap();
    assert_eq!(range.kind, Kind::Builtin);
}

#[test]
fn the_sessions_names_are_offered() {
    let c = at("u:s|", "u:s_quare := { _r * _r }\n", &[]);
    let square = c
        .candidates
        .iter()
        .find(|k| k.label == "u:s_quare")
        .unwrap();
    assert_eq!(square.detail, "defined earlier in the session");
    assert_eq!(square.kind, Kind::Session);
}

#[test]
fn an_import_in_the_session_gives_its_exports() {
    let c = at("st:m|", "\"st:\" u_se< \"Stats\"\n", &[]);
    assert!(labels(&c).contains(&"st:m_ean".to_string()), "{c:?}");
    assert_eq!(c.candidates[0].kind, Kind::Export);
}

#[test]
fn a_word_that_starts_an_alias_offers_the_alias() {
    let c = at("\"st:\" u_se< \"Stats\"\nst|", "", &[]);
    assert_eq!(labels(&c)[0], "st:");
    assert_eq!(c.candidates[0].kind, Kind::Alias);
    assert_eq!(c.candidates[0].detail, "Stats");
}

#[test]
fn a_library_file_offers_its_own_prefixes() {
    let found = labels(&at("l:f_oo := 1\nh:g_oo := 2\nl|", "", &[]));
    assert!(found.contains(&"l:".to_string()), "{found:?}");
    let found = labels(&at("l:f_oo := 1\nh|", "", &[]));
    assert!(found.contains(&"h:".to_string()), "{found:?}");
    let found = labels(&at("x := 1\nl|", "", &[]));
    assert!(
        !found.contains(&"l:".to_string()),
        "a program is no library"
    );
}
