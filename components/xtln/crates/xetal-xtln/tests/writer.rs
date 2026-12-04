//! The canonical writer's choices: glyphs written as themselves, and a
//! long tuple laid out a part per line (XN5, XN14).

use xetal_xtln::{Data, Document, Entry, form, read, write};

fn entry(src: &str) -> Data {
    read(src).unwrap_or_else(|e| panic!("{src}: {e}")).entries[0]
        .value
        .clone()
}

#[test]
fn glyphs_are_written_as_themselves() {
    let v = entry("x := \"\u{2373}5 \u{2190} \u{e9}\"");
    assert_eq!(form(&v).unwrap(), "\"\u{2373}5 \u{2190} \u{e9}\"");
    assert_eq!(form(&entry("x := \"a\\tb\\n\"")).unwrap(), "\"a\\tb\\n\"");
}

#[test]
fn characters_a_file_may_not_hold_are_refused() {
    for c in ['\u{1b}', '\u{202E}', '\r'] {
        let v = Data::text(&format!("a{c}b"));
        let why = form(&v).unwrap_err().0;
        assert!(why.contains("cannot be written"), "{c:?}: {why}");
    }
}

#[test]
fn a_short_tuple_stays_on_one_line() {
    let v = entry("db := ((\"host\", \"x.local\"), (\"port\", 5432))");
    assert_eq!(
        form(&v).unwrap(),
        "((\"host\", \"x.local\"), (\"port\", 5432))"
    );
}

#[test]
fn a_long_tuple_is_laid_out_a_part_per_line() {
    let src = "source := ((\"sum\", ((\"bqn\", \"+\u{b4}v\"), (\"xetal\", \"'+ r_/ v\"))), (\"reverse\", ((\"bqn\", \"\u{233d}v\"), (\"xetal\", \"r_ev v\"))))";
    let doc = Document {
        doc: Vec::new(),
        entries: vec![Entry {
            name: "source".into(),
            doc: Vec::new(),
            value: entry(src),
        }],
    };
    let text = write(&doc).unwrap();
    let want = "source := (
  (\"sum\", ((\"bqn\", \"+\u{b4}v\"), (\"xetal\", \"'+ r_/ v\"))),
  (\"reverse\", ((\"bqn\", \"\u{233d}v\"), (\"xetal\", \"r_ev v\")))
)
";
    assert_eq!(text, want);
    assert_eq!(read(&text).unwrap(), doc);
}

#[test]
fn a_long_pair_keeps_its_key_on_the_opening_line() {
    let src = "input := (\"running-sum\", ((\"bqn\", \"v\u{2190}1\u{203f}2\u{203f}3\u{203f}4\"), (\"uiua\", \"v \u{2190} [1 2 3 4]\"), (\"xetal\", \"v := 1 2 3 4\")))";
    let v = entry(src);
    let want = "(\"running-sum\", (
  (\"bqn\", \"v\u{2190}1\u{203f}2\u{203f}3\u{203f}4\"),
  (\"uiua\", \"v \u{2190} [1 2 3 4]\"),
  (\"xetal\", \"v := 1 2 3 4\")
))";
    assert_eq!(form(&v).unwrap(), want);
    assert_eq!(entry(&format!("input := {want}")), v);
}
