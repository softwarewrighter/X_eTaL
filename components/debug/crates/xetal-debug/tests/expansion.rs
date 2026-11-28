//! Debugging expanded code (docs/debugger-plan.md section 4): a macro
//! call's expansion is a source of its own, `FILE (expanded)`, with
//! breakpoints and stops there; a stop inside it is placed at the call
//! in the written file too. A pipeline's stages are statements of the
//! expansion, so stepping stops at each with its value; an Equations
//! call (X_eTaL-libraries, vendor/libraries) is stepped the same way.

use std::fs;
use std::path::PathBuf;

use xetal_debug::{Debugger, Reason, Stop};

/// A pipeline: stages separated by `|>`, each a statement of the
/// expansion setting `it!`; the last stage's value is the pipeline's.
const PIPE: &str = r#"## binds: it!
m:p_ipe< := { @ text ->
  body := '{ (h:s_tage _l) c_at _r } r_/ " " c_at text
  "{ @ ->\nit! :=" c_at body c_at "\nit!\n} @"
}

h:s_tage := { c -> c = f_irst "|" ? "\nit! := "; c = f_irst ">" ? ""; c }
"#;

const PROGRAM: &str = r#""p:" u_se< "P"
a := 2
b := @ p:p_ipe< "a + 1 |> it! * 10 |> it! - 3"
b"#;

/// A directory of this test's own holding `files`, with `t.xtl`.
fn dir(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xetal-debug-exp-{}-{test}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (name, text) in files {
        fs::write(dir.join(name), text).unwrap();
    }
    dir
}

/// Load `src` as `t.xtl` in `dir` and run `drive` on a session.
fn session<T>(dir: &PathBuf, src: &str, drive: impl FnOnce(&mut Debugger) -> T) -> T {
    let file = dir.join("t.xtl");
    let name = file.to_str().unwrap().to_string();
    let mut loaded = xetal_program::load(&name, src).expect("loads");
    xetal_types::check_program(&mut loaded.program).expect("checks");
    let mut out = Vec::new();
    let got = {
        let mut dbg = Debugger::new(&loaded.program, &loaded.sources, &mut out, 1);
        drive(&mut dbg)
    };
    fs::remove_dir_all(dir).unwrap();
    got
}

/// Each stop's written line and its line in the expansion.
fn places(stops: &[Stop]) -> Vec<(usize, Option<usize>)> {
    let at = |s: &Stop| s.place.as_ref().map(|p| (p.line, p.expanded.map(|e| e.0)));
    stops.iter().filter_map(at).collect()
}

#[test]
fn the_expansion_is_a_source_of_its_own() {
    let d = dir("source", &[("P.xtlm", PIPE)]);
    let name = d.join("t.xtl").to_str().unwrap().to_string();
    let (e, again) = session(&d, PROGRAM, |dbg| {
        let e = dbg.expansion(&name).expect("expanded");
        (e.clone(), dbg.expansion_numbered(e.reference))
    });
    assert_eq!(e.name, format!("{name} (expanded)"));
    assert_eq!(again.as_ref(), Some(&e), "found again by its number");
    let lines: Vec<&str> = e.text.lines().collect();
    assert_eq!(lines[3], "it! := a + 1 ");
    assert_eq!(lines[5], "it! :=  it! - 3");
}

#[test]
fn stepping_a_pipeline_stops_at_each_stage_placed_at_the_call() {
    let d = dir("stages", &[("P.xtlm", PIPE)]);
    let stops = session(&d, PROGRAM, |dbg| {
        let mut s = vec![dbg.start(), dbg.step_over()];
        for _ in 0..4 {
            s.push(dbg.step_in());
        }
        s
    });
    // a, then b's statement, then each stage inside the expansion (its
    // lines 4 to 6, then 7 for the result), all written on line 3.
    let got = places(&stops);
    assert_eq!(got[0], (2, None));
    assert_eq!(got[1].0, 3);
    let inside: Vec<_> = got[2..].to_vec();
    assert_eq!(
        inside,
        [(3, Some(4)), (3, Some(5)), (3, Some(6)), (3, Some(7))]
    );
}

#[test]
fn a_breakpoint_in_the_expansion_stops_there_with_the_stage_value() {
    let d = dir("break", &[("P.xtlm", PIPE)]);
    let name = d.join("t.xtl").to_str().unwrap().to_string();
    let (stop, it) = session(&d, PROGRAM, |dbg| {
        dbg.set_breakpoints(&format!("{name} (expanded)"), &[6]);
        dbg.start();
        let stop = dbg.resume();
        let it = dbg.evaluate("it!").map(|v| v.value);
        (stop, it)
    });
    assert_eq!(stop.reason, Reason::Breakpoint);
    assert_eq!(places(std::slice::from_ref(&stop)), [(3, Some(6))]);
    assert_eq!(
        it.as_deref(),
        Ok("30"),
        "the second stage's value, before the third"
    );
}

#[test]
fn a_breakpoint_on_the_written_line_still_stops_at_the_call() {
    let d = dir("written", &[("P.xtlm", PIPE)]);
    let name = d.join("t.xtl").to_str().unwrap().to_string();
    let stop = session(&d, PROGRAM, |dbg| {
        dbg.set_breakpoints(&name, &[3]);
        dbg.start();
        dbg.resume()
    });
    // The value bound to b is the expansion's (its line 3), written at
    // the call on line 3.
    assert_eq!(stop.reason, Reason::Breakpoint);
    assert_eq!(places(std::slice::from_ref(&stop)), [(3, Some(3))]);
}

/// X_eTaL-libraries' collection, as vendored.
fn libraries() -> Vec<(String, String)> {
    let libs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../vendor/libraries/libs");
    fs::read_dir(libs)
        .unwrap()
        .filter_map(|e| {
            let p = e.ok()?.path();
            let name = p.file_name()?.to_str()?.to_string();
            name.contains(".xtl")
                .then(|| (name, fs::read_to_string(&p).unwrap()))
        })
        .collect()
}

#[test]
fn an_equation_is_stepped_inside_its_expansion() {
    let libs = libraries();
    let files: Vec<(&str, &str)> = libs.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let d = dir("equations", &files);
    let src =
        "\"e:\" u_se< \"Equations\"\nx := 1 2 3\ny := \"Y[i] | 3\" e:e_q< \"x[i] * 2 + 1\"\ny";
    let (stops, y) = session(&d, src, |dbg| {
        let mut s = vec![dbg.start(), dbg.step_over()];
        while s.len() < 6 {
            s.push(dbg.step_in());
        }
        while s
            .last()
            .unwrap()
            .place
            .as_ref()
            .is_some_and(|p| p.line == 3)
        {
            s.push(dbg.step_over());
        }
        let y = dbg.evaluate("y").map(|v| v.value);
        (s, y)
    });
    let got = places(&stops);
    assert!(
        got.iter().any(|(line, e)| *line == 3 && e.is_some()),
        "a stop inside the equation's expansion, placed at its call: {got:?}"
    );
    assert_eq!(y.as_deref(), Ok("Int 3: 3 5 7"));
}
