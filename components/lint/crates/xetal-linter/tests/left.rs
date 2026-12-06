//! `missing-left`: a built-in that takes functions, given its operands
//! and only a right argument where its type expects a left one next
//! (`'f p_ower 1` makes 1 the count; docs/all-about-functions.md,
//! section 10). Reported where the result is used as a value; not where
//! the partial application is deliberate.

use xetal_linter::{command_line, lint};

fn found(text: &str) -> Vec<(String, usize, String)> {
    let rules = command_line([&[], &[], &[]]).unwrap();
    let findings = lint("t.xtl", text, &rules).expect("loads");
    findings
        .into_iter()
        .filter(|f| f.lint.name == "missing-left")
        .map(|f| (f.lint.name.to_string(), f.line, f.message))
        .collect()
}

fn reported(text: &str) -> bool {
    !found(text).is_empty()
}

#[test]
fn power_without_a_count_is_found() {
    let got = found("x := 5\nt_ally '{ _r * 2 } p_ower x");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].1, 2);
    assert!(got[0].2.contains("count"), "{}", got[0].2);
    assert!(got[0].2.contains("n 'f p_ower"), "{}", got[0].2);
}

#[test]
fn a_top_level_line_is_found() {
    assert!(reported("'{ _r * 2 } p_ower 1"));
    assert!(reported("'n_eg p_ower 5"));
}

#[test]
fn table_and_inner_with_one_side_are_found() {
    assert!(reported("t_ally '* t_able 1 2"));
    assert!(reported("t_ally '+ '* i_nner 3 4"));
}

#[test]
fn each_with_a_two_argument_function_and_no_left_is_found() {
    assert!(reported("t_ally '+ e_ach 1 2 3"));
    assert!(reported("t_ally '{ _l + _r } e_ach 1 2 3"));
    assert!(reported("t_ally '{ a b -> a + b } e_ach 1 2 3"));
    assert!(reported(
        "u:a_dd := { a b -> a + b }\nt_ally 'u:a_dd e_ach 1 2 3"
    ));
}

#[test]
fn each_with_a_one_argument_function_is_not() {
    assert!(!reported("'n_eg e_ach 1 2 3"));
    assert!(!reported("'{ _r * 2 } e_ach 1 2 3"));
    assert!(!reported(
        "u:d_ouble := { x -> x * 2 }\n'u:d_ouble e_ach 1 2 3"
    ));
}

#[test]
fn the_full_calls_are_not() {
    assert!(!reported("3 '{ _r * 2 } p_ower 1"));
    assert!(!reported("1 2 3 '* t_able 1 2"));
    assert!(!reported("1 2 '+ '* i_nner 3 4"));
    assert!(!reported("1 2 3 '+ e_ach 10 20 30"));
    assert!(!reported("'+ r_/ 1 2 3"));
}

#[test]
fn a_partial_application_applied_at_once_is_not() {
    assert!(!reported("('{ _r * 2 } p_ower 3)_ 1"));
    assert!(!reported("('* t_able 1 2)_ 3"));
}

#[test]
fn a_partial_application_bound_to_a_name_is_not() {
    assert!(!reported("r := '{ _r * 2 } p_ower 3\n(r)_ 1"));
    assert!(!reported("u:t_hrice := '{ _r * 2 } p_ower 3\nu:t_hrice 1"));
    assert!(!reported(
        "u:t_ry := { x -> y := 'n_eg p_ower x\n(y)_ 1 }\nu:t_ry 2"
    ));
}

#[test]
fn a_partial_application_given_to_a_built_in_that_takes_functions_is_not() {
    assert!(!reported("('{ _r * 2 } p_ower 3) e_ach 1 2 3"));
}

#[test]
fn it_is_suspicious_and_on_by_default() {
    let warn = ["suspicious".to_string()];
    let rules = command_line([&[], &warn, &[]]).unwrap();
    let findings = lint("t.xtl", "'n_eg p_ower 5", &rules).expect("loads");
    assert!(findings.iter().any(|f| f.lint.name == "missing-left"));
    let lint = xetal_lint::lint("missing-left").expect("in the catalog");
    assert_eq!(lint.level, xetal_lint::Level::Warn);
    assert_eq!(lint.group, xetal_lint::Group::Suspicious);
}

#[test]
fn a_lint_comment_silences_it() {
    assert!(!reported("'n_eg p_ower 5  # lint: allow missing-left"));
}
