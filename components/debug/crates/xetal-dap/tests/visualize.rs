//! `xetal/visualize`: a variable or an expression drawn as a grid,
//! slices or cubes, as text and SVG; the SVG written out on request;
//! a view that does not fit the value refused.

use serde_json::{Value, json};
use xetal_dap::Server;

const PROGRAM: &str = "m := 3 4 r_eshape r_ange 12\nc := 2 2 3 r_eshape r_ange 12\nm\n";

fn answers(path: &str, asks: &[Value]) -> Vec<Value> {
    let mut requests = vec![
        json!({"command": "initialize", "arguments": {"adapterID": "xetal"}}),
        json!({"command": "launch", "arguments": {"program": path, "seed": 1}}),
        json!({"command": "setBreakpoints", "arguments": {"source": {"path": path}, "breakpoints": [{"line": 3}]}}),
        json!({"command": "configurationDone"}),
    ];
    requests.extend(asks.iter().cloned());
    let mut server = Server::default();
    let mut out = Vec::new();
    for (i, r) in requests.iter().enumerate() {
        let mut r = r.clone();
        (r["seq"], r["type"]) = (json!(i + 1), json!("request"));
        out.extend(server.handle(&r).0);
    }
    out.into_iter()
        .filter(|m| m["command"] == "xetal/visualize")
        .collect()
}

fn ask(args: Value) -> Value {
    json!({"command": "xetal/visualize", "arguments": args})
}

#[test]
fn values_drawn_as_grid_slices_and_cubes() {
    let path = std::env::temp_dir().join(format!("xetal-dap-view-{}.xtl", std::process::id()));
    std::fs::write(&path, PROGRAM).unwrap();
    let path = path.display().to_string();
    let got = answers(
        &path,
        &[
            ask(json!({"expression": "m", "rows": 2, "cols": 3})),
            ask(json!({"expression": "c", "view": "slices", "axis": 0})),
            ask(json!({"expression": "c", "view": "cubes", "heat": true, "file": true})),
            ask(json!({"expression": "m", "view": "cubes"})),
            ask(json!({"expression": "m", "view": "spiral"})),
        ],
    );
    let _ = std::fs::remove_file(&path);
    let body = |i: usize| &got[i]["body"];
    assert_eq!(
        body(0)["text"],
        "rows 0..1 of 3, columns 0..2 of 4\n   0 1 2\n0  1 2 3\n1  5 6 7\n"
    );
    assert!(body(0)["svg"].as_str().unwrap().starts_with("<svg"));
    assert!(body(1)["text"].as_str().unwrap().contains("axis 0 = 1"));
    let written = body(2)["path"].as_str().expect("written");
    assert_eq!(
        std::fs::read_to_string(written).unwrap(),
        body(2)["svg"].as_str().unwrap()
    );
    let _ = std::fs::remove_file(written);
    assert_eq!(got[3]["success"], false);
    assert!(got[3]["message"].as_str().unwrap().contains("wants 3 axes"));
    assert!(
        got[4]["message"]
            .as_str()
            .unwrap()
            .contains("no view named spiral")
    );
}
