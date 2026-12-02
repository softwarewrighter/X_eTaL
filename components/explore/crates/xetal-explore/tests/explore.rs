//! The expression explorer's core (Saga 45, step explore-core): each
//! subexpression of a program with its place in the text, its parent,
//! and the value it had, from one run within a step budget.

use xetal_explore::{Exploration, explore};

/// The first value of the node written exactly as `text`.
fn value(x: &Exploration, text: &str) -> String {
    let node = x.nodes.iter().find(|n| n.text == text);
    let node = node.unwrap_or_else(|| panic!("no node {text:?} in {:?}", texts(x)));
    node.value
        .clone()
        .unwrap_or_else(|| panic!("{text:?} has no value"))
}

fn texts(x: &Exploration) -> Vec<&str> {
    x.nodes.iter().map(|n| n.text.as_str()).collect()
}

#[test]
fn each_part_of_an_expression_has_its_value() {
    let x = explore("t.xtl", "1 + 2 * 3", 10_000);
    assert!(x.complete && x.error.is_none(), "{:?}", x.error);
    assert!(value(&x, "2 * 3").ends_with('6'), "{}", value(&x, "2 * 3"));
    assert!(value(&x, "1 + 2 * 3").ends_with('7'));
    assert_eq!(x.output, "7\n");
}

#[test]
fn a_node_knows_its_parent_and_where_it_is_written() {
    let src = "a := 10\na + 2 * 3";
    let x = explore("t.xtl", src, 10_000);
    let inner = x.nodes.iter().find(|n| n.text == "2 * 3").expect("2 * 3");
    assert_eq!(&src[inner.start..inner.end], "2 * 3");
    let parent = inner.parent.expect("a parent");
    assert_eq!(x.nodes[parent].text, "a + 2 * 3");
    assert!(value(&x, "a + 2 * 3").ends_with("16"));
}

#[test]
fn an_array_value_has_its_type_and_shape() {
    let x = explore("t.xtl", "2 3 r_eshape r_ange 6", 10_000);
    let whole = x
        .nodes
        .iter()
        .find(|n| n.text == "2 3 r_eshape r_ange 6")
        .expect("whole");
    assert_eq!(whole.shape.as_deref(), Some(&[2, 3][..]));
    assert_eq!(whole.type_name.as_deref(), Some("Int"));
    let inner = x
        .nodes
        .iter()
        .find(|n| n.text == "r_ange 6")
        .expect("r_ange 6");
    assert_eq!(inner.shape.as_deref(), Some(&[6][..]));
}

#[test]
fn a_function_body_counts_its_runs_and_keeps_its_first_value() {
    let x = explore("t.xtl", "'{ x -> x * 2 } e_ach 1 2 3", 10_000);
    let body = x.nodes.iter().find(|n| n.text == "x * 2").expect("x * 2");
    assert_eq!(body.runs, 3);
    assert!(body.value.as_deref().unwrap_or("").ends_with('2'));
}

#[test]
fn the_budget_stops_a_long_run_and_keeps_what_it_saw() {
    // A recursion 100,000 calls deep takes far more than 200 steps (a
    // built-in such as '+ r_/ r_ange 1000000 is one kernel: a step or two).
    let src = "a := 1 + 1\nu:d_own := { n -> n = 0 ? 0; u:d_own n - 1 }\nu:d_own 100000";
    let x = explore("t.xtl", src, 200);
    assert!(!x.complete, "the recursion cannot finish in 200 steps");
    assert_eq!(x.steps, 200);
    assert!(value(&x, "1 + 1").ends_with('2'));
    assert!(x.error.is_none());
}

#[test]
fn an_error_is_reported_with_the_values_before_it() {
    let x = explore("t.xtl", "a := 3 + 4\nb := 5 s_elect 1 2 3\na", 10_000);
    assert!(value(&x, "3 + 4").ends_with('7'));
    let e = x.error.as_ref().expect("an index error");
    assert_eq!(e.code, "index", "{e:?}");
}

#[test]
fn a_program_that_does_not_load_has_its_error_and_no_values() {
    let x = explore("t.xtl", "1 + \"a\"", 10_000);
    assert!(x.error.is_some());
    assert!(x.nodes.iter().all(|n| n.value.is_none()));
}

#[test]
fn every_node_is_text_written_in_the_program() {
    let src = "\"c:\" u_se< \"Combinators\"\n1 + c:I_ 5";
    let x = explore("t.xtl", src, 100_000);
    assert!(x.error.is_none(), "{:?}", x.error);
    assert!(!x.nodes.is_empty());
    for n in &x.nodes {
        assert_eq!(&src[n.start..n.end], n.text, "{n:?}");
    }
}

#[test]
fn a_node_has_its_static_type_beside_its_value() {
    let x = explore("t.xtl", "u:h_alf := { n -> n / 2 }\nu:h_alf 3", 10_000);
    let call = x
        .nodes
        .iter()
        .find(|n| n.text == "u:h_alf 3")
        .expect("call");
    assert_eq!(call.static_type.as_deref(), Some("Float"));
    let three = x.nodes.iter().find(|n| n.text == "3").expect("3");
    // A literal at the top level takes the number type it defaults to (T10).
    assert_eq!(three.static_type.as_deref(), Some("Int"), "{three:?}");
    let body = x.nodes.iter().find(|n| n.text == "n / 2").expect("body");
    assert!(body.static_type.is_some(), "{body:?}");
}
