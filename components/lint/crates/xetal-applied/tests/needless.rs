//! `needless-apply`: an applied group (F5) that holds only a function's
//! name says what the name alone says.

use xetal_applied::needless;

/// `src` with every fix made; `None` when nothing is found.
fn fixed(src: &str) -> Option<String> {
    let found = needless(src);
    let mut edits: Vec<_> = found.iter().flat_map(|d| d.fix().to_vec()).collect();
    edits.sort_by_key(|f| std::cmp::Reverse(f.span.start));
    let mut out = src.to_string();
    for f in edits {
        out.replace_range(f.span.start..f.span.end, &f.replacement);
    }
    (!found.is_empty()).then_some(out)
}

fn core(src: &str) -> String {
    let program = xetal_core::lower(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
    program.to_string()
}

#[test]
fn a_group_holding_only_a_name_is_fixed_and_means_the_same() {
    for (src, want) in [
        ("(r_ev)_ 1 2 3", "r_ev 1 2 3"),
        ("('r_ev)_ 1 2 3", "r_ev 1 2 3"),
        ("1 (c_at)_ 2", "1 c_at 2"),
        ("1 ('c_at)_ 2", "1 c_at 2"),
        ("(r_ev_1)_ 1 2", "r_ev_1 1 2"),
        ("(r_ev)_ (r_ev)_ 1 2", "r_ev r_ev 1 2"),
        ("{ f_ x -> (f_)_ x }", "{ f_ x -> f_ x }"),
        ("1(c_at)_ 2", "1 c_at 2"),
        ("(r_ev)_(1 2)", "r_ev (1 2)"),
        ("(('r_eshape)_ 2 3)_ r_ange 6", "(r_eshape 2 3)_ r_ange 6"),
    ] {
        assert_eq!(fixed(src).as_deref(), Some(want), "{src}");
        assert_eq!(core(src), core(want), "{src}");
    }
}

#[test]
fn a_group_that_says_more_is_left() {
    for src in [
        "{ f x -> (f)_ x }", // a variable holding a function
        "('-)_ 10",          // a partial application: `- 10` is not one
        "('+ r_/)_ 1 2 3",   // a derived function
        "(r_eshape 2 3)_ r_ange 6",
        "('r_ev)_", // applied to nothing: the function itself
        "x := ('r_ev)_\n1",
        "'(r_ev) e_ach 1 2",
        "r_ev 1 2 3",
        "\"(r_ev)_ 1\"", // text
    ] {
        assert_eq!(fixed(src), None, "{src}");
    }
}

#[test]
fn the_message_names_the_function() {
    let d = &needless("(r_ev)_ 1 2 3")[0];
    assert_eq!(d.code, "needless-apply");
    assert!(d.message.contains("write `r_ev`"), "{}", d.message);
}
