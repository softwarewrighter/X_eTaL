//! A relative data path is found beside the program, whichever file
//! reads it (QD9); an absolute path is used as written, and a program
//! with no folder (`-e` text, a page's flat names) reads as written.

use xetal_program_origin::{beside, set_program};

/// One test: the program is one value for the whole binary.
#[test]
fn a_relative_path_is_beside_the_program() {
    set_program("games/castle/play.xtl");
    assert_eq!(beside("castle.toml"), "games/castle/castle.toml");
    assert_eq!(beside("../data/all.toml"), "games/castle/../data/all.toml");
    assert_eq!(beside("/tmp/castle.toml"), "/tmp/castle.toml");
    for flat in ["play.xtl", "-e", ""] {
        set_program(flat);
        assert_eq!(beside("castle.toml"), "castle.toml", "{flat}");
    }
}
