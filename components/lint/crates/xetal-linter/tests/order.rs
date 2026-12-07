//! `operand-on-right`: a built-in that takes two functions (`c_ompose`,
//! `t_hen`, `i_nner`) given one of them on its right, where the functions fill
//! its parameters in the order written, the reverse of the operand form
//! (the operand nearest the name binds first, F9):
//! `('n_eg c_ompose 'a_bs)_ x` is a_bs (n_eg x), `'n_eg 'a_bs c_ompose x`
//! is n_eg (a_bs x) (docs/all-about-functions.md, section 11).

use xetal_linter::{command_line, lint};

fn found(text: &str) -> Vec<(usize, String)> {
    let rules = command_line([&[], &[], &[]]).unwrap();
    let findings = lint("t.xtl", text, &rules).expect("loads");
    findings
        .into_iter()
        .filter(|f| f.lint.name == "operand-on-right")
        .map(|f| (f.line, f.message))
        .collect()
}

fn reported(text: &str) -> bool {
    !found(text).is_empty()
}

#[test]
fn compose_with_a_function_on_its_right_is_found_once() {
    let got = found("x := 5\nt_ally ('n_eg c_ompose 'a_bs)_ x");
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, 2);
    assert!(got[0].1.contains("'f 'g c_ompose"), "{}", got[0].1);
    assert!(got[0].1.contains("g (f x)"), "{}", got[0].1);
}

#[test]
fn every_spelling_with_a_function_on_the_right_is_found() {
    assert!(reported("('n_eg c_ompose 'a_bs)_ -5"));
    assert!(reported("u:n_a := 'n_eg c_ompose 'a_bs\nu:n_a -5"));
    assert!(reported("(c_ompose 'n_eg)_ 'a_bs"));
    assert!(reported("g := 'a_bs\n('n_eg c_ompose g)_ -5"));
    assert!(reported("u:i_p := '+ i_nner '*\n1 2 u:i_p 3 4"));
    assert!(reported("('n_eg t_hen 'a_bs)_ -5"));
}

#[test]
fn the_operand_form_is_not() {
    assert!(!reported("'n_eg 'a_bs c_ompose -5"));
    assert!(!reported("u:n_a := 'n_eg 'a_bs c_ompose\nu:n_a -5"));
    assert!(!reported("('n_eg 'a_bs c_ompose)_ -5"));
    assert!(!reported("1 2 '+ '* i_nner 3 4"));
    assert!(!reported("'n_eg 'a_bs t_hen -5"));
}

#[test]
fn a_built_in_of_one_function_written_first_is_not() {
    assert!(!reported("(r_/ '+)_ 1 2 3"));
    assert!(!reported("(e_ach '{ _r * 2 })_ 1 2 3"));
    assert!(!reported("[n_eg a_bs] -5"));
}

#[test]
fn it_is_suspicious_and_on_by_default() {
    let lint = xetal_lint::lint("operand-on-right").expect("in the catalog");
    assert_eq!(lint.level, xetal_lint::Level::Warn);
    assert_eq!(lint.group, xetal_lint::Group::Suspicious);
}

#[test]
fn it_can_be_silenced() {
    assert!(!reported(
        "('n_eg c_ompose 'a_bs)_ -5  # lint: allow operand-on-right"
    ));
    let allow = ["operand-on-right".to_string()];
    let rules = command_line([&allow, &[], &[]]).unwrap();
    let findings = lint("t.xtl", "('n_eg c_ompose 'a_bs)_ -5", &rules).expect("loads");
    assert!(findings.iter().all(|f| f.lint.name != "operand-on-right"));
}

#[test]
fn then_says_which_function_runs_first() {
    let got = found("('n_eg t_hen 'a_bs)_ -5");
    assert_eq!(got.len(), 1, "{got:?}");
    let out = &got[0].1;
    assert!(
        out.contains("t_hen is given a function on its right"),
        "{out}"
    );
    assert!(out.contains("is f (g x)"), "{out}");
    assert!(out.contains("`'f 'g t_hen x` is g (f x)"), "{out}");
}
