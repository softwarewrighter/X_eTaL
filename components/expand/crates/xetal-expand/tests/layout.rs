//! An expansion is laid out (D159) only when the layout is the same
//! program: a layout that does not parse where the macro's text did is
//! dropped for the text as written (ask M21), and a long lambda whose
//! parameters the reflow breaks still compiles.

use xetal_base::Diagnostic;
use xetal_expand::{Contract, MacroCall, Macros, Mapped, Uses, expand_with, kept_layout};

#[test]
fn a_layout_that_does_not_parse_is_dropped() {
    let written = Mapped::new("u:f_ := { (a, b) -> a + b }");
    let broken = Mapped::new("u:f_ := { (a, b)\n  -> a + b }");
    assert_eq!(kept_layout(&written, broken).text(), written.text());
}

#[test]
fn a_layout_that_parses_is_kept() {
    let written = Mapped::new("x := (1, 2, 3)");
    let laid = Mapped::new("x := (1, 2,\n  3)");
    assert_eq!(kept_layout(&written, laid.clone()).text(), laid.text());
}

#[test]
fn text_that_did_not_parse_is_left_to_the_parser() {
    let written = Mapped::new("x := (1, 2");
    let laid = Mapped::new("x := (1,\n  2");
    assert_eq!(kept_layout(&written, laid.clone()).text(), laid.text());
}

/// `x:s_tep<` writes one long lambda whose parameters are a tuple of
/// `n` names, as X_eTaL-ML's Net writes a training step.
struct Step;

impl Macros for Step {
    fn run(&self, call: &MacroCall) -> Result<String, Diagnostic> {
        let n: usize = call
            .right
            .unwrap_or("0")
            .trim_matches('"')
            .parse()
            .unwrap_or(0);
        let names: Vec<String> = (1..=n).map(|i| format!("weight{i}")).collect();
        Ok(format!(
            "u:s_tep := {{ ({}) -> {} }}",
            names.join(", "),
            names.join(" + ")
        ))
    }

    /// It reads a count, not code it copies.
    fn contract(&self, _call: &MacroCall) -> Contract {
        Contract {
            uses: Uses::Parsed,
            ..Contract::default()
        }
    }
}

#[test]
fn a_long_parameter_tuple_expands_to_a_program_that_parses() {
    let out = expand_with("@ x:s_tep< \"13\"\n", &Step).unwrap();
    // Laid out, with a break inside the parameters' ( ): the parser
    // takes it (S2), so the layout stands rather than the one line.
    let head = out.text().split("->").next().unwrap_or_default();
    assert!(
        head.contains('\n'),
        "not broken in the parameters:\n{}",
        out.text()
    );
    let parsed = xetal_syntax::parse_body(out.text());
    assert!(parsed.is_ok(), "{}\n{parsed:?}", out.text());
}
