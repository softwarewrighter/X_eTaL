//! Data to runtime values and back, and what an example says
//! (`[]X_GET`, `[]X_PUT`).

use xetal_xtln::read;
use xetal_xtln_value::{example_ty, from_value, same_names, to_value};

fn fixture(name: &str) -> String {
    let path = format!(
        "{}/../../../../demos/xtln/cases/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn every_entry_comes_back_from_its_value() {
    for file in ["settings.xtln", "forms.xtln"] {
        let doc = read(&fixture(file)).expect("reads");
        for e in &doc.entries {
            let v = to_value(&e.value);
            assert_eq!(
                from_value(&v, &e.value.ty()).as_ref(),
                Ok(&e.value),
                "{file}: {}",
                e.name
            );
            assert_eq!(same_names(&v, &e.value), Ok(()), "{file}: {}", e.name);
        }
    }
}

#[test]
fn a_value_tells_its_type_unless_an_empty_array_hides_it() {
    let doc = read(&fixture("forms.xtln")).expect("reads");
    for e in &doc.entries {
        let told = example_ty(&to_value(&e.value));
        match e.name.as_str() {
            "none" | "nofloats" => assert!(told.is_err(), "{}: {told:?}", e.name),
            _ => assert_eq!(told, Ok(e.value.ty()), "{}", e.name),
        }
    }
}

#[test]
fn a_field_named_otherwise_is_named_in_the_error() {
    let file = read("db := ((\"host\", \"x\"), (\"port\", 1))").expect("reads");
    let example = read("db := ((\"host\", \"\"), (\"prt\", 0))").expect("reads");
    let got = same_names(&to_value(&example.entries[0].value), &file.entries[0].value);
    assert_eq!(
        got,
        Err("the field `port` where the example has `prt`".to_string())
    );
}

#[test]
fn a_value_of_another_type_is_refused() {
    let doc = read("x := 1 2 3\nt := (1, \"ab\")").expect("reads");
    let v = to_value(&doc.entries[0].value);
    assert!(from_value(&v, &xetal_xtln_value::Ty::Char).is_err());
    let t = to_value(&doc.entries[1].value);
    assert!(from_value(&t, &doc.entries[0].value.ty()).is_err());
}
