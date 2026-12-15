//! The live demo's keys.

use xetal_webkeys::{Action, action};

#[test]
fn run_and_zoom_keys() {
    assert_eq!(action("Enter", true), Some(Action::Run));
    assert_eq!(action("r", true), Some(Action::Run));
    assert_eq!(action(".", true), Some(Action::Zoom));
    assert_eq!(action("Enter", false), None);
    assert_eq!(action("t", true), None, "Ctrl-T is the browser's");
}
