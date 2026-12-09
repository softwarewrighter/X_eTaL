//! The idiom lints (the `idiom` group, off by default): `literal-cat`,
//! `literal-power`, `each-item-by-item`. Each flags code that is right
//! but written the long way, and only where the rewrite is exact.

fn found(src: &str, code: &str) -> Vec<String> {
    let program = xetal_core::lower(src).expect("lowers");
    xetal_lint::lints(&program)
        .into_iter()
        .filter(|d| d.code == code)
        .map(|d| d.message)
        .collect()
}

#[test]
fn number_literals_joined_by_cat_are_side_by_side() {
    let got = found("x := (512 c_at 512) r_eshape 0", "literal-cat");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("`512 512`"), "{}", got[0]);
    let got = found("1 c_at -2 c_at 3", "literal-cat");
    assert_eq!(got.len(), 1, "one finding for the whole chain: {got:?}");
    assert!(got[0].contains("`1 -2 3`"), "{}", got[0]);
    assert_eq!(found("1 2 c_at 3.5", "literal-cat").len(), 1);
}

#[test]
fn cat_with_anything_but_number_literals_is_not_reported() {
    for src in [
        "v := 1 2\nv c_at 3",
        "\"ab\" c_at \"cd\"",
        "1 c_at_1 2",
        "(r_ange 2) c_at 3",
    ] {
        assert!(found(src, "literal-cat").is_empty(), "{src}");
    }
}

#[test]
fn power_with_a_literal_count_is_a_superscript() {
    let got = found("3 'n_eg p_ower 5", "literal-power");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("`n_eg^3`"), "{}", got[0]);
    let src = "u:d_ouble := { _r * 2 }\n0 'u:d_ouble p_ower 1";
    let got = found(src, "literal-power");
    assert!(
        got.len() == 1 && got[0].contains("`u:d_ouble^0`"),
        "{got:?}"
    );
}

#[test]
fn power_with_a_computed_count_or_a_lambda_is_not_reported() {
    for src in [
        "n := 3\nn 'n_eg p_ower 5",
        "3 '{ _r * 2 } p_ower 1",
        "u:f_ := { k -> k 'n_eg p_ower 5 }",
    ] {
        assert!(found(src, "literal-power").is_empty(), "{src}");
    }
}

#[test]
fn each_of_an_item_by_item_function_is_the_function() {
    let got = found("'n_eg e_ach 1 2", "each-item-by-item");
    assert!(got.len() == 1 && got[0].contains("`n_eg`"), "{got:?}");
    let got = found("1 2 '+ e_ach 3 4", "each-item-by-item");
    assert!(got.len() == 1 && got[0].contains("`+`"), "{got:?}");
    assert_eq!(found("'{ _r * 2 } e_ach 1 2", "each-item-by-item").len(), 1);
    assert_eq!(
        found("'{ x -> 1 + x * 2 } e_ach 1 2", "each-item-by-item").len(),
        1
    );
}

#[test]
fn each_that_does_more_than_item_by_item_is_not_reported() {
    for src in [
        "'{ x -> 5 } e_ach 1 2",
        "'{ x -> x + 1 2 } e_ach 1 2",
        "'t_ally e_ach 1 2",
        "'{ x -> r_ange x } m_ap 1 2",
        "'+ e_ach 1 2",
        "'{ x -> 1 + x } r_/ 1 2",
    ] {
        assert!(found(src, "each-item-by-item").is_empty(), "{src}");
    }
}

#[test]
fn the_idiom_lints_are_off_by_default() {
    for name in ["literal-cat", "literal-power", "each-item-by-item"] {
        let lint = xetal_lint::lint(name).expect(name);
        assert_eq!(lint.group, xetal_lint::Group::Idiom, "{name}");
        assert_eq!(lint.level, xetal_lint::Level::Allow, "{name}");
    }
}
