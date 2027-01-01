//! `[]R_UN` (QD12): a command's status, output and errors; its input.

use std::rc::Rc;

use xetal_base::Span;
use xetal_value::{Value, text};

fn words<'a>(words: &[&str]) -> Value<'a> {
    let boxed = words.iter().map(|w| Value::Boxed(Rc::new(text(w))));
    xetal_value::to_value(xetal_array::Array::vector(boxed.collect()))
}

fn run<'a>(input: Value<'a>, command: &[&str]) -> Result<Value<'a>, String> {
    let args = [input, words(command)];
    xetal_process::call("[]R_UN", &args, Span::default())
        .expect("[]R_UN is a command built-in")
        .map_err(|d| d.code.to_string())
}

fn parts(v: Value<'_>) -> (String, String, String) {
    let Value::Tuple(parts) = v else {
        panic!("a tuple, got {v}")
    };
    (
        parts[0].to_string(),
        parts[1].to_string(),
        parts[2].to_string(),
    )
}

#[test]
fn a_status_that_is_not_zero_is_a_value() {
    let (status, output, errors) =
        parts(run(Value::Unit, &["sh", "-c", "echo out; echo err >&2; exit 4"]).unwrap());
    assert_eq!(
        (status.as_str(), output.as_str(), errors.as_str()),
        ("4", "out\n", "err\n")
    );
}

#[test]
fn a_text_on_the_left_is_the_standard_input() {
    let (_, output, _) = parts(run(text("fed"), &["cat"]).unwrap());
    assert_eq!(output, "fed");
}

#[test]
fn a_command_that_ignores_a_long_input_still_ends() {
    let long = "x".repeat(1 << 20);
    let (status, _, _) = parts(run(text(&long), &["true"]).unwrap());
    assert_eq!(status, "0");
}

#[test]
fn a_long_output_with_input_does_not_block() {
    let long = "line\n".repeat(1 << 17);
    let (_, output, _) = parts(run(text(&long), &["cat"]).unwrap());
    assert_eq!(output.len(), long.len());
}

#[test]
fn what_cannot_start_and_what_names_no_program_are_errors() {
    assert_eq!(
        run(Value::Unit, &["no-such-command-xetal"]).unwrap_err(),
        "run-failed"
    );
    assert_eq!(run(Value::Unit, &[]).unwrap_err(), "domain");
    assert_eq!(run(Value::Unit, &[""]).unwrap_err(), "domain");
}

#[test]
fn output_that_is_not_utf8_is_an_error() {
    let bad = run(Value::Unit, &["sh", "-c", "printf '\\377'"]);
    assert_eq!(bad.unwrap_err(), "run-output");
}
