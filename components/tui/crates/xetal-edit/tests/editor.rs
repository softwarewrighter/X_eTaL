//! The editor as a state machine: keys in, screen and file out.

use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use xetal_complete_mode::{Host, Mode, Settings};
use xetal_edit::{Editor, Flow};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xetal-edit-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("t.xtl")
}

fn keys(e: &mut Editor, text: &str) -> Flow {
    let mut flow = Flow::Continue;
    for c in text.chars() {
        let code = if c == '\n' {
            KeyCode::Enter
        } else {
            KeyCode::Char(c)
        };
        flow = e.handle(KeyEvent::new(code, KeyModifiers::NONE));
    }
    flow
}

fn ctrl(e: &mut Editor, c: char) -> Flow {
    e.handle(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
}

fn screen(e: &Editor) -> String {
    let mut t = Terminal::new(TestBackend::new(70, 12)).unwrap();
    t.draw(|f| e.draw(f)).unwrap();
    let b = t.backend().buffer();
    (0..b.area.height)
        .map(|y| {
            (0..b.area.width)
                .map(|x| b[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_new_file_is_created_on_save() {
    let path = scratch("new");
    let mut e = Editor::open(&path).unwrap();
    keys(&mut e, "1 + 2");
    assert!(screen(&e).contains("[+]"), "dirty marker");
    ctrl(&mut e, 's');
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "1 + 2\n");
    assert!(!screen(&e).contains("[+]"));
}

#[test]
fn types_show_live_and_results_on_ctrl_r() {
    let mut e = Editor::open(&scratch("types")).unwrap();
    keys(&mut e, "u:s_quare := { _r * _r }\nu:s_quare 7");
    let s = screen(&e);
    assert!(s.contains("u:s_quare : Num a => a -> a"), "{s}");
    assert!(!s.contains("49"), "no evaluation before Ctrl-R: {s}");
    ctrl(&mut e, 'r');
    assert!(screen(&e).contains("49"), "{}", screen(&e));
}

#[test]
fn errors_are_reported_live() {
    let mut e = Editor::open(&scratch("errors")).unwrap();
    keys(&mut e, "1 + 'x");
    let s = screen(&e);
    assert!(s.contains("error[bad-quote]"), "{s}");
}

#[test]
fn quitting_with_unsaved_changes_asks_first() {
    let mut e = Editor::open(&scratch("quit")).unwrap();
    keys(&mut e, "x");
    assert_eq!(ctrl(&mut e, 'q'), Flow::Continue);
    assert!(screen(&e).contains("unsaved"), "{}", screen(&e));
    assert_eq!(ctrl(&mut e, 'q'), Flow::Quit);
}

#[test]
fn an_existing_file_opens_with_both_panes() {
    let path = scratch("open");
    std::fs::write(&path, "x := 2\nx^2\n").unwrap();
    let mut e = Editor::open(&path).unwrap();
    let s = screen(&e);
    assert!(s.contains("x^2") && s.contains("x\u{b2}"), "{s}");
    assert_eq!(ctrl(&mut e, 'q'), Flow::Quit);
}

fn press(e: &mut Editor, code: KeyCode) {
    e.handle(KeyEvent::new(code, KeyModifiers::NONE));
}

fn border_color(e: &Editor, x: u16, y: u16) -> ratatui::style::Color {
    let mut t = Terminal::new(TestBackend::new(70, 12)).unwrap();
    t.draw(|f| e.draw(f)).unwrap();
    t.backend().buffer()[(x, y)].fg
}

#[test]
fn tab_moves_the_focus_through_the_panes() {
    let mut e = Editor::open(&scratch("tab")).unwrap();
    use ratatui::style::Color::Yellow;
    assert_eq!(border_color(&e, 0, 0), Yellow);
    press(&mut e, KeyCode::Tab);
    assert_eq!(border_color(&e, 35, 0), Yellow);
    assert_ne!(border_color(&e, 0, 0), Yellow);
    press(&mut e, KeyCode::Tab);
    assert_eq!(border_color(&e, 0, 5), Yellow);
    e.handle(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
    assert_eq!(border_color(&e, 35, 0), Yellow);
}

#[test]
fn arrows_scroll_the_focused_rendered_pane() {
    let mut e = Editor::open(&scratch("hscroll")).unwrap();
    keys(
        &mut e,
        "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25",
    );
    press(&mut e, KeyCode::Home);
    let before = screen(&e);
    press(&mut e, KeyCode::Tab);
    for _ in 0..6 {
        press(&mut e, KeyCode::Right);
    }
    let after = screen(&e);
    let row = |s: &str| {
        s.lines()
            .nth(1)
            .unwrap()
            .chars()
            .skip(35)
            .collect::<String>()
    };
    assert!(row(&before).starts_with("\u{2502}1 2 3"), "{before}");
    assert!(
        row(&after).starts_with("\u{2503}4 5 6"),
        "focused: thick {after}"
    );
    keys(&mut e, "0");
    assert!(
        screen(&e)
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("\u{2503}01 2"),
        "typing returns to the source"
    );
}

#[test]
fn the_output_pane_scrolls() {
    let mut e = Editor::open(&scratch("vscroll")).unwrap();
    keys(&mut e, "1\n2\n3\n4\n5\n6\n7");
    ctrl(&mut e, 'r');
    e.handle(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
    press(&mut e, KeyCode::Down);
    press(&mut e, KeyCode::Down);
    let s = screen(&e);
    let bottom: Vec<&str> = s.lines().skip(6).take(4).collect();
    assert!(bottom[0].starts_with("\u{2503}3"), "{s}");
}

#[test]
fn results_show_as_grids_with_type_and_shape() {
    let mut e = Editor::open(&scratch("grids")).unwrap();
    keys(&mut e, "2 3 r_eshape r_ange 6");
    ctrl(&mut e, 'r');
    let s = screen(&e);
    assert!(s.contains("Int 2 3"), "{s}");
    assert!(s.contains("\u{2502} 1 2 3 \u{2502}"), "{s}");
}

#[test]
fn a_program_using_a_library_checks_and_runs() {
    let path = scratch("library");
    std::fs::write(&path, "\"s:\" u_se< \"Stats\"\ns:m_ean 1 2 3\n").unwrap();
    let mut e = Editor::open(&path).unwrap();
    assert!(screen(&e).contains("Float"), "{}", screen(&e));
    ctrl(&mut e, 'r');
    assert!(screen(&e).contains("2.0  : Float"), "{}", screen(&e));
}

fn cell(e: &Editor, x: u16, y: u16) -> ratatui::buffer::Cell {
    let mut t = Terminal::new(TestBackend::new(70, 12)).unwrap();
    t.draw(|f| e.draw(f)).unwrap();
    t.backend().buffer()[(x, y)].clone()
}

#[test]
fn ctrl_t_zooms_the_focused_pane_and_tab_switches_the_view() {
    let mut e = Editor::open(&scratch("zoom")).unwrap();
    keys(&mut e, "1 + 2");
    let all = screen(&e);
    assert!(all.contains("ASCII") && all.contains("Rendered") && all.contains("Types"));
    ctrl(&mut e, 't');
    let only = |s: &str, title: &str| {
        ["ASCII", "Rendered", "Types"]
            .iter()
            .all(|t| s.contains(t) == (*t == title))
    };
    assert!(only(&screen(&e), "ASCII"), "{}", screen(&e));
    assert_eq!(
        cell(&e, 69, 0).symbol(),
        "\u{2513}",
        "one pane, the full width"
    );
    press(&mut e, KeyCode::Tab);
    assert!(only(&screen(&e), "Rendered"), "{}", screen(&e));
    press(&mut e, KeyCode::Tab);
    assert!(only(&screen(&e), "Types"), "{}", screen(&e));
    press(&mut e, KeyCode::Tab);
    assert!(only(&screen(&e), "ASCII"));
    ctrl(&mut e, 't');
    assert_eq!(screen(&e), all, "back to three panes");
}

#[test]
fn the_focused_pane_has_a_thick_border_and_a_marked_title() {
    let mut e = Editor::open(&scratch("thick")).unwrap();
    assert_eq!(cell(&e, 0, 0).symbol(), "\u{250f}", "thick corner");
    assert_eq!(cell(&e, 35, 0).symbol(), "\u{250c}", "plain corner");
    assert!(screen(&e).contains("\u{25b6} ASCII"), "{}", screen(&e));
    press(&mut e, KeyCode::Tab);
    assert_eq!(cell(&e, 0, 0).symbol(), "\u{250c}");
    assert_eq!(cell(&e, 35, 0).symbol(), "\u{250f}");
    assert!(screen(&e).contains("\u{25b6} Rendered"));
}

#[test]
fn the_cursor_cell_is_drawn_reversed_in_both_panes() {
    use ratatui::style::Modifier;
    let mut e = Editor::open(&scratch("cursor")).unwrap();
    keys(&mut e, "ab");
    press(&mut e, KeyCode::Left);
    let (ascii, rendered) = (cell(&e, 2, 1), cell(&e, 37, 1));
    assert!(ascii.modifier.contains(Modifier::REVERSED), "{ascii:?}");
    assert_eq!(ascii.symbol(), "b");
    assert!(
        rendered.modifier.contains(Modifier::REVERSED),
        "{rendered:?}"
    );
    assert!(!cell(&e, 1, 1).modifier.contains(Modifier::REVERSED));
}

/// A notation call (MC32) in the editor: the program is loaded live, so
/// both panes style the notation strings as notation (italic), the
/// typed text kept (the terminal has no math renderer), and the
/// binding and the macro name as code.
#[test]
fn a_notation_is_styled_in_the_rendered_pane() {
    let path = scratch("notation");
    let dir = path.parent().unwrap();
    std::fs::write(
        dir.join("Eqn.xtlm"),
        "## takes: notation notation\n## draws: t_ex<\n## uses: parsed\nm:e_q< := { l r -> f_ormat t_ally r }\n\n## takes: text text\nm:t_ex< := { l r -> \"\\\"\" c_at l c_at \" = \" c_at r c_at \"\\\"\" }\n",
    )
    .unwrap();
    let mut e = Editor::open(&path).unwrap();
    keys(&mut e, "\"e:\" u_se< \"Eqn\"\ny := \"L\" e:e_q< \"a + b\"");
    let mut t = Terminal::new(TestBackend::new(70, 12)).unwrap();
    t.draw(|f| e.draw(f)).unwrap();
    let b = t.backend().buffer();
    let italic: Vec<(u16, u16)> = (0..b.area.height)
        .flat_map(|y| (0..b.area.width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            b[(x, y)]
                .modifier
                .contains(ratatui::style::Modifier::ITALIC)
        })
        .collect();
    let s = screen(&e);
    assert!(s.contains("\"a + b\""), "typed text kept: {s}");
    let ascii = italic.iter().any(|&(x, _)| x < 35);
    let rendered = italic.iter().any(|&(x, _)| x >= 35);
    assert!(
        ascii && rendered,
        "{italic:?}
{s}"
    );
    assert!(
        italic.iter().all(|&(_, y)| y == 2),
        "the call's line only: {italic:?}"
    );
    assert!(
        !italic.contains(&(1, 2)) && !italic.contains(&(36, 2)),
        "the binding stays code"
    );
}

/// Ctrl-L shows the lint report below, as `xetal lint` prints it;
/// Ctrl-L again makes the fixes the findings carry in the text (unsaved)
/// and lints the result; typing returns the pane to the types.
#[test]
fn ctrl_l_lints_and_again_makes_the_fixes() {
    let mut e = Editor::open(&scratch("lint")).unwrap();
    keys(&mut e, "u:k_ := { x y -> x }\nu:k_ 1 2");
    ctrl(&mut e, 'l');
    let s = screen(&e);
    assert!(
        s.contains("Lint") && s.contains("warning[unused-binding]"),
        "{s}"
    );
    assert!(
        s.contains("{ x y -> x }"),
        "the text is not changed yet: {s}"
    );
    ctrl(&mut e, 'l');
    let s = screen(&e);
    assert!(s.contains("{ x _u -> x }"), "{s}");
    assert!(s.contains("0 warning(s), 0 error(s)"), "{s}");
    assert!(s.contains("[+]"), "the fix is an unsaved change: {s}");
    keys(&mut e, " ");
    let s = screen(&e);
    assert!(s.contains("Types") && !s.contains("Lint"), "{s}");
}

/// Typing a name opens the completion list under the cursor once typing
/// pauses (`auto`, the editor's default); Tab writes the chosen candidate
/// (the likeliest) over the word; Escape closes the list for the word
/// and Tab moves the focus again.
#[test]
fn typing_offers_completions_and_tab_accepts_the_first() {
    let mut e = Editor::open(&scratch("complete")).unwrap();
    keys(&mut e, "1 + r_a");
    assert!(!screen(&e).contains("r_ange"), "not before the pause");
    assert!(!e.idle(100));
    assert!(e.idle(300));
    let s = screen(&e);
    assert!(s.contains("r_ange") && s.contains("Int -> Int"), "{s}");
    press(&mut e, KeyCode::Tab);
    let s = screen(&e);
    assert!(s.contains("1 + r_ank"), "{s}");
    assert!(!s.contains("r_avel"), "the list is closed: {s}");
    keys(&mut e, " r_a");
    e.idle(300);
    assert!(screen(&e).contains("r_avel"));
    press(&mut e, KeyCode::Esc);
    keys(&mut e, "n");
    e.idle(2000);
    assert!(!screen(&e).contains("r_ange"), "closed for this word");
    assert!(!screen(&e).contains("r_avel"), "{}", screen(&e));
    press(&mut e, KeyCode::Tab);
    use ratatui::style::Color::Yellow;
    assert_eq!(border_color(&e, 35, 0), Yellow, "Tab moves the focus again");
}

/// A host may give the seed a run rolls from: two editors seeded alike
/// print the same roll.
#[test]
fn a_given_seed_makes_a_run_repeatable() {
    let roll = |seed: u64| {
        let mut e = Editor::open(&scratch(&format!("seed{seed}"))).unwrap();
        e.seed(seed);
        keys(&mut e, "r_oll! 1000000");
        ctrl(&mut e, 'r');
        screen(&e)
    };
    assert_eq!(roll(7), roll(7));
    assert_ne!(roll(7), roll(8));
}

/// A candidate from a library nothing imports (tier T2) writes its
/// `u_se<` line too, and the cursor stays after the word.
#[test]
fn accepting_an_unimported_export_adds_its_import() {
    let mut e = Editor::open(&scratch("complete-import")).unwrap();
    keys(&mut e, "v_ari");
    press(&mut e, KeyCode::Tab);
    keys(&mut e, " 1 2 3");
    let s = screen(&e);
    assert!(s.contains("\"s:\" u_se< \"Stats\""), "{s}");
    assert!(s.contains("s:v_ariance 1 2 3"), "{s}");
}

/// At a line start `u:` offers a name the file uses but binds nowhere
/// (2.5); accepting it writes the definition's start.
#[test]
fn accepting_a_used_name_starts_its_definition() {
    let mut e = Editor::open(&scratch("complete-unbound")).unwrap();
    keys(&mut e, "x := u:s_core 3\n");
    keys(&mut e, "u:");
    press(&mut e, KeyCode::Tab);
    keys(&mut e, "{ _r }");
    let s = screen(&e);
    assert!(s.contains("u:s_core := { _r }"), "{s}");
}

/// Enter accepts the chosen candidate; Down chooses the next one.
#[test]
fn enter_accepts_the_chosen_candidate() {
    let mut e = Editor::open(&scratch("complete-enter")).unwrap();
    keys(&mut e, "1 + r_a");
    e.idle(300);
    press(&mut e, KeyCode::Down);
    press(&mut e, KeyCode::Enter);
    let s = screen(&e);
    assert!(s.contains("1 + r_ange") && !s.contains("r_avel"), "{s}");
}

/// Ctrl-G closes the list; with no list it steps the mode down to
/// `tab` for the session, where nothing opens by itself and Tab
/// completes.
#[test]
fn ctrl_g_closes_the_list_then_steps_down_to_tab() {
    let mut e = Editor::open(&scratch("complete-ctrl-g")).unwrap();
    keys(&mut e, "1 + r_a");
    e.idle(300);
    let _ = ctrl(&mut e, 'g');
    assert!(!screen(&e).contains("r_avel"));
    let _ = ctrl(&mut e, 'g');
    assert!(
        screen(&e).contains("completion: tab for this session"),
        "{}",
        screen(&e)
    );
    keys(&mut e, " + r_a");
    assert!(!e.idle(5000), "tab opens nothing by itself");
    press(&mut e, KeyCode::Tab);
    assert!(screen(&e).contains("1 + r_a + r_ank"), "{}", screen(&e));
}

/// In `off` there is no completion: nothing opens and Tab moves the
/// focus, as it did before completion.
#[test]
fn off_leaves_tab_to_the_panes() {
    let mut e = Editor::open(&scratch("complete-off")).unwrap();
    let mut s = Settings::default_for(Host::Edit);
    s.mode = Mode::Off;
    e.complete_as(s, &[]);
    keys(&mut e, "1 + r_a");
    assert!(!e.idle(5000));
    press(&mut e, KeyCode::Tab);
    use ratatui::style::Color::Yellow;
    assert_eq!(border_color(&e, 35, 0), Yellow, "Tab moved the focus");
}

/// A mistake in the settings file is shown on the status line.
#[test]
fn a_wrong_setting_is_shown() {
    let mut e = Editor::open(&scratch("complete-wrong")).unwrap();
    let (s, wrong) = Settings::parse("[complete]\nmode = \"loud\"\n", Host::Edit);
    e.complete_as(s, &wrong);
    assert!(
        screen(&e).contains("settings: [complete] mode is auto, tab or off"),
        "{}",
        screen(&e)
    );
}
