//! The line editor as a state machine: keys in, a drawn line out.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use xetal_line::{Host, Line, Mode, Outcome, Settings};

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

fn auto() -> Line {
    let mut line = Line::default();
    let mut s = Settings::default_for(Host::Repl);
    s.mode = Mode::Auto;
    line.complete_as(s);
    line
}

/// In `auto` the candidates show under the line once typing pauses;
/// Down chooses, Enter accepts (it does not submit), Up walks the
/// history again once the list is closed.
#[test]
fn auto_shows_the_candidates_under_the_line_after_the_pause() {
    let mut line = auto();
    typed(&mut line, "1 + r_a");
    assert_eq!(line.below(), None);
    assert!(!line.idle(100), "typing never waits");
    assert!(line.idle(300));
    let row = line.below().unwrap();
    assert!(row.starts_with("[r_ank]  r_ange"), "{row}");
    line.handle(key(KeyCode::Down));
    assert!(line.below().unwrap().starts_with("r_ank  [r_ange]"));
    assert_eq!(line.handle(key(KeyCode::Enter)), Outcome::Editing);
    assert_eq!(line.text(), "1 + r_ange");
    assert_eq!(line.below(), None);
}

/// Escape closes the row for the word; Ctrl-G with no list steps the
/// mode down to `tab` and says so under the line.
#[test]
fn escape_and_ctrl_g_quiet_the_list() {
    let mut line = auto();
    typed(&mut line, "r_a");
    line.idle(300);
    line.handle(key(KeyCode::Esc));
    assert_eq!(line.below(), None);
    typed(&mut line, "n");
    assert!(
        !line.idle(5000) || line.below().is_none(),
        "not again for this word"
    );
    line.handle(ctrl('g'));
    assert_eq!(
        line.below().unwrap(),
        "completion: tab for this session (Ctrl-G)"
    );
    typed(&mut line, " + r_a");
    line.idle(5000);
    assert_eq!(line.below(), None, "tab shows nothing by itself");
    line.handle(key(KeyCode::Tab));
    assert_eq!(line.text(), "r_an + r_ank");
}

/// `)complete` shows the mode and sets it for the session; in `off`
/// Tab indents.
#[test]
fn the_complete_command_shows_and_sets_the_mode() {
    let mut line = Line::default();
    let shown = line.command(")complete").unwrap();
    assert!(
        shown.starts_with("completion: tab (the list after 300 ms"),
        "{shown}"
    );
    assert_eq!(
        line.command(")complete off").unwrap(),
        "completion: off for this session\n"
    );
    assert!(
        line.command(")complete loud")
            .unwrap()
            .contains("auto, tab or off")
    );
    assert_eq!(line.command(")vars"), None, "the session's");
    typed(&mut line, "r_a");
    line.handle(key(KeyCode::Tab));
    assert_eq!(line.text(), "r_a  ");
}
