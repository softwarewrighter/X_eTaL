//! Completion's modes, settings and keys (docs/completion-design.md
//! section 3), the same for every host.

use xetal_complete_mode::{Act, Host, Menu, Mode, Press, Settings};

#[test]
fn the_defaults_are_tab_at_the_repl_and_auto_in_the_editors() {
    assert_eq!(Settings::default_for(Host::Repl).mode, Mode::Tab);
    assert_eq!(Settings::default_for(Host::Edit).mode, Mode::Auto);
    assert_eq!(Settings::default_for(Host::Web).mode, Mode::Auto);
    let s = Settings::default_for(Host::Edit);
    assert_eq!((s.pause_ms, s.index_pause_ms), (300, 1000));
}

#[test]
fn the_settings_file_sets_every_host_and_one_host_overrides() {
    let text = "[complete]\nmode = \"off\"\npause_ms = 150\n[complete.repl]\nmode = \"auto\"\n";
    let (repl, wrong) = Settings::parse(text, Host::Repl);
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_eq!(
        (repl.mode, repl.pause_ms, repl.index_pause_ms),
        (Mode::Auto, 150, 1000)
    );
    assert_eq!(Settings::parse(text, Host::Edit).0.mode, Mode::Off);
}

#[test]
fn a_wrong_setting_is_reported_and_the_default_kept() {
    let (s, wrong) = Settings::parse("[complete]\nmode = \"loud\"\npause_ms = -3\n", Host::Edit);
    assert_eq!(s, Settings::default_for(Host::Edit));
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    assert!(wrong[0].contains("auto, tab or off"));
    let (_, wrong) = Settings::parse("[complete", Host::Edit);
    assert!(wrong[0].starts_with("the settings file is not TOML"));
}

fn auto() -> Menu {
    Menu::new(Settings::default_for(Host::Edit))
}

#[test]
fn auto_opens_after_the_pause_then_with_the_index() {
    let mut m = auto();
    m.edited(Some(4));
    assert_eq!(m.due(100), None, "typing never waits for it");
    assert_eq!(m.due(300), Some(false));
    assert_eq!(m.due(600), None);
    assert_eq!(m.due(1000), Some(true));
    assert_eq!(m.due(5000), None, "once");
    m.edited(Some(4));
    assert_eq!(
        m.due(2000),
        Some(true),
        "a long pause goes straight to the index"
    );
}

#[test]
fn an_index_pause_of_zero_keeps_the_index_for_tab() {
    let mut s = Settings::default_for(Host::Edit);
    s.index_pause_ms = 0;
    let mut m = Menu::new(s);
    m.edited(Some(0));
    assert_eq!(m.due(300), Some(false));
    assert_eq!(m.due(60_000), None);
}

#[test]
fn the_list_keys_choose_accept_and_pass() {
    let mut m = auto();
    assert!(m.show(4, 3));
    assert_eq!(m.key(Press::Down), Act::Chose(1));
    assert_eq!(m.key(Press::Up), Act::Chose(0));
    assert_eq!(m.key(Press::Up), Act::Chose(2));
    assert_eq!(m.key(Press::Enter), Act::Accept(2));
    assert_eq!(m.chosen(), None);
    m.show(4, 3);
    assert_eq!(m.key(Press::Other), Act::Pass);
    assert_eq!(m.chosen(), None, "a key that cannot continue closes it");
    m.edited(Some(8));
    assert_eq!(
        m.key(Press::Tab),
        Act::Complete,
        "Tab before the pause completes now"
    );
}

#[test]
fn escape_closes_the_list_for_the_word() {
    let mut m = auto();
    m.show(4, 3);
    assert_eq!(m.key(Press::Escape), Act::Closed);
    m.edited(Some(4));
    assert_eq!(m.due(2000), None, "not again for this word");
    assert!(!m.show(4, 3));
    assert_eq!(m.key(Press::Tab), Act::Pass, "Tab is the host's again");
    m.edited(Some(9));
    assert_eq!(m.due(300), Some(false), "the next word opens");
}

#[test]
fn ctrl_g_closes_and_cancels_and_with_no_list_steps_the_mode_down() {
    let mut m = auto();
    m.edited(Some(4));
    m.show(4, 2);
    assert_eq!(m.key(Press::CtrlG), Act::Closed);
    assert_eq!(m.due(2000), None, "the pending work is cancelled");
    assert_eq!(m.key(Press::CtrlG), Act::Stepped(Mode::Tab));
    m.edited(Some(9));
    assert_eq!(m.due(2000), None, "tab opens nothing by itself");
    assert_eq!(m.key(Press::Tab), Act::Complete);
    assert_eq!(
        m.key(Press::CtrlG),
        Act::Stepped(Mode::Tab),
        "tab is the floor"
    );
    m.set_mode(Mode::Off);
    assert_eq!(m.key(Press::Tab), Act::Pass, "off: Tab is the host's");
    assert!(!m.show(0, 3));
}
