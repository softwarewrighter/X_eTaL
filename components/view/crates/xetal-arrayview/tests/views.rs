//! The array viewer's views, pinned as goldens in tests/golden (rewrite
//! them with XETAL_BLESS=1 and review the diff): a matrix through a
//! window, a page further on, slices of a rank-3 array, a rank-4 array
//! with its first axis fixed, the grid and the cubes as SVG; and the
//! errors.

use xetal_arrayview::{Cells, Kind, View, Window, color, render};

/// An array of the given shape holding 0.5 * i - 3 at item i.
fn numbers(shape: &[usize]) -> Cells {
    let n: usize = shape.iter().product();
    let values: Vec<f64> = (0..n).map(|i| 0.5 * i as f64 - 3.0).collect();
    Cells {
        shape: shape.to_vec(),
        items: values.iter().map(|v| v.to_string()).collect(),
        numbers: values.into_iter().map(Some).collect(),
    }
}

fn golden(name: &str, got: &str) {
    let path = format!("{}/tests/golden/{name}", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("XETAL_BLESS").is_some() {
        std::fs::write(&path, got).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(got, want, "{name} differs (XETAL_BLESS=1 rewrites it)");
}

#[test]
fn a_matrix_through_its_window() {
    let view = View {
        window: Window {
            top: 0,
            left: 0,
            rows: 3,
            cols: 4,
        },
        ..View::default()
    };
    golden("grid.txt", &render(&numbers(&[5, 6]), &view).unwrap().text);
}

#[test]
fn a_later_page_and_a_window_past_the_end() {
    let page = View {
        window: Window {
            top: 3,
            left: 4,
            rows: 3,
            cols: 4,
        },
        ..View::default()
    };
    let shown = render(&numbers(&[5, 6]), &page).unwrap().text;
    assert!(
        shown.starts_with("rows 3..4 of 5, columns 4..5 of 6\n"),
        "{shown}"
    );
    let past = View {
        window: Window {
            top: 99,
            left: 99,
            rows: 2,
            cols: 2,
        },
        ..View::default()
    };
    let shown = render(&numbers(&[5, 6]), &past).unwrap().text;
    assert!(
        shown.starts_with("rows 4..4 of 5, columns 5..5 of 6\n"),
        "{shown}"
    );
}

#[test]
fn a_vector_is_one_row_and_a_scalar_one_cell() {
    let row = render(&numbers(&[3]), &View::default()).unwrap().text;
    assert_eq!(
        row,
        "rows 0..0 of 1, columns 0..2 of 3\n    0    1  2\n0  -3 -2.5 -2\n"
    );
    let one = render(&numbers(&[]), &View::default()).unwrap().text;
    assert_eq!(one, "rows 0..0 of 1, columns 0..0 of 1\n    0\n0  -3\n");
}

#[test]
fn slices_of_a_rank_three_array_side_by_side() {
    let view = View {
        kind: Kind::Slices,
        axis: 0,
        ..View::default()
    };
    golden(
        "slices.txt",
        &render(&numbers(&[2, 3, 4]), &view).unwrap().text,
    );
}

#[test]
fn slices_along_the_last_axis() {
    let view = View {
        kind: Kind::Slices,
        axis: 2,
        ..View::default()
    };
    let text = render(&numbers(&[2, 3, 2]), &view).unwrap().text;
    assert!(
        text.contains("axis 2 = 0") && text.contains("axis 2 = 1"),
        "{text}"
    );
}

#[test]
fn a_rank_four_array_with_its_first_axis_fixed() {
    let view = View {
        kind: Kind::Slices,
        fixed: vec![1],
        ..View::default()
    };
    let four = render(&numbers(&[2, 2, 2, 2]), &view).unwrap().text;
    let three = render(
        &numbers(&[2, 2, 2, 2]).fix(0, 1).unwrap(),
        &View {
            fixed: vec![],
            ..view
        },
    )
    .unwrap()
    .text;
    assert_eq!(four, three);
}

#[test]
fn the_grid_as_svg_colored_by_magnitude() {
    let view = View {
        window: Window {
            top: 0,
            left: 0,
            rows: 2,
            cols: 3,
        },
        heat: true,
        ..View::default()
    };
    golden("grid.svg", &render(&numbers(&[2, 3]), &view).unwrap().svg);
}

#[test]
fn the_cubes_as_svg_one_slice_highlighted() {
    let view = View {
        kind: Kind::Cubes,
        highlight: 1,
        heat: true,
        ..View::default()
    };
    golden(
        "cubes.svg",
        &render(&numbers(&[2, 2, 3]), &view).unwrap().svg,
    );
}

#[test]
fn slices_want_three_axes() {
    let view = View {
        kind: Kind::Cubes,
        ..View::default()
    };
    let err = render(&numbers(&[2, 3]), &view).unwrap_err();
    assert!(err.contains("wants 3 axes"), "{err}");
    let out = View {
        kind: Kind::Slices,
        fixed: vec![5],
        ..View::default()
    };
    assert!(
        render(&numbers(&[2, 2, 2, 2]), &out)
            .unwrap_err()
            .contains("outside")
    );
}

#[test]
fn colors_by_magnitude() {
    assert_eq!(color(0.0, -1.0, 1.0), "#ffffff");
    assert_eq!(color(1.0, -1.0, 1.0), "#d62728");
    assert_eq!(color(-1.0, -1.0, 1.0), "#1f77b4");
    assert_eq!(color(0.0, 0.0, 2.0), "#ffffff");
}
