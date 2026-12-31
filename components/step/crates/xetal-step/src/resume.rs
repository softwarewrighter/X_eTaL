//! Giving a value to the frame on top of the stack: the top level's
//! items, bindings, guards and arrays here; application in `apply`.

use std::rc::Rc;

use xetal_array::Array;
use xetal_base::Diagnostic;
use xetal_core::Item;
use xetal_value::{Slot, Value, extend};

use crate::machine::{Machine, Status};
use xetal_frame::err;
use xetal_frame::{Control, Kont, Wants};

impl<'a> Machine<'a, '_> {
    /// The frame on top takes `v`; `None` when the program has finished.
    pub(crate) fn resume(&mut self, v: Value<'a>) -> Result<Option<Control<'a>>, Diagnostic> {
        let Some(k) = self.state.stack.pop() else {
            return Err(Diagnostic::new(
                "internal",
                "a value with nothing waiting for it",
            ));
        };
        Ok(Some(match k {
            Kont::Items { next } => return self.item(next),
            Kont::Def { name } => {
                self.state.globals.insert(name.to_string(), v);
                Control::Return(Value::Unit)
            }
            Kont::Show { span } => self.show(&v, span)?,
            Kont::Assign {
                slot,
                env,
                body,
                update,
            } => {
                self.state.record(&slot);
                xetal_own::assign(&slot, update, v, self.out, &mut self.state.rng)?;
                self.then(body, env)
            }
            k @ (Kont::Bind { .. }
            | Kont::Choose { .. }
            | Kont::Array { .. }
            | Kont::Part { .. }) => self.resume_local(k, v)?,
            Kont::Axes { axes, arity, span } => Control::Return(self.axes(axes, arity, v, span)?),
            k @ (Kont::Trap { .. }
            | Kont::Handling { .. }
            | Kont::Ensure { .. }
            | Kont::Cleaning { .. }
            | Kont::Continuing { .. }) => {
                return self.resume_trap(k, v);
            }
            other => self.resume_app(other, v)?,
        }))
    }

    /// The frames of bindings, guards and arrays take their value.
    fn resume_local(&mut self, k: Kont<'a>, v: Value<'a>) -> Result<Control<'a>, Diagnostic> {
        Ok(match k {
            Kont::Bind {
                name,
                env,
                inner,
                knot,
                body,
            } => {
                let bound = match inner {
                    Some(inner) => {
                        if let Some(slot) = xetal_value::lookup(&inner, name) {
                            self.state.record(&slot);
                            *slot.borrow_mut() = Slot::Value(v);
                        }
                        inner
                    }
                    None if knot => xetal_value::knot(&env, name, v),
                    None => extend(&env, name, Slot::Value(v)),
                };
                self.then(body, bound)
            }
            Kont::Choose {
                then,
                other,
                env,
                span,
            } => {
                let branch = [other, then][usize::from(xetal_range::guard(v, span)?)];
                Control::Eval(branch, env)
            }
            Kont::Array {
                items,
                tuple,
                left,
                done,
                env,
            } => self.array((items, tuple), left, done, env, v)?,
            Kont::Part { index, span } => match v {
                Value::Tuple(parts) if index < parts.len() => {
                    Control::Return(xetal_own::part(parts, index))
                }
                _ => return Err(err("internal", span, "a pattern's value is not a tuple")),
            },
            _ => return Err(Diagnostic::new("internal", "a frame out of place")),
        })
    }

    /// One more array item in hand (right to left): the next, or the array.
    fn array(
        &mut self,
        (items, tuple): (&'a [xetal_core::Expr], bool),
        left: usize,
        mut done: Vec<Value<'a>>,
        env: xetal_value::Env<'a>,
        v: Value<'a>,
    ) -> Result<Control<'a>, Diagnostic> {
        let v = if tuple {
            v
        } else {
            xetal_range::dense_one(v, items[left].span)?
        };
        done.push(v);
        if left == 0 {
            done.reverse();
            return Ok(Control::Return(if tuple {
                Value::Tuple(done.into())
            } else {
                Value::Array(Rc::new(Array::vector(done)))
            }));
        }
        let next = &items[left - 1];
        let k = Kont::Array {
            items,
            tuple,
            left: left - 1,
            done,
            env: env.clone(),
        };
        self.state.stack.push(k);
        Ok(Control::Eval(next, env))
    }

    /// After a binding: its body, or at the top level the next item
    /// with the new bindings.
    fn then(
        &mut self,
        body: Option<&'a xetal_core::Expr>,
        env: xetal_value::Env<'a>,
    ) -> Control<'a> {
        match body {
            Some(body) => Control::Eval(body, env),
            None => {
                self.state.env = env;
                Control::Return(Value::Unit)
            }
        }
    }

    /// Start the item `next`, or finish when there is none.
    fn item(&mut self, next: usize) -> Result<Option<Control<'a>>, Diagnostic> {
        let program = self.program;
        let item = program.items.get(next);
        let span = item.map(|item| match item {
            Item::Def { value, .. } | Item::Let { value, .. } | Item::Set { value, .. } => {
                value.span
            }
            Item::Eval(e) => e.span,
        });
        if let Some(hook) = self.watch.take() {
            hook(span, &self.view());
            self.watch = Some(hook);
        }
        let (Some(item), Some(span)) = (item, span) else {
            return Ok(None);
        };
        self.state.stack.push(Kont::Items { next: next + 1 });
        let env = self.state.env.clone();
        if let Some(hook) = self.before.as_mut() {
            hook(span);
        }
        Ok(Some(match item {
            Item::Def { name, value } => {
                if self.state.globals.contains_key(name) {
                    return Err(err(
                        "duplicate-definition",
                        value.span,
                        format!("{name} is already defined in this file"),
                    ));
                }
                self.state.stack.push(Kont::Def { name });
                Control::Eval(value, env)
            }
            Item::Let { name, rec, value } => self.bind(name, *rec, value, &env, None),
            Item::Set { name, value } => self.assign(name, value, &env, None)?,
            Item::Eval(e) => {
                self.state.stack.push(Kont::Show { span: e.span });
                Control::Eval(e, env)
            }
        }))
    }

    /// A top-level value: printed, or given to the keeper.
    fn show(&mut self, v: &Value<'a>, span: xetal_base::Span) -> Result<Control<'a>, Diagnostic> {
        let v = &xetal_range::dense_one(v.clone(), span)?;
        match self.keep.as_mut() {
            Some(keep) => keep(v),
            None => writeln!(self.out, "{}", xetal_value::printed(v))
                .map_err(|x| err("io", span, x.to_string()))?,
        }
        Ok(Control::Return(Value::Unit))
    }

    /// What the run waits for.
    pub(crate) fn waited(&self) -> Status {
        match self.state.inbox.wants {
            Some(Wants::Key) => Status::WaitingKey,
            Some(Wants::Event) => Status::WaitingEvent,
            _ => Status::Waiting,
        }
    }
}
