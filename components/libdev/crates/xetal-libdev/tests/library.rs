//! The library being written: its file's name by kind, the line a
//! program imports it with, which names are library names, and the
//! starting texts of each kind.

use std::sync::{Arc, OnceLock};

use xetal_libdev::{Drafts, Kind, Library};
use xetal_play::{Memory, install};

/// One store for every test here (the store in use is global).
fn store() {
    static STORE: OnceLock<Arc<Memory>> = OnceLock::new();
    STORE.get_or_init(|| {
        let store = Arc::new(Memory::default());
        install(store.clone());
        store
    });
}

#[test]
fn a_library_is_named_by_its_kind() {
    let macros = Library::new("Twice", Kind::Macros);
    assert_eq!(macros.file(), "Twice.xtlm");
    let functions = Library::new("Twice", Kind::Functions);
    assert_eq!(functions.file(), "Twice.xtl");
}

#[test]
fn a_program_imports_it_by_name() {
    let lib = Library::new("Twice", Kind::Macros);
    assert_eq!(lib.import("n"), "\"n:\" u_se< \"Twice\"");
}

#[test]
fn a_library_name_starts_with_a_capital() {
    assert!(Library::new("Twice", Kind::Functions).named());
    assert!(Library::new("My2", Kind::Functions).named());
    for bad in ["", "twice", "Two words", "T_wice", "Twice.xtl"] {
        assert!(!Library::new(bad, Kind::Functions).named(), "{bad:?}");
    }
}

#[test]
fn the_kind_is_read_from_a_file_name() {
    assert_eq!(Kind::of("Twice.xtlm"), Some(Kind::Macros));
    assert_eq!(Kind::of("Stats.xtl"), Some(Kind::Functions));
    assert_eq!(Kind::of("notes.txt"), None);
}

#[test]
fn each_kind_starts_with_a_library_and_a_program_using_it() {
    for kind in [Kind::Macros, Kind::Functions] {
        let (lib, program) = kind.start();
        assert!(lib.text.starts_with("##"), "{kind:?}");
        assert!(program.starts_with(&lib.import("n")), "{kind:?}: {program}");
        assert!(lib.named());
        assert_eq!(lib.kind, kind);
    }
}

#[test]
fn the_start_checks_once_the_library_is_in_the_store() {
    store();
    for kind in [Kind::Macros, Kind::Functions] {
        let (lib, program) = kind.start();
        xetal_play::add_library(&lib.file(), &lib.text).unwrap();
        let types = xetal_play::check(&program).join("\n");
        assert!(!types.contains("error"), "{kind:?}: {types}");
    }
}

/// Switching kind shows that kind's own draft: the starting library of
/// functions and its program, not the macro library renamed `.xtl`
/// (which failed with misdefined-macro); switching back brings the
/// macro library back as it was edited.
#[test]
fn switching_kind_keeps_one_draft_per_kind() {
    let mut drafts = Drafts::default();
    assert_eq!(drafts.library().file(), "Twice.xtlm");
    drafts.edit().0.text = "m:t_wice< := { @ b -> b }".to_string();
    drafts.switch(Kind::Functions);
    assert_eq!(drafts.library().file(), "Means.xtl");
    assert!(drafts.library().text.contains("l:m_ean"));
    assert!(drafts.program().contains("n:m_ean"));
    drafts.switch(Kind::Macros);
    assert_eq!(drafts.library().file(), "Twice.xtlm");
    assert_eq!(drafts.library().text, "m:t_wice< := { @ b -> b }");
    drafts.edit().0.name = "Again".to_string();
    drafts.edit().1 = "x".to_string();
    assert_eq!(
        (drafts.library().name.as_str(), drafts.program()),
        ("Again", "x")
    );
}
