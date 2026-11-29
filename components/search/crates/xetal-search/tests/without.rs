//! `w_ithout` (B22): the hashed path and the compared path agree, cells
//! with no items do not panic, and a long vector is quick (ask G10).

use std::rc::Rc;

use xetal_array::Array;
use xetal_base::Span;
use xetal_search::call;
use xetal_value::Value;

fn shaped(shape: Vec<usize>, items: Vec<Value<'static>>) -> Value<'static> {
    Value::Array(Rc::new(Array::new(shape, items).unwrap()))
}

fn ints(v: &[i64]) -> Vec<Value<'static>> {
    v.iter().map(|i| Value::Int(*i)).collect()
}

fn without(x: Value<'static>, y: Value<'static>) -> (Vec<usize>, Vec<Value<'static>>) {
    let got = call("w_ithout", &[x, y], Span::default()).unwrap().unwrap();
    let Value::Array(a) = got else {
        panic!("{got}")
    };
    (a.shape().to_vec(), a.data().to_vec())
}

#[test]
fn mixed_numbers_compare_like_equals() {
    // A Float beside a big Int takes the compared path; 2.0 = 2 holds.
    let x = vec![Value::Float(2.0), Value::Int(1 << 60), Value::Int(5)];
    let y = shaped(vec![2], ints(&[2, 1 << 60]));
    let (shape, data) = without(shaped(vec![3], x), y);
    assert_eq!(shape, vec![1]);
    assert!(matches!(data[..], [Value::Int(5)]), "{data:?}");
}

#[test]
fn cells_of_no_items_do_not_panic() {
    let x = shaped(vec![3, 0], vec![]);
    let (shape, _) = without(x.clone(), shaped(vec![1, 0], vec![]));
    assert_eq!(shape, vec![0, 0]);
    let (shape, _) = without(x, shaped(vec![0, 0], vec![]));
    assert_eq!(shape, vec![3, 0]);
}

#[test]
fn a_long_vector_is_quick() {
    let n = 200_000;
    let x = shaped(vec![n], ints(&(0..n as i64).collect::<Vec<_>>()));
    let y = shaped(
        vec![n / 2],
        ints(&(0..n as i64).step_by(2).collect::<Vec<_>>()),
    );
    let start = std::time::Instant::now();
    let (shape, _) = without(x, y);
    assert_eq!(shape, vec![n / 2]);
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
