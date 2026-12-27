//! The pause in typing, told to the shell: a timer asks it every 100 ms
//! how long no key has come, so a completion list opens once typing
//! pauses (`auto`) and typing never waits for it.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use yew::prelude::*;

use crate::view::Session;

/// The time of the last key (milliseconds since the epoch) for the key
/// handler to set; the timer redraws when the shell's screen changed.
#[hook]
pub(crate) fn use_idle(
    session: Rc<RefCell<Session>>,
    redraw: UseForceUpdateHandle,
) -> Rc<RefCell<f64>> {
    let last = use_mut_ref(js_sys::Date::now);
    let l = last.clone();
    use_effect_with((), move |_| {
        let tick = Closure::<dyn Fn()>::new(move || {
            let quiet = (js_sys::Date::now() - *l.borrow()).max(0.0) as u64;
            if session.borrow_mut().shell.idle(quiet) {
                redraw.force_update();
            }
        });
        let window = web_sys::window();
        let id = window.as_ref().and_then(|w| {
            w.set_interval_with_callback_and_timeout_and_arguments_0(
                tick.as_ref().unchecked_ref(),
                100,
            )
            .ok()
        });
        move || {
            if let (Some(w), Some(id)) = (window, id) {
                w.clear_interval_with_handle(id);
            }
            drop(tick);
        }
    });
    last
}
