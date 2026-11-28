//! `xetal/visualize`, the array viewer's request (docs/debugging.md):
//! a variable (by its `variablesReference`) or an expression drawn as a
//! grid, slices or cubes; the answer holds the text and the SVG, and
//! with `file` the SVG is also written out and its path given, for a
//! client that cannot show SVG itself.

use serde_json::{Value, json};
use xetal_arrayview::{Kind, View, Window};
use xetal_debug::Debugger;

/// The view asked for, then drawn.
pub(crate) fn visualize(dbg: &mut Debugger, args: &Value) -> Result<Value, String> {
    let id = match args["expression"].as_str() {
        Some(text) => dbg.evaluate(text)?.id,
        None => args["variablesReference"].as_u64().unwrap_or(0) as usize,
    };
    let shown = dbg.visualize(id, &view(args)?)?;
    let mut body = json!({"text": shown.text, "svg": shown.svg});
    if args["file"].as_bool() == Some(true) {
        let path = std::env::temp_dir().join(format!("xetal-view-{}-{id}.svg", std::process::id()));
        std::fs::write(&path, &shown.svg).map_err(|e| e.to_string())?;
        body["path"] = json!(path.display().to_string());
    }
    Ok(body)
}

/// `view` (grid, slices or cubes), `axis`, `highlight`, `heat`, the
/// window (`top`, `left`, `rows`, `cols`) and `fixed` (an index for
/// each leading axis beyond the view's rank).
fn view(args: &Value) -> Result<View, String> {
    let n = |key: &str, or: usize| args[key].as_u64().map_or(or, |v| v as usize);
    let kind = match args["view"].as_str().unwrap_or("grid") {
        "grid" => Kind::Grid,
        "slices" => Kind::Slices,
        "cubes" => Kind::Cubes,
        other => return Err(format!("no view named {other} (grid, slices or cubes)")),
    };
    let fixed = args["fixed"].as_array().into_iter().flatten();
    Ok(View {
        kind,
        window: Window {
            top: n("top", 0),
            left: n("left", 0),
            rows: n("rows", 20),
            cols: n("cols", 10),
        },
        axis: n("axis", 0),
        highlight: n("highlight", 0),
        heat: args["heat"].as_bool().unwrap_or(false),
        fixed: fixed
            .filter_map(Value::as_u64)
            .map(|v| v as usize)
            .collect(),
    })
}
