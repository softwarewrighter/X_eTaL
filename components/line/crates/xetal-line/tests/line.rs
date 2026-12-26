//! The line editor as a state machine: keys in, a drawn line out.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use xetal_line::{Line, Outcome};

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

fn typed(line: &mut Line, text: &str) {
    for c in text.chars() {
        assert_eq!(line.handle(key(KeyCode::Char(c))), Outcome::Editing);
    }
}

fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut esc = false;
    for c in s.chars() {
        match (esc, c) {
            (false, '\u{1b}') => esc = true,
            (true, 'm') => esc = false,
            (true, _) => {}
            (false, c) => out.push(c),
        }
    }
    out
}

#[test]
fn the_line_is_drawn_decorated_as_it_is_typed() {
    let mut line = Line::default();
    typed(&mut line, "u:s_quare := { _r * _r }");
    let (text, col) = line.draw("xetal> ");
    assert_eq!(
        plain(&text),
        "xetal> \u{1d58}s\u{332}quare \u{2190} { \u{2375} \u{d7} \u{2375} }"
    );
    assert_eq!(col, 7 + 19);
}

#[test]
fn enter_submits_the_ascii_text() {
    let mut line = Line::default();
    typed(&mut line, "x^2");
    assert_eq!(
        line.handle(key(KeyCode::Enter)),
        Outcome::Submit("x^2".into())
    );
    assert_eq!(plain(&line.draw("> ").0), "> ");
}

#[test]
fn the_cursor_maps_into_the_decorated_line() {
    let mut line = Line::default();
    typed(&mut line, "r_ev x");
    line.handle(ctrl('a'));
    line.handle(ctrl('f'));
    line.handle(ctrl('f'));
    line.handle(ctrl('f'));
    line.handle(ctrl('f'));
    assert_eq!(line.draw("").1, 3);
}

#[test]
fn up_and_down_walk_the_history() {
    let mut line = Line::default();
    for entry in ["1 + 2", "r_ev 1 2 3"] {
        typed(&mut line, entry);
        line.handle(key(KeyCode::Enter));
    }
    typed(&mut line, "draft");
    line.handle(key(KeyCode::Up));
    assert_eq!(line.text(), "r_ev 1 2 3");
    line.handle(key(KeyCode::Up));
    line.handle(key(KeyCode::Up));
    assert_eq!(line.text(), "1 + 2");
    line.handle(key(KeyCode::Down));
    line.handle(key(KeyCode::Down));
    assert_eq!(line.text(), "draft");
}

#[test]
fn ctrl_d_ends_on_an_empty_line_and_ctrl_c_clears() {
    let mut line = Line::default();
    typed(&mut line, "abc");
    assert_eq!(line.handle(ctrl('d')), Outcome::Editing);
    assert_eq!(line.handle(ctrl('c')), Outcome::Editing);
    assert_eq!(line.text(), "");
    assert_eq!(line.handle(ctrl('d')), Outcome::End);
}

/// Tab completes the word at the cursor with the first candidate, the
/// likeliest (the shortest here), Tab again cycles to the next; typing
/// on ends the cycle.
#[test]
fn tab_completes_the_word_and_cycles() {
    let mut line = Line::default();
    typed(&mut line, "1 + r_a");
    assert_eq!(line.handle(key(KeyCode::Tab)), Outcome::Editing);
    assert_eq!(line.text(), "1 + r_ank");
    line.handle(key(KeyCode::Tab));
    let second = line.text();
    assert_eq!(second, "1 + r_ange");
    typed(&mut line, " 3");
    assert_eq!(line.text(), format!("{second} 3"));
    let mut plain_tab = Line::default();
    typed(&mut plain_tab, "1 + ");
    plain_tab.handle(key(KeyCode::Tab));
    assert_eq!(
        plain_tab.text(),
        "1 + ",
        "nothing to complete: Tab does nothing"
    );
}

/// Tab knows the session: a function defined in an earlier input, and
/// a name used before (in the session or the history) ranks first.
#[test]
fn tab_offers_the_sessions_names_and_what_it_used() {
    let mut line = Line::default();
    line.set_session("u:s_quare := { _r * _r }\n");
    typed(&mut line, "u:s");
    line.handle(key(KeyCode::Tab));
    assert_eq!(line.text(), "u:s_quare");
    let mut used = Line::default();
    typed(&mut used, "r_ange 4");
    used.handle(key(KeyCode::Enter));
    typed(&mut used, "r_a");
    used.handle(key(KeyCode::Tab));
    assert_eq!(
        used.text(),
        "r_ange",
        "used before, so before the shorter r_ank"
    );
}

/// Tab offers a library nothing imports (tier T2): it writes
/// `alias:name` and keeps the `u_se<` line, which the session runs
/// first; the history has it before the line.
#[test]
fn tab_brings_the_import_of_a_library_not_yet_imported() {
    let mut line = Line::default();
    typed(&mut line, "v_ari");
    line.handle(key(KeyCode::Tab));
    assert_eq!(line.text(), "s:v_ariance");
    typed(&mut line, " 1 2 3");
    assert_eq!(
        line.handle(key(KeyCode::Enter)),
        Outcome::Submit("s:v_ariance 1 2 3".into())
    );
    assert_eq!(line.take_imports(), ["\"s:\" u_se< \"Stats\""]);
    assert!(line.take_imports().is_empty(), "taken once");
    line.handle(key(KeyCode::Up));
    assert_eq!(line.text(), "s:v_ariance 1 2 3");
    line.handle(key(KeyCode::Up));
    assert_eq!(line.text(), "\"s:\" u_se< \"Stats\"");
}
