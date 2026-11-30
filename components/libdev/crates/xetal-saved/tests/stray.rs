//! The same-named library of the other kind, and when it is a stray.

use xetal_saved::{stray, twin};

#[test]
fn twin_swaps_the_kind() {
    assert_eq!(twin("Twice.xtlm").as_deref(), Some("Twice.xtl"));
    assert_eq!(twin("Means.xtl").as_deref(), Some("Means.xtlm"));
    assert_eq!(twin("notes.txt"), None);
    assert_eq!(twin("Twice"), None);
}

#[test]
fn a_saved_twin_the_page_did_not_write_is_a_stray() {
    let own = ["Twice.xtlm".to_string(), "Means.xtl".to_string()];
    let saved = |p: &str| p == "Twice.xtl";
    assert_eq!(
        stray("Twice.xtlm", &own, saved).as_deref(),
        Some("Twice.xtl")
    );
    assert_eq!(stray("Means.xtl", &own, saved), None);
}

#[test]
fn the_other_draft_of_the_same_name_is_not_a_stray() {
    let own = ["Pair.xtlm".to_string(), "Pair.xtl".to_string()];
    assert_eq!(stray("Pair.xtlm", &own, |_| true), None);
}
