//! A text holding one value, no entry name (`[]X_READ`, X26): read by
//! the same forms, checks and limits as a file's entries.

use xetal_xtln::{form, read, read_value};

fn refused(src: &str) -> String {
    match read_value(src) {
        Ok(d) => panic!("{src:?} was read: {d:?}"),
        Err(e) => format!("line {}: {}", e.line(src), e.message),
    }
}

#[test]
fn a_bare_value_is_what_an_entry_holds() {
    let src = "((\"host\", \"x.local\"), (\"port\", 5432))";
    let entry = read(&format!("db := {src}")).unwrap();
    let bare = read_value(src).unwrap();
    assert_eq!(&bare, entry.get("db").unwrap());
    assert_eq!(form(&bare).unwrap(), src);
}

#[test]
fn a_value_may_span_lines_and_carry_comments() {
    let src = "# the database\n(\"host\", \"x\",\n 5432)\n";
    assert_eq!(
        form(&read_value(src).unwrap()).unwrap(),
        "(\"host\", \"x\", 5432)"
    );
}

#[test]
fn an_entry_or_two_values_or_nothing_is_refused() {
    assert_eq!(
        refused("db := 5"),
        "line 1: an entry, `name := value`: write the value alone, `5`"
    );
    assert_eq!(
        refused("1 2\n3"),
        "line 2: a second value: the text holds one"
    );
    assert_eq!(
        refused("# nothing\n"),
        "line 1: no value: the text is empty"
    );
}

#[test]
fn code_is_not_data_here_either() {
    for src in ["1 + 2", "{ x -> x }", "[]N_GET \"f\"", "x"] {
        assert!(refused(src).starts_with("line 1: "), "{src}");
    }
}
