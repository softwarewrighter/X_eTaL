//! The style-guide naming lints (lang-choices section 16) over Core.

fn codes(src: &str) -> Vec<String> {
    let program = xetal_core::lower(src).expect("lowers");
    xetal_lint::lints(&program)
        .into_iter()
        .map(|d| d.code)
        .filter(|code| code != "unused-binding" && code != "global-mutable")
        .collect()
}

#[test]
fn upper_camel_function_is_function_name_case() {
    assert_eq!(codes("u:N_extGen := { _r + 1 }"), ["function-name-case"]);
}

#[test]
fn a_function_parameter_is_checked_too() {
    assert_eq!(
        codes("u:a_pply := { F_oo x -> F_oo x }"),
        ["function-name-case"]
    );
}

#[test]
fn combinators_and_lower_camel_functions_pass() {
    assert!(
        codes("u:K_ := { x y -> x }\nu:n_extGen := { _r + 1 }\nu:e_mpty? := { _r = 0 }").is_empty()
    );
}

#[test]
fn upper_camel_mutable_is_mutable_constant() {
    assert_eq!(codes("Count! := 0"), ["mutable-constant"]);
    assert!(codes("count! := 0\nMaxSize := 9").is_empty());
}

#[test]
fn all_capitals_is_upper_case_name_but_one_capital_is_not() {
    assert_eq!(codes("MAXSIZE := 9"), ["upper-case-name"]);
    assert!(codes("N := 9\nM2 := 3").is_empty());
}

#[test]
fn local_bindings_are_checked() {
    assert_eq!(codes("{ x -> AB := x + 1\nAB } 3"), ["upper-case-name"]);
}

#[test]
fn the_message_suggests_the_lower_camel_name() {
    let program = xetal_core::lower("u:N_extGen := { _r + 1 }").expect("lowers");
    let d = &xetal_lint::lints(&program)[0];
    assert!(d.message.contains("write `n_extGen`"), "{}", d.message);
}

#[test]
fn an_underline_on_a_later_letter_is_underline_not_first() {
    assert_eq!(codes("u:ab_c := { _r + 1 }"), ["underline-not-first"]);
    assert_eq!(
        codes("u:a_pply := { step_ x -> step_ x }"),
        ["underline-not-first"]
    );
    assert!(codes("u:a_bc := { _r + 1 }\nu:f_ := { _r }\nu:e_mpty? := { _r = 0 }").is_empty());
}

#[test]
fn the_fix_moves_the_underline_to_the_first_letter_everywhere() {
    let src = "u:a_pply := { step_ x -> step_ step_ x }";
    let program = xetal_core::lower(src).expect("lowers");
    let found = xetal_lint::lints(&program);
    let d = found
        .iter()
        .find(|d| d.code == "underline-not-first")
        .expect("found");
    assert!(d.message.contains("s_tep"), "{}", d.message);
    let mut fixed = src.to_string();
    let mut edits: Vec<_> = d.fix().iter().collect();
    edits.sort_by_key(|f| std::cmp::Reverse(f.span.start));
    for f in edits {
        fixed.replace_range(f.span.start..f.span.end, &f.replacement);
    }
    assert_eq!(fixed, "u:a_pply := { s_tep x -> s_tep s_tep x }");
}
