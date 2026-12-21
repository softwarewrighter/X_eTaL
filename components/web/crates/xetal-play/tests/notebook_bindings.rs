//! A notebook reports what each statement bound (ask T5 of
//! X_eTaL-tensors, D247): the name, its type, its shape, and its value
//! when it is small, so a page can show them beside the statement
//! without running anything extra.

use std::sync::{Arc, OnceLock};

use xetal_play::{Binding, Interactive, Step};
use xetal_store::{Memory, install};

fn store() {
    static STORE: OnceLock<Arc<Memory>> = OnceLock::new();
    STORE.get_or_init(|| {
        let store = Arc::new(Memory::default());
        install(store.clone());
        store
    });
}

const PROGRAM: &str = "x := 2 3 r_eshape r_ange 6
n! := 1
p_rint! x
n! := n! + 1
(s, d) := (2 3, 1.5)
u:f_ := { a -> a + 1 }
_ := 5
r := r_ange 1000";

fn bound(
    statement: usize,
    name: &str,
    ty: &str,
    shape: Option<&[usize]>,
    value: Option<&str>,
) -> Binding {
    Binding {
        statement,
        name: name.to_string(),
        ty: ty.to_string(),
        shape: shape.map(<[usize]>::to_vec),
        value: value.map(String::from),
    }
}

fn expected() -> Vec<Binding> {
    vec![
        bound(1, "x", "Int", Some(&[2, 3]), Some("1 2 3\n4 5 6")),
        bound(2, "n!", "Int", Some(&[]), Some("1")),
        bound(4, "n!", "Int", Some(&[]), Some("2")),
        bound(5, "s", "Int", Some(&[2]), Some("2 3")),
        bound(5, "d", "Float", Some(&[]), Some("1.5")),
        bound(6, "u:f_", "Num a => a -> a", None, None),
        bound(8, "r", "Int", Some(&[1000]), None),
    ]
}

fn notebook(src: &str) -> xetal_play::Run {
    store();
    let mut out = Vec::new();
    xetal_play::notebook_to(src, 1, None, &mut |_| {}, &mut out)
}

#[test]
fn each_statement_reports_what_it_bound() {
    assert_eq!(notebook(PROGRAM).bindings, expected());
}

#[test]
fn a_failed_run_keeps_what_the_statements_before_it_bound() {
    let run = notebook("a := 1 2 3\nb := a + 1 2\nc := 4");
    assert!(run.err.contains("error["), "{}", run.err);
    assert_eq!(
        run.bindings,
        vec![bound(1, "a", "Int", Some(&[3]), Some("1 2 3"))]
    );
}

#[test]
fn the_stepped_notebook_reports_the_same() {
    store();
    let cell = Box::new(|_: &str| {});
    let Ok(mut run) = Interactive::notebook(PROGRAM, 1, None, cell, Box::new(Vec::new())) else {
        panic!("the program should start");
    };
    let done = loop {
        if let Step::Done(done) = run.step(10_000) {
            break done;
        }
    };
    assert_eq!(done.bindings, expected());
}

#[test]
fn a_plain_run_reports_none() {
    store();
    assert!(xetal_play::run(PROGRAM, 1).bindings.is_empty());
}

/// A page shows a binding under the statement-th source the notebook
/// gave it (step 277), so the two count statements alike: comments,
/// doc lines and a library's use included.
#[test]
fn a_binding_names_the_source_the_page_was_shown() {
    store();
    let src = "## a doc line\n\"c:\" u_se< \"Combinators\"\n# a comment\nx := 1\np_rint! x\nu:g_ := 'n_eg c:B_ 'a_bs\nz := u:g_ -3";
    let sources = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = sources.clone();
    let cell = Box::new(move |s: &str| seen.lock().unwrap().push(s.to_string()));
    let mut run = match Interactive::notebook(src, 1, None, cell, Box::new(Vec::new())) {
        Ok(run) => run,
        Err(done) => panic!("the program should start: {}", done.err),
    };
    let done = loop {
        if let Step::Done(done) = run.step(10_000) {
            break done;
        }
    };
    let sources = sources.lock().unwrap();
    assert_eq!(done.bindings.len(), 3, "{:?}", done.bindings);
    for b in &done.bindings {
        let shown = &sources[b.statement - 1];
        assert!(
            shown.contains(&format!("{} :=", b.name)),
            "{b:?} under {shown:?}"
        );
    }
}
