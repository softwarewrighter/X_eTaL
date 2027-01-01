//! A host's own libraries (X_eTaL-VizForge's ask VX1): a host gives the
//! directories it brings with `set_library_path` and a command finds
//! their libraries, with no XETAL_PATH set and no second run. One test:
//! the path is the process's.

use xetal_command::{Host, Local, parse, run, set_library_path};

#[test]
fn a_command_finds_a_library_in_a_directory_the_host_gave() {
    let dir = std::env::temp_dir().join(format!("xetal-command-libs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Vxhost.xtl"), "l:t_wice := { x -> x + x }\n").unwrap();
    let program = "\"vx:\" u_se< \"Vxhost\"\nvx:t_wice 21";
    let exec = || {
        let words = ["xetal", "eval", "-e", program].map(String::from);
        let command = parse(words).expect("parses").command.expect("a subcommand");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut host = Host {
            files: &Local,
            out: &mut out,
            err: &mut err,
            seed: Some(7),
        };
        let result = run(&command, &mut host).map_err(|d| d.to_string());
        (result, String::from_utf8_lossy(&out).into_owned())
    };
    let (result, _) = exec();
    let message = result.expect_err("not found before the host gives its path");
    assert!(message.contains("no library \"Vxhost\""), "{message}");

    set_library_path(vec![dir.clone()]);
    let (result, out) = exec();
    assert_eq!(result, Ok(String::new()));
    assert_eq!(out, "42\n");
    std::fs::remove_dir_all(&dir).unwrap();
}
