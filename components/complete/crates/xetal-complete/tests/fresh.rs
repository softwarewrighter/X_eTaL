//! New names and words (docs/completion-design.md 2.5, tier T3): the
//! names the text uses but binds nowhere, offered after `u:` at the
//! start of a line (accepting writes `u:name := `); words from the
//! text, other buffers and the history when nothing else matches. No
//! name is invented.

use xetal_complete::{Completion, Context, Kind, complete};

fn library(name: &str) -> Option<String> {
    xetal_libs::standard(name).map(String::from)
}

fn at(text: &str, buffers: &[String], history: &[String]) -> Option<Completion> {
    let cursor = text.find('|').expect("a cursor");
    let text = text.replacen('|', "", 1);
    let ctx = Context {
        files: &[],
        library: &library,
        session: "",
        history,
        index: None,
        buffers,
    };
    complete(&text, cursor, &ctx)
}

fn labels(c: &Completion) -> Vec<String> {
    c.candidates.iter().map(|k| k.label.clone()).collect()
}

const USES: &str = "u:t_otal := 1\nx := u:s_core 3\ny := u:s_core u:t_otal\nz := u:s_hift 2\n";

#[test]
fn u_at_a_line_start_offers_the_names_used_but_not_bound() {
    let c = at(&format!("{USES}u:|"), &[], &[]).unwrap();
    assert_eq!(
        labels(&c)[..2],
        ["u:s_core", "u:s_hift"],
        "{:?}",
        labels(&c)
    );
    assert!(!labels(&c).contains(&"u:t_otal".to_string()) || c.candidates[0].kind == Kind::Unbound);
    let score = &c.candidates[0];
    assert_eq!(score.kind, Kind::Unbound);
    assert_eq!(score.detail, "used on lines 2, 3");
    assert_eq!(score.insert, "u:s_core := ");
    let (text, cursor) = c.apply(&format!("{USES}u:"), 0);
    assert!(text.ends_with("u:s_core := "));
    assert_eq!(cursor, text.len());
}

#[test]
fn a_bound_name_and_the_word_typed_are_not_offered_as_new() {
    let c = at(&format!("{USES}u:s_c|"), &[], &[]).unwrap();
    assert_eq!(labels(&c), ["u:s_core"]);
    let c = at(&format!("{USES}u:t_|"), &[], &[]);
    assert!(c.is_none_or(|c| c.candidates.iter().all(|k| k.kind != Kind::Unbound)));
}

#[test]
fn inside_a_line_the_new_names_are_not_offered() {
    let c = at(&format!("{USES}w := u:|"), &[], &[]).unwrap();
    assert!(
        c.candidates.iter().all(|k| k.kind != Kind::Unbound),
        "{:?}",
        labels(&c)
    );
}

#[test]
fn a_name_in_a_comment_or_a_string_is_not_a_use() {
    let text = "## call u:h_elper later\nx := \"u:q_uoted\"\nu:|";
    let c = at(text, &[], &[]);
    assert!(c.is_none_or(|c| c.candidates.iter().all(|k| k.kind != Kind::Unbound)));
}

#[test]
fn words_come_when_nothing_else_matches_the_nearest_first() {
    let text = "## the quickest path\n## the quieter path\nx := 1\n## q|";
    let c = at(text, &[], &[]).unwrap();
    assert_eq!(labels(&c), ["quieter", "quickest"]);
    assert_eq!(c.candidates[0].kind, Kind::Word);
    assert_eq!(c.candidates[0].detail, "a word in the text");
}

#[test]
fn words_come_from_other_buffers_and_the_history_after_the_text() {
    let buffers = ["## a quorum".to_string()];
    let history = ["## old quota".to_string(), "## new quotient".to_string()];
    let c = at("## quixotic\n## q|", &buffers, &history).unwrap();
    assert_eq!(labels(&c), ["quixotic", "quorum", "quotient", "quota"]);
    assert_eq!(c.candidates[1].detail, "a word in another buffer");
    assert_eq!(c.candidates[2].detail, "a word in the history");
}

#[test]
fn no_words_while_a_name_matches() {
    let c = at("## r_angle\nx := r_an|", &[], &[]).unwrap();
    assert!(
        c.candidates.iter().all(|k| k.kind != Kind::Word),
        "{:?}",
        labels(&c)
    );
}
