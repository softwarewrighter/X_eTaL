//! The canonical writer and the reader agree (XN5): every value written
//! reads back as itself; and no input makes the reader panic.

use proptest::prelude::*;
use xetal_xtln::{Array, Atom, Data, Document, Entry, Ty, read, write};

/// Items of one scalar type.
fn scalar_items(ty: Ty, n: usize) -> BoxedStrategy<Vec<Atom>> {
    match ty {
        Ty::Int => prop::collection::vec((i64::MIN + 1..=i64::MAX).prop_map(Atom::Int), n).boxed(),
        Ty::Float => prop::collection::vec((-1e12f64..1e12).prop_map(Atom::Float), n).boxed(),
        Ty::Bool => prop::collection::vec(any::<bool>().prop_map(Atom::Bool), n).boxed(),
        _ => prop::collection::vec(character().prop_map(Atom::Char), n).boxed(),
    }
}

/// A character the writer writes: printable ASCII mostly, the escaped
/// ones, and glyphs written as themselves.
fn character() -> impl Strategy<Value = char> {
    prop_oneof![
        8 => prop::char::range(' ', '~'),
        1 => prop::sample::select(vec!['\t', '\n', '\u{2373}', '\u{2190}', '\u{203F}', '\u{e9}', '\u{1F600}']),
    ]
}

fn scalar_ty() -> impl Strategy<Value = Ty> {
    prop_oneof![
        Just(Ty::Int),
        Just(Ty::Float),
        Just(Ty::Bool),
        Just(Ty::Char)
    ]
}

/// An array of a scalar type: a vector or a matrix, maybe empty.
fn array() -> impl Strategy<Value = Data> {
    (scalar_ty(), prop::collection::vec(0usize..4, 1..3)).prop_flat_map(|(ty, shape)| {
        let n = shape.iter().product();
        scalar_items(ty.clone(), n).prop_map(move |items| {
            Data::Array(Array {
                ty: ty.clone(),
                shape: shape.clone(),
                items,
            })
        })
    })
}

/// Any value: scalars, arrays, boxes of arrays, tuples, nested.
fn value() -> impl Strategy<Value = Data> {
    let leaf = prop_oneof![
        scalar_ty()
            .prop_flat_map(|t| scalar_items(t, 1).prop_map(|mut v| Data::Scalar(v.remove(0)))),
        array(),
    ];
    leaf.prop_recursive(3, 24, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 2..4).prop_map(Data::Tuple),
            array().prop_map(|a| Data::Scalar(Atom::Box(Box::new(a)))),
            prop::collection::vec(array(), 1..4).prop_filter_map("one type", boxes),
        ]
    })
}

/// A vector of boxes of `arrays`, when they share a type.
fn boxes(arrays: Vec<Data>) -> Option<Data> {
    let ty = arrays[0].ty();
    if arrays.iter().any(|a| a.ty() != ty) {
        return None;
    }
    let items = arrays.into_iter().map(|a| Atom::Box(Box::new(a))).collect();
    Some(Data::Array(Array::vector(Ty::Box(Box::new(ty)), items)))
}

fn document() -> impl Strategy<Value = Document> {
    let doc = prop::collection::vec("[a-z ,.]{0,20}", 0..3);
    let entry = (doc.clone(), value()).prop_map(|(doc, value)| (doc, value));
    (doc, prop::collection::vec(entry, 0..5)).prop_map(|(doc, es)| Document {
        doc: doc
            .into_iter()
            .map(|s: String| s.trim_end().to_string())
            .collect(),
        entries: es
            .into_iter()
            .enumerate()
            .map(|(i, (doc, value))| Entry {
                name: format!("e{i}"),
                doc: doc
                    .into_iter()
                    .map(|s: String| s.trim_end().to_string())
                    .collect(),
                value,
            })
            .collect(),
    })
}

proptest! {
    #[test]
    fn read_of_write_is_the_value(doc in document()) {
        let text = write(&doc).expect("written");
        let back = read(&text).unwrap_or_else(|e| panic!("{text}\n{e} at line {}", e.line(&text)));
        prop_assert_eq!(back, doc, "{}", text);
    }

    #[test]
    fn no_input_panics(src in "[ -~\n]{0,200}") {
        let _ = read(&src);
    }

    #[test]
    fn no_mutation_of_a_good_file_panics(doc in document(), at in any::<prop::sample::Index>(), b in prop::sample::select(b"()=,\" r_eshape-.0eE\n;#".to_vec())) {
        let mut text = write(&doc).expect("written").into_bytes();
        if !text.is_empty() {
            let i = at.index(text.len());
            text[i] = b;
        }
        let _ = read(&String::from_utf8_lossy(&text));
    }
}
