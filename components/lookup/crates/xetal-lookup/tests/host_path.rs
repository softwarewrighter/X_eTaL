//! The library path a host gives (X_eTaL-VizForge's ask VX1): its
//! directories are searched after XETAL_PATH's and before the standard
//! libraries, with no environment variable set. One test: the path is
//! the process's, so nothing else in this binary may read it.

use std::path::PathBuf;

use xetal_lookup::{FsLibraries, Libraries, library_path, set_library_path};

#[test]
fn a_hosts_directories_are_searched_after_xetal_paths() {
    let dir = std::env::temp_dir().join(format!("xetal-host-path-{}", std::process::id()));
    let (mine, far) = (dir.join("mine"), dir.join("far"));
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::create_dir_all(&far).unwrap();
    std::fs::write(mine.join("Vxone.xtl"), "l:a := 1\n").unwrap();
    std::fs::write(far.join("Vxone.xtl"), "l:a := 2\n").unwrap();
    std::fs::write(far.join("Vxtwo.xtl"), "l:b := 3\n").unwrap();
    // A standard library's name: the host's directory comes first.
    std::fs::write(far.join("Strings.xtl"), "l:c := 4\n").unwrap();

    assert_eq!(library_path(), Vec::<PathBuf>::new());
    let before = FsLibraries::from_env().search().to_vec();
    assert_eq!(before.first(), Some(&PathBuf::from("userlibs")));

    set_library_path(vec![mine.clone(), far.clone()]);
    assert_eq!(library_path(), [mine.clone(), far.clone()]);
    let libs = FsLibraries::from_env();
    let after = [before.clone(), vec![mine.clone(), far.clone()]].concat();
    assert_eq!(libs.search(), after, "after userlibs and XETAL_PATH");

    let text = |name: &str| libs.find(name, "main.xtl").map(|f| f.text);
    assert_eq!(text("Vxone").as_deref(), Some("l:a := 1\n"), "in order");
    assert_eq!(text("Vxtwo").as_deref(), Some("l:b := 3\n"));
    assert_eq!(text("Strings").as_deref(), Some("l:c := 4\n"));

    // A XETAL_PATH value alone is read as before: the host's directories
    // are the environment's search path's, not this one's.
    let var = FsLibraries::from_path_var(Some("a:b"));
    assert_eq!(var.search().len(), 3);

    // Given again, the path is replaced.
    set_library_path(vec![far.clone()]);
    assert_eq!(
        FsLibraries::from_env().search(),
        [before, vec![far]].concat()
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
