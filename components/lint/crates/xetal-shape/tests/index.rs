//! Indices and cuts the shape lint can prove wrong (D242): an index
//! outside its array is `index-out-of-range`, as is a checked cut past
//! the end; a plain cut past the end (which pads or empties) is the
//! pedantic `cut-past-end`; a_mend's values that cannot fill its
//! positions are `shape-mismatch`. The results carry shapes onward.

fn found(src: &str, code: &str) -> Vec<String> {
    let program = xetal_core::lower(src).expect("lowers");
    xetal_shape::shapes(&program)
        .into_iter()
        .filter(|d| d.code == code)
        .map(|d| d.message)
        .collect()
}

const V: &str = "V := 1 2 3\n";

#[test]
fn a_select_outside_the_array_is_found() {
    let got = found(&format!("{V}4 s_elect V"), "index-out-of-range");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("index 4") && got[0].contains("1..3"),
        "{}",
        got[0]
    );
    assert_eq!(
        found(&format!("{V}0 2 s_elect V"), "index-out-of-range").len(),
        1
    );
    assert!(found(&format!("{V}3 1 s_elect V"), "index-out-of-range").is_empty());
}

#[test]
fn a_select_counts_major_cells() {
    let m = "M := 2 3 r_eshape r_ange 6\n";
    assert_eq!(
        found(&format!("{m}3 s_elect M"), "index-out-of-range").len(),
        1
    );
    assert!(found(&format!("{m}2 s_elect M"), "index-out-of-range").is_empty());
    assert_eq!(
        found(&format!("{m}(2 s_elect M) + 1 2"), "shape-mismatch").len(),
        1
    );
    assert!(found(&format!("{m}(2 1 s_elect M) + M"), "shape-mismatch").is_empty());
}

#[test]
fn an_amend_outside_the_array_is_found() {
    assert_eq!(
        found(&format!("{V}V a_mend (4, 9)"), "index-out-of-range").len(),
        1
    );
    assert!(found(&format!("{V}V a_mend (3, 9)"), "index-out-of-range").is_empty());
}

#[test]
fn an_amend_whose_values_cannot_fill_is_found() {
    let got = found(&format!("{V}V a_mend (1 2, 7 8 9)"), "shape-mismatch");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(found(&format!("{V}V a_mend (1 2, 7 8)"), "shape-mismatch").is_empty());
    assert!(found(&format!("{V}V a_mend (1 2, 7)"), "shape-mismatch").is_empty());
}

#[test]
fn a_checked_cut_past_the_end_is_found() {
    assert_eq!(
        found(&format!("{V}4 t_akeExact V"), "index-out-of-range").len(),
        1
    );
    assert_eq!(
        found(&format!("{V}-4 d_ropExact V"), "index-out-of-range").len(),
        1
    );
    assert!(found(&format!("{V}3 t_akeExact V"), "index-out-of-range").is_empty());
    assert_eq!(
        found(&format!("{V}(2 t_akeExact V) + V"), "shape-mismatch").len(),
        1
    );
    assert_eq!(
        found(&format!("{V}(1 d_ropExact V) + V"), "shape-mismatch").len(),
        1
    );
}

#[test]
fn a_plain_cut_past_the_end_is_pedantic() {
    assert_eq!(found(&format!("{V}5 t_ake V"), "cut-past-end").len(), 1);
    assert_eq!(found(&format!("{V}4 d_rop V"), "cut-past-end").len(), 1);
    assert!(found(&format!("{V}2 t_ake V"), "cut-past-end").is_empty());
    assert!(found(&format!("{V}5 t_ake V"), "index-out-of-range").is_empty());
    assert_eq!(
        found(&format!("{V}(5 t_ake V) + V"), "shape-mismatch").len(),
        1
    );
}

#[test]
fn data_decides_and_the_lint_says_nothing() {
    let src = "V := n_umbers []N_GET \"f\"\n4 s_elect V\n9 t_akeExact V\nV a_mend (9, 0)";
    assert!(found(src, "index-out-of-range").is_empty());
    assert!(
        found(
            &format!("{V}I := n_umbers []N_GET \"f\"\nI s_elect V"),
            "index-out-of-range"
        )
        .is_empty()
    );
}
