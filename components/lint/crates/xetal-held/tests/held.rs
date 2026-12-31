//! `mutable-holds-function`: a `!` variable given a function made in
//! the scope that holds the variable keeps that scope for the rest of
//! the run (D264).

use xetal_held::held;

/// The names of the variables reported in `src`.
fn found(src: &str) -> Vec<String> {
    let program = xetal_core::lower(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    let name = |message: &str| message.split('`').nth(1).unwrap_or("").to_string();
    let found = held(&program);
    assert!(found.iter().all(|d| d.code == "mutable-holds-function"));
    found.iter().map(|d| name(&d.message)).collect()
}

#[test]
fn a_function_given_to_a_variable_of_its_scope_is_reported() {
    for body in [
        "f! := '{ x -> x }\n  f! := '{ x -> x + 1 }\n  0", // a lambda
        "f! := '{ x -> x }\n  g_ := { x -> x + 1 }\n  f! := 'g_\n  0", // a local function
        "f! := 0\n  f! := e_nclose '{ x -> x }\n  0",      // in a box
        "f! := (0, 0)\n  f! := (1, '{ x -> x })\n  0",     // in a tuple
        "f! := '{ x -> x }\n  f! := '[t_ally r_ev]\n  0",  // a train
    ] {
        let src = format!("u:t_est := {{ big ->\n  {body}\n}}\n");
        assert_eq!(found(&src), ["f!"], "{src}");
    }
}

#[test]
fn what_makes_no_cycle_is_left() {
    for src in [
        // The first binding: the function is made before the variable.
        "u:t_est := { big ->\n  f! := '{ x -> x }\n  (f!)_ big\n}\n",
        // Data, and a function's result.
        "u:t_est := { big ->\n  n! := 0\n  g_ := { x -> x + 1 }\n  n! := g_ big\n  n!\n}\n",
        // A function made outside: a parameter, a top-level one, a built-in.
        "u:t_est := { g_ big ->\n  f! := '{ x -> x }\n  f! := 'g_\n  0\n}\n",
        "u:i_nc := { x -> x + 1 }\nu:t_est := { big ->\n  f! := '{ x -> x }\n  f! := 'u:i_nc\n  0\n}\n",
        "u:t_est := { big ->\n  f! := '{ x -> x }\n  f! := 'r_ev\n  0\n}\n",
        // The top level: its scope lasts the whole run anyway.
        "f! := '{ x -> x }\nf! := '{ x -> x + 1 }\n",
    ] {
        assert_eq!(found(src), Vec::<String>::new(), "{src}");
    }
}

#[test]
fn the_message_says_what_to_write() {
    let src = "u:t_est := { big ->\n  f! := '{ x -> x }\n  f! := '{ x -> x + 1 }\n  0\n}\n";
    let program = xetal_core::lower(src).expect("lowers");
    let found = held(&program);
    let at = found[0].span.expect("placed");
    assert_eq!(&src[at.start..at.end], "f!");
    assert!(found[0].message.contains("a named function"), "{found:?}");
}
