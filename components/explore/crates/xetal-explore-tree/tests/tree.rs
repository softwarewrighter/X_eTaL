//! The explorer's tree (Saga 45, step explore-tree): shapes and values
//! asserted, and each program's text and SVG layouts pinned by goldens
//! in tests/golden (XETAL_BLESS=1 rewrites them; review the diff).

use std::path::PathBuf;

use xetal_explore_tree::{Shape, Tree, TreeNode, svg, text, tree};

const BUDGET: usize = 100_000;

/// The layouts of `src` against tests/golden/NAME.txt and NAME.svg.
fn golden(name: &str, src: &str) -> Tree {
    let t = tree(&format!("{name}.xtl"), src, BUDGET);
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    for (ext, got) in [("txt", text(&t)), ("svg", svg(&t))] {
        let path = dir.join(format!("{name}.{ext}"));
        if std::env::var_os("XETAL_BLESS").is_some() {
            std::fs::write(&path, &got).expect("write golden");
        }
        let want = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(
            got,
            want,
            "{} differs (XETAL_BLESS=1 to rewrite)",
            path.display()
        );
    }
    t
}

fn shapes(n: &TreeNode) -> Vec<Shape> {
    n.children.iter().map(|c| c.shape).collect()
}

#[test]
fn an_application_is_its_function_above_its_arguments() {
    let t = golden("arithmetic", "1 + 2 * 3");
    let root = &t.roots[0];
    assert_eq!((root.shape, root.label.as_str()), (Shape::Dyadic, "+"));
    assert_eq!(root.value.as_deref(), Some("7"));
    let times = &root.children[1];
    assert_eq!(
        (times.label.as_str(), times.value.as_deref()),
        ("*", Some("6"))
    );
    assert_eq!(times.drawn, "\u{d7}", "the label as drawn");
}

#[test]
fn a_fork_is_its_middle_above_the_two_outer() {
    let t = golden("fork", "u:a_vg := ['+ r_/ / t_ally]\nu:a_vg 1 2 3 4");
    let bind = &t.roots[0];
    assert_eq!(bind.shape, Shape::Bind);
    let fork = &bind.children[0];
    assert_eq!((fork.shape, fork.label.as_str()), (Shape::Fork, "/"));
    assert_eq!(fork.value.as_deref(), Some("2.5"), "the fork applied");
    assert_eq!(shapes(fork), [Shape::Function, Shape::Function]);
    assert_eq!(fork.children[0].value.as_deref(), Some("10"));
    assert_eq!(fork.children[1].value.as_deref(), Some("4"));
}

#[test]
fn an_atop_applied_in_place_shows_the_train_and_its_arguments() {
    let t = golden("atop", "1 2 [n_eg +] 3");
    let root = &t.roots[0];
    assert_eq!(root.shape, Shape::Dyadic);
    assert_eq!(shapes(root), [Shape::Atop, Shape::Value, Shape::Value]);
    let atop = &root.children[0];
    assert_eq!(atop.label, "n_eg");
    assert_eq!(atop.children[0].value.as_deref(), Some("Int 2: 4 5"));
}

#[test]
fn a_fork_led_by_identity_is_a_hook() {
    let t = golden("hook", "[i_d + r_ange] 3");
    let hook = &t.roots[0].children[0];
    assert_eq!((hook.shape, hook.label.as_str()), (Shape::Hook, "+"));
    assert_eq!(
        hook.value.as_deref(),
        Some("Int 3: 4 5 6"),
        "x + (r_ange x)"
    );
}

#[test]
fn a_lambda_is_above_its_body_with_its_runs() {
    let t = golden("lambda", "'{ x -> x * 2 } e_ach 1 2 3");
    let lambda = &t.roots[0].children[0];
    assert_eq!(lambda.shape, Shape::Lambda);
    assert_eq!(lambda.label, "{ x ->");
    assert_eq!(lambda.children[0].runs, 3);
}

#[test]
fn a_guard_and_a_tuple_have_their_parts_below() {
    let t = golden(
        "guard",
        "u:s_ign := { n -> n < 0 ? -1; n > 0 ? 1; 0 }\n(u:s_ign -5, u:s_ign 0)",
    );
    let tuple = &t.roots[1];
    assert_eq!(tuple.shape, Shape::Tuple);
    assert_eq!(tuple.children.len(), 2);
    let body = &t.roots[0].children[0];
    assert_eq!(body.children[0].shape, Shape::Guard);
}

#[test]
fn an_error_ends_the_text_and_keeps_the_values_before_it() {
    let t = golden("error", "a := 3 + 4\nb := 5 s_elect 1 2 3\na");
    assert_eq!(t.roots[0].value.as_deref(), Some("7"));
    assert!(text(&t).contains("error: "), "{}", text(&t));
}

#[test]
fn a_run_stopped_by_its_budget_says_so() {
    let src = "u:d_own := { n -> n = 0 ? 0; u:d_own n - 1 }\nu:d_own 100000";
    let t = tree("t.xtl", src, 300);
    assert!(
        text(&t).ends_with("stopped after 300 steps\n"),
        "{}",
        text(&t)
    );
}

#[test]
fn a_program_that_does_not_parse_has_no_tree() {
    let t = tree("t.xtl", "1 + (2", BUDGET);
    assert!(t.roots.is_empty());
    assert!(t.run.error.is_some());
}

#[test]
fn the_innermost_node_over_a_place_is_the_deepest_holding_it() {
    let t = tree("t.xtl", "a := 1 + 2 * 3\na", BUDGET);
    let two = "a := 1 + ".len();
    assert_eq!(
        xetal_explore_tree::innermost(&t, two).map(|n| n.label.as_str()),
        Some("2")
    );
    let times = "a := 1 + 2 ".len();
    let node = xetal_explore_tree::innermost(&t, times).expect("the product");
    assert_eq!(
        (node.label.as_str(), node.value.as_deref()),
        ("*", Some("6"))
    );
    let bind = xetal_explore_tree::innermost(&t, 0).expect("the binding");
    assert_eq!(bind.shape, Shape::Bind);
    assert!(
        xetal_explore_tree::innermost(&t, 14).is_none(),
        "the newline"
    );
}

#[test]
fn a_node_is_found_by_its_span_and_all_are_listed_in_order() {
    let t = tree("t.xtl", "1 + 2 * 3", BUDGET);
    let times = xetal_explore_tree::at_span(&t, (4, 9)).expect("2 * 3");
    assert_eq!(times.value.as_deref(), Some("6"));
    let order: Vec<(usize, &str)> = xetal_explore_tree::nodes(&t)
        .into_iter()
        .map(|(d, n)| (d, n.label.as_str()))
        .collect();
    assert_eq!(order, [(0, "+"), (1, "1"), (1, "*"), (2, "2"), (2, "3")]);
}

#[test]
fn a_failed_run_keeps_the_last_good_tree_beside_its_error() {
    use xetal_explore_tree::{BUDGET, Kept};
    let good = Kept::first("t.xtl", "1 + 2", BUDGET);
    assert_eq!((good.error.as_deref(), good.earlier), (None, false));
    let bad = good.next("t.xtl", "1 +", BUDGET);
    assert!(bad.error.is_some() && bad.earlier);
    assert_eq!(bad.src, "1 + 2");
    assert_eq!(bad.tree.roots[0].value.as_deref(), Some("3"));
    let again = bad.next("t.xtl", "2 * 3", BUDGET);
    assert_eq!(
        (again.src.as_str(), again.error.as_deref()),
        ("2 * 3", None)
    );
    let first_bad = Kept::first("t.xtl", "1 +", BUDGET);
    assert!(first_bad.error.is_some() && !first_bad.earlier);
}
