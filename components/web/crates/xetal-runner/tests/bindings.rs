//! What a notebook shows of each statement's bindings (D247, step 277):
//! a dimmed line under the statement, before its output, one per name,
//! `m : Int, shape 2 3`, or with the value after ` = ` when it prints
//! on one line (a scalar: `n : Int = 5`).

use std::rc::Rc;

use xetal_play::Binding;
use xetal_runner::{Action, Event, Output, binding_line};
use yew::Reducible;

fn bound(name: &str, ty: &str, shape: Option<&[usize]>, value: Option<&str>) -> Binding {
    Binding {
        statement: 1,
        name: name.into(),
        ty: ty.into(),
        shape: shape.map(<[usize]>::to_vec),
        value: value.map(String::from),
    }
}

#[test]
fn a_binding_is_one_line_with_its_value_when_that_fits() {
    let cases = [
        (bound("n", "Int", Some(&[]), Some("5")), "n : Int = 5"),
        (
            bound("v", "Int", Some(&[3]), Some("1 2 3")),
            "v : Int, shape 3 = 1 2 3",
        ),
        (
            bound("m", "Int", Some(&[2, 3]), Some("1 2 3\n4 5 6")),
            "m : Int, shape 2 3",
        ),
        (
            bound("r", "Int", Some(&[1000]), None),
            "r : Int, shape 1000",
        ),
        (bound("u:f_", "Int -> Int", None, None), "u:f_ : Int -> Int"),
        (bound("e", "Int", Some(&[0]), Some("")), "e : Int, shape 0"),
    ];
    for (b, want) in cases {
        assert_eq!(binding_line(&b), want);
    }
}

fn after(actions: Vec<Action>) -> Output {
    let mut state = Rc::new(Output::default());
    for a in actions {
        state = state.reduce(a);
    }
    (*state).clone()
}

#[test]
fn bindings_go_to_their_statement_and_a_stray_one_is_dropped() {
    let o = after(vec![
        Action::Start,
        Action::Event(Event::Source("x := 1".into())),
        Action::Event(Event::Source("p_rint! 2".into())),
        Action::Event(Event::Out("2".into())),
        Action::Event(Event::Source("y := 3".into())),
        Action::Event(Event::Bound(1, "x : Int = 1".into())),
        Action::Event(Event::Bound(3, "y : Int = 3".into())),
        Action::Event(Event::Bound(9, "z : Int = 0".into())),
        Action::Event(Event::Done),
    ]);
    let lines: Vec<Vec<String>> = o.cells.iter().map(|c| c.bound.clone()).collect();
    assert_eq!(lines, [vec!["x : Int = 1"], vec![], vec!["y : Int = 3"]]);
    assert_eq!(o.out_of(&o.cells[1]), "2\n");
}
