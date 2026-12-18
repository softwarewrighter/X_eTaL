//! A per-operation trace through xetal-play (ask D8 from X_eTaL-demos):
//! every operation of the program's own text (a built-in or a function
//! applied), in the order it finishes, with where it was written, its
//! text and the value it gave; a library's inner operations are not
//! listed; past a limit the trace stops listing and says so, and the
//! run still finishes.

use std::sync::{Arc, OnceLock};

use xetal_play::{Trace, trace};
use xetal_store::{Memory, install};

fn store() {
    static STORE: OnceLock<Arc<Memory>> = OnceLock::new();
    STORE.get_or_init(|| {
        let store = Arc::new(Memory::default());
        install(store.clone());
        store
    });
}

fn listed(t: &Trace) -> Vec<(usize, usize, &str, &str)> {
    t.steps
        .iter()
        .map(|s| (s.line, s.col, s.text.as_str(), s.value.as_str()))
        .collect()
}

#[test]
fn each_operation_in_the_order_it_finishes() {
    store();
    let t = trace("x := 1 2 3\ny := 10 * x + 1\ny\n", 1, 100);
    // right to left (E4): x + 1 first, then 10 times that
    assert_eq!(
        listed(&t),
        vec![(2, 11, "x + 1", "2 3 4"), (2, 6, "10 * x + 1", "20 30 40"),]
    );
    assert!(!t.truncated);
    assert_eq!(t.run.out, "20 30 40\n");
    assert_eq!(t.run.err, "");
}

#[test]
fn a_step_has_the_value_shape() {
    store();
    let t = trace("m := 2 3 r_eshape r_ange 6\nm\n", 1, 100);
    let last = t.steps.last().unwrap();
    assert_eq!(last.text, "2 3 r_eshape r_ange 6");
    assert_eq!(last.shape, vec![2, 3]);
    assert_eq!(last.value, "1 2 3\n4 5 6");
    assert_eq!(t.steps[0].text, "r_ange 6");
    assert_eq!(t.steps[0].shape, vec![6]);
}

#[test]
fn a_function_applied_is_one_step_and_its_body_steps_come_first() {
    store();
    let t = trace("u:s_q := { v -> v * v }\nu:s_q 1 2 3\n", 1, 100);
    assert_eq!(
        listed(&t),
        vec![(1, 17, "v * v", "1 4 9"), (2, 1, "u:s_q 1 2 3", "1 4 9")]
    );
}

#[test]
fn past_the_limit_the_trace_stops_but_the_run_finishes() {
    store();
    let t = trace("'+ r_/ '{ v -> v * 2 } e_ach r_ange 50\n", 1, 5);
    assert_eq!(t.steps.len(), 5);
    assert!(t.truncated);
    assert_eq!(t.run.out, "2550\n");
}

#[test]
fn an_error_is_the_run_error_and_the_steps_before_it_stay() {
    store();
    let t = trace("a := 1 + 2\nb := 1 2 + 1 2 3\n", 1, 100);
    assert_eq!(listed(&t), vec![(1, 6, "1 + 2", "3")]);
    assert!(t.run.err.contains("shape"), "{}", t.run.err);
}

#[test]
fn a_program_that_does_not_check_has_no_steps() {
    store();
    let t = trace("1 + \"a\"\n", 1, 100);
    assert!(t.steps.is_empty());
    assert!(!t.run.err.is_empty());
}

#[test]
fn the_same_seed_gives_the_same_trace() {
    store();
    let src = "r := r_oll! 100 100 100\nr + 1\n";
    assert_eq!(trace(src, 7, 100).steps, trace(src, 7, 100).steps);
}

#[test]
fn a_library_s_inner_operations_are_not_listed() {
    store();
    xetal_play::add_library(
        "Twice.xtl",
        "## Twice: doubling.\n\n## Twice v.\nl:t_wice := { v -> v + v }\n",
    )
    .unwrap();
    let t = trace("\"w:\" u_se< \"Twice\"\nw:t_wice 1 2\n", 1, 100);
    assert_eq!(listed(&t), vec![(2, 1, "w:t_wice 1 2", "2 4")]);
}

#[test]
fn a_parenthesized_argument_keeps_its_parentheses() {
    store();
    let t = trace("b := 1 2 3\n(1 o_- b) + 2 * (b - 1)\n", 1, 100);
    let texts: Vec<&str> = t.steps.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(
        texts,
        vec!["b - 1", "2 * (b - 1)", "1 o_- b", "(1 o_- b) + 2 * (b - 1)"]
    );
    let last = t.steps.last().unwrap();
    assert_eq!((last.line, last.col), (2, 1));
}
