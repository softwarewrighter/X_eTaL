//! The bindings found as a notebook's items run: a page shows
//! `x : Int, shape 2 3` beside `x := 2 3 r_eshape r_ange 6` without
//! running anything extra.

use std::collections::HashMap;

use xetal_core::Item;
use xetal_program::Loaded;
use xetal_step::View;
use xetal_value::{Slot, Value, lookup, printed, settled};

/// The most items a value may have for its printed text to be given.
const SMALL: usize = 64;

/// A name a statement bound, as it was when the statement had run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// The statement that bound it, from 1, as the notebook counts them.
    pub statement: usize,
    pub name: String,
    /// Its type, as `check` gives it.
    pub ty: String,
    /// Its shape (empty for a scalar or a box); None for a tuple or a
    /// function.
    pub shape: Option<Vec<usize>>,
    /// Its value as printed, when it has a shape and at most 64 items.
    pub value: Option<String>,
}

/// The bindings found so far, as the items run.
pub struct Bound {
    types: HashMap<String, String>,
    /// The statement of each item (None for a library's).
    statements: Vec<Option<usize>>,
    started: usize,
    pub found: Vec<Binding>,
}

impl Bound {
    /// A tracker for `loaded` (its text `src`): `types` holds each
    /// name's type as `check` gives it, `ends` each statement's last
    /// line (from 0), in order.
    pub fn new(loaded: &Loaded, src: &str, types: HashMap<String, String>, ends: &[usize]) -> Self {
        let items = &loaded.program.items;
        let statements = items
            .iter()
            .map(|i| statement(loaded, src, i, ends))
            .collect();
        Bound {
            types,
            statements,
            started: 0,
            found: Vec::new(),
        }
    }

    /// An item starts, or the items are done: the one before has run.
    pub fn watch(&mut self, loaded: &Loaded, view: &View<'_, '_>) {
        if let Some(done) = self.started.checked_sub(1) {
            self.record(loaded, done, view);
        }
        self.started += 1;
    }

    fn record(&mut self, loaded: &Loaded, item: usize, view: &View<'_, '_>) {
        let name = match loaded.program.items.get(item) {
            Some(Item::Def { name, .. } | Item::Let { name, .. } | Item::Set { name, .. }) => name,
            _ => return,
        };
        let Some(Some(statement)) = self.statements.get(item).copied() else {
            return;
        };
        if name == "_" || name.starts_with('%') {
            return;
        }
        let slot = || lookup(view.env, name).map(|s| s.borrow().clone());
        let value = match view.globals.get(name.as_str()) {
            Some(v) => Some(v.clone()),
            None => slot().and_then(|s| {
                if let Slot::Value(v) = s {
                    Some(v)
                } else {
                    None
                }
            }),
        };
        if let Some(v) = value {
            let ty = self.types.get(name.as_str()).cloned().unwrap_or_default();
            self.found.push(describe(statement, name, ty, &v));
        }
    }
}

/// The statement (from 1) an item of the program's own file ends in.
fn statement(loaded: &Loaded, src: &str, item: &Item, ends: &[usize]) -> Option<usize> {
    let span = match item {
        Item::Def { value, .. } | Item::Let { value, .. } | Item::Set { value, .. } => value.span,
        Item::Eval(e) => e.span,
    };
    let at = loaded.sources.locate(span.end.max(1) - 1);
    let line = src[..at.offset.min(src.len())].matches('\n').count();
    let k = ends.iter().position(|&end| end >= line)?;
    (at.index == 0).then_some(k + 1)
}

fn describe(statement: usize, name: &str, ty: String, v: &Value<'_>) -> Binding {
    let shape = shape(v);
    let small = shape
        .as_ref()
        .is_some_and(|s| s.iter().product::<usize>() <= SMALL);
    Binding {
        statement,
        name: name.to_string(),
        ty,
        value: small.then(|| printed(&settled(v))),
        shape,
    }
}

/// A value's shape, read without making a range's items.
fn shape(v: &Value<'_>) -> Option<Vec<usize>> {
    match v {
        Value::Array(a) => Some(a.shape().to_vec()),
        Value::Range(p) => Some(vec![p.count()]),
        Value::View(_) => shape(&settled(v)),
        Value::Int(_) | Value::Float(_) | Value::Bool(_) | Value::Char(_) | Value::Byte(_) => {
            Some(Vec::new())
        }
        Value::Tag(..) | Value::Boxed(_) => Some(Vec::new()),
        _ => None,
    }
}
