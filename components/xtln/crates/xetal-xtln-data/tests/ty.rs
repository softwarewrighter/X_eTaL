//! A type read back from the text `xetal type` prints (`Ty::parse`).

use xetal_xtln_data::Ty;

fn round(text: &str) {
    let t = Ty::parse(text).unwrap_or_else(|| panic!("{text:?} not read"));
    assert_eq!(t.to_string(), text);
}

#[test]
fn every_type_reads_back_as_printed() {
    for text in [
        "Int",
        "Float",
        "Bool",
        "Char",
        "Box Char",
        "Box (Box Char)",
        "(Int, Float, Char, Bool)",
        "((Char, Box Char), (Char, Int))",
        "(Char, (Char, Box (Box Int)))",
    ] {
        round(text);
    }
}

#[test]
fn a_type_with_a_variable_or_a_function_is_not_one() {
    for text in [
        "a",
        "Box a",
        "Int -> Int",
        "(Int, a)",
        "Unit",
        "",
        "(Int",
        "Int)",
        "Box",
    ] {
        assert_eq!(Ty::parse(text), None, "{text:?}");
    }
}
