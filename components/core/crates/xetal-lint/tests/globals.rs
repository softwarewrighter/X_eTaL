//! M6: a function changes a global only through a prefixed name; the
//! lints that find plain globals changed in functions and globals.

fn codes(src: &str) -> Vec<String> {
    let program = xetal_core::lower(src).expect("lowers");
    xetal_lint::lints(&program)
        .into_iter()
        .map(|d| d.code)
        .filter(|code| code != "unused-binding" && code != "global-mutable")
        .collect()
}

fn fixed(src: &str) -> String {
    let program = xetal_core::lower(src).expect("lowers");
    let found = xetal_lint::lints(&program);
    let d = found
        .iter()
        .find(|d| d.code == "global-assigned-in-function")
        .expect("found");
    let mut edits = d.fix().to_vec();
    edits.sort_by_key(|f| std::cmp::Reverse(f.span.start));
    let mut out = src.to_string();
    for f in edits {
        out.replace_range(f.span.start..f.span.end, &f.replacement);
    }
    out
}

#[test]
fn a_plain_global_assigned_in_a_function_is_found() {
    let src = "n! := 0\nu:b_ump := { x -> n! := n! + x }\n_ := u:b_ump 5\nn!";
    assert_eq!(codes(src), ["global-assigned-in-function"]);
}

#[test]
fn its_fix_renames_the_global_h_everywhere() {
    let src = "n! := 0\nu:b_ump := { x -> n! := n! + x }\n_ := u:b_ump 5\nn!";
    assert_eq!(
        fixed(src),
        "h:n! := 0\nu:b_ump := { x -> h:n! := h:n! + x }\n_ := u:b_ump 5\nh:n!"
    );
}

#[test]
fn a_lambda_at_the_top_level_is_a_function_too() {
    let src = "n! := 0\n_ := '{ x -> n! := n! + x } e_ach 1 2 3\nn!";
    assert_eq!(codes(src), ["global-assigned-in-function"]);
}

#[test]
fn a_prefixed_global_is_the_way() {
    let src = "h:n! := 0\nu:b_ump := { x -> h:n! := h:n! + x }\n_ := u:b_ump 5\nh:n!";
    assert!(codes(src).is_empty(), "{:?}", codes(src));
}

#[test]
fn a_functions_own_variable_is_not_a_global() {
    let src =
        "u:s_um := { v -> acc! := 0\n_ := '{ x -> acc! := acc! + x } e_ach v\nacc! }\nu:s_um 1 2 3";
    assert!(codes(src).is_empty(), "{:?}", codes(src));
}

#[test]
fn the_top_level_may_change_its_own_variables() {
    assert!(codes("n! := 0\nn! := n! + 1\nn!").is_empty());
}

fn all(src: &str) -> Vec<String> {
    let program = xetal_core::lower(src).expect("lowers");
    xetal_lint::lints(&program)
        .into_iter()
        .map(|d| d.code)
        .filter(|code| code != "unused-binding")
        .collect()
}

#[test]
fn a_top_level_bang_variable_is_global_mutable_once() {
    assert_eq!(all("n! := 0\nn! := n! + 1\nn!"), ["global-mutable"]);
    assert_eq!(all("h:n! := 0\nh:n!"), ["global-mutable"]);
}

#[test]
fn a_constant_or_a_functions_own_variable_is_not_global_mutable() {
    assert!(all("n := 3\nn").is_empty());
    assert!(all("u:s_um := { v -> acc! := 0\nacc! := acc! + v\nacc! }\nu:s_um 3").is_empty());
}

#[test]
fn a_parameter_hiding_a_changing_global_is_shadowed_global() {
    let src = "n! := 3\nu:f_ := { n! -> n! + 1 }\nu:f_ n!";
    assert_eq!(all(src), ["global-mutable", "shadowed-global"]);
}

#[test]
fn a_value_that_never_changes_may_be_shadowed() {
    assert!(all("x := 3\nu:f_ := { v -> x := v + 1\nx }\nu:f_ x").is_empty());
    assert!(all("x := 3\nu:f_ := { x -> x + 1 }\nu:f_ x").is_empty());
}

#[test]
fn a_fresh_local_beside_a_global_is_shadowed_global_alone() {
    let src = "n! := 1\nu:f_ := { x -> n! := x\nn! }\nu:f_ 3\nn!";
    assert_eq!(codes(src), ["shadowed-global"]);
}

#[test]
fn every_function_that_rebinds_the_same_global_is_found() {
    // A u: and an h: function with the same mistake on one global: each
    // is reported, at its own binding (the function's prefix does not
    // matter, only the global's name).
    let src = "m! := 0\nu:g_u := { x -> m! := m! + x }\nh:g_h := { x -> m! := m! + 10 * x }\n_ := u:g_u 1\n_ := h:g_h 1\nm!";
    assert_eq!(
        codes(src),
        ["global-assigned-in-function", "global-assigned-in-function"]
    );
}

#[test]
fn the_rename_is_offered_once_for_a_global() {
    // The fix renames the global everywhere, so only the first finding
    // carries it: applying both would rename it twice.
    let src = "m! := 0\nu:g_u := { x -> m! := m! + x }\nh:g_h := { x -> m! := m! + 10 * x }\n_ := u:g_u 1\n_ := h:g_h 1\nm!";
    let program = xetal_core::lower(src).expect("lowers");
    let fixes: Vec<usize> = xetal_lint::lints(&program)
        .iter()
        .filter(|d| d.code == "global-assigned-in-function")
        .map(|d| d.fix().len())
        .collect();
    assert!(fixes[0] > 0 && fixes[1] == 0, "{fixes:?}");
    assert_eq!(
        fixed(src),
        "h:m! := 0\nu:g_u := { x -> h:m! := h:m! + x }\nh:g_h := { x -> h:m! := h:m! + 10 * x }\n_ := u:g_u 1\n_ := h:g_h 1\nh:m!"
    );
}
