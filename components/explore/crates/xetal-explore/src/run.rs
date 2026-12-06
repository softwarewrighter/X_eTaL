//! One run, a transition at a time: a node's value is the first value
//! returned once the stack is back at the depth it was evaluated at.

use std::collections::HashMap;

use xetal_arith::Rng;
use xetal_base::{Diagnostic, NodeId};
use xetal_step::{Control, Machine, Status};
use xetal_value::Value;

use crate::{Exploration, Node};

/// Load, check and run `src` (named `name`) for at most `budget`
/// transitions, recording each written node's value.
pub fn explore(name: &str, src: &str, budget: usize) -> Exploration {
    let mut loaded = match xetal_program::load(name, src) {
        Ok(l) => l,
        Err(e) => return failed(e),
    };
    let types = match xetal_types::node_types(&loaded.program) {
        Ok(t) => t,
        Err(e) => return failed(e),
    };
    if let Err(e) = xetal_types::check_program(&mut loaded.program) {
        return failed(e);
    }
    let (nodes, index) = crate::tree::nodes(&loaded.program, (&loaded.sources, &types), name);
    let mut found = Exploration {
        nodes,
        ..Exploration::default()
    };
    let mut out = Vec::new();
    {
        let mut machine = Machine::new(&loaded.program, &mut out, Rng::seeded(1));
        stepped(&mut machine, &index, budget, &mut found);
    }
    found.output = String::from_utf8_lossy(&out).into_owned();
    found
}

fn failed(e: Diagnostic) -> Exploration {
    Exploration {
        error: Some(e),
        ..Exploration::default()
    }
}

/// Step `machine` until it ends, waits, fails or spends `budget`.
fn stepped(
    machine: &mut Machine,
    index: &HashMap<NodeId, usize>,
    budget: usize,
    found: &mut Exploration,
) {
    let mut pending: Vec<(NodeId, usize)> = Vec::new();
    for _ in 0..budget {
        watched(machine, index, &mut pending, &mut found.nodes);
        found.steps += 1;
        match machine.run(1) {
            Ok(Status::Done) => {
                found.complete = true;
                return;
            }
            Ok(Status::Running) => {}
            Ok(_) => return,
            Err(e) => {
                found.error = Some(e);
                return;
            }
        }
    }
}

/// Before a transition: a node about to be evaluated is pending at the
/// stack's depth; a value returned at a depth is its pending nodes'.
fn watched(
    machine: &Machine,
    index: &HashMap<NodeId, usize>,
    pending: &mut Vec<(NodeId, usize)>,
    nodes: &mut [Node],
) {
    let view = machine.view();
    let depth = view.stack.len();
    // Frames unwound by an error, or by a value that left them, are gone.
    pending.retain(|&(_, d)| d <= depth);
    match view.control {
        Some(Control::Eval(e, _)) => pending.push((e.id, depth)),
        Some(Control::Return(v)) => {
            while let Some(&(id, _)) = pending.last().filter(|p| p.1 == depth) {
                if let Some(&i) = index.get(&id) {
                    record(&mut nodes[i], v);
                }
                pending.pop();
            }
        }
        None => {}
    }
}

/// Ranges this long or shorter are summarized as the arrays they
/// stand for; a longer one is not built just to be shown.
const SHOWN_RANGE: usize = 100_000;

/// A node's run counted, and its first value kept.
fn record(node: &mut Node, v: &Value) {
    node.runs += 1;
    if node.value.is_some() {
        return;
    }
    let shown = match v {
        Value::Range(p) if p.count() <= SHOWN_RANGE => Value::Array(xetal_value::as_array(v)),
        Value::View(_) => Value::Array(xetal_value::as_array(v)),
        other => other.clone(),
    };
    node.value = Some(xetal_inspect::summary(&shown));
    node.type_name = Some(xetal_inspect::type_name(&shown));
    node.shape = Some(match v {
        Value::Array(a) => a.shape().to_vec(),
        Value::Range(p) => vec![p.count()],
        Value::View(w) => vec![w.len()],
        _ => Vec::new(),
    });
}
