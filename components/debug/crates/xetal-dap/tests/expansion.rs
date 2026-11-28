//! A macro call's expansion through the adapter: a stop inside it is
//! a frame in `FILE (expanded)`, a source by reference whose text the
//! `source` request gives; a breakpoint set on that source stops there.

use serde_json::{Value, json};
use xetal_dap::Server;

/// A pipeline macro: each `|>` stage a statement setting `it!`.
const PIPE: &str = r#"## binds: it!
m:p_ipe< := { @ text ->
  body := '{ (h:s_tage _l) c_at _r } r_/ " " c_at text
  "{ @ ->\nit! :=" c_at body c_at "\nit!\n} @"
}

h:s_tage := { c -> c = f_irst "|" ? "\nit! := "; c = f_irst ">" ? ""; c }
"#;

const PROGRAM: &str =
    "\"p:\" u_se< \"P\"\na := 2\nb := @ p:p_ipe< \"a + 1 |> it! * 10 |> it! - 3\"\nb\n";

fn answers(requests: &[Value]) -> Vec<Value> {
    let mut server = Server::default();
    let mut out = Vec::new();
    for (i, r) in requests.iter().enumerate() {
        let mut r = r.clone();
        r["seq"] = json!(i + 1);
        r["type"] = json!("request");
        out.extend(server.handle(&r).0);
    }
    out
}

fn answer<'v>(all: &'v [Value], command: &str) -> &'v Value {
    let found = all
        .iter()
        .find(|m| m["type"] == "response" && m["command"] == command);
    &found.expect("answered")["body"]
}

#[test]
fn a_breakpoint_in_an_expansion_and_its_source() {
    let dir = std::env::temp_dir().join(format!("xetal-dap-exp-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("P.xtlm"), PIPE).unwrap();
    let path = dir.join("t.xtl");
    std::fs::write(&path, PROGRAM).unwrap();
    let path = path.display().to_string();
    let expanded = json!({"name": "t.xtl (expanded)", "sourceReference": 1});
    let all = answers(&[
        json!({"command": "initialize", "arguments": {"adapterID": "xetal"}}),
        json!({"command": "launch", "arguments": {"program": path, "seed": 1}}),
        json!({"command": "setBreakpoints", "arguments": {"source": expanded, "breakpoints": [{"line": 6}]}}),
        json!({"command": "configurationDone"}),
        json!({"command": "stackTrace", "arguments": {"threadId": 1}}),
        json!({"command": "source", "arguments": {"sourceReference": 1}}),
        json!({"command": "evaluate", "arguments": {"expression": "it!"}}),
        json!({"command": "disconnect"}),
    ]);
    std::fs::remove_dir_all(&dir).unwrap();
    let ok = all
        .iter()
        .filter(|m| m["type"] == "response")
        .all(|m| m["success"] == true);
    assert!(ok, "{all:#?}");
    let frame = &answer(&all, "stackTrace")["stackFrames"][0];
    assert_eq!(frame["source"]["name"], "t.xtl (expanded)");
    assert_eq!(frame["source"]["sourceReference"], 1);
    assert_eq!(frame["line"], 6);
    assert!(
        frame["name"].as_str().unwrap().ends_with("(at t.xtl:3)"),
        "{frame}"
    );
    let text = answer(&all, "source")["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(text.lines().nth(5), Some("it! :=  it! - 3"));
    assert_eq!(answer(&all, "evaluate")["result"], "30");
}
