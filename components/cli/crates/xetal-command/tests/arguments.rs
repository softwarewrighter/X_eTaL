//! A program's arguments (QD10): every word after FILE is the
//! program's, verbatim, whatever it looks like; xetal's own options
//! come before FILE; the running program reads them as `[]ARGS`.

use std::collections::HashMap;

use xetal_command::{Cli, Command, Files, Host, parse, run};

fn words(line: &str) -> Vec<String> {
    std::iter::once("xetal")
        .chain(line.split_whitespace())
        .map(String::from)
        .collect()
}

fn cli(line: &str) -> Cli {
    parse(words(line)).expect("the arguments parse")
}

/// The file and the program's words of a `run` command.
fn run_words(line: &str) -> (String, Vec<String>) {
    match cli(line).command {
        Some(Command::Run { file, args, .. }) => (file, args),
        _ => panic!("not a run: {line}"),
    }
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn the_words_after_file_are_the_programs() {
    let (file, args) = run_words("run p.xtl -n 5 --verbose");
    assert_eq!(file, "p.xtl");
    assert_eq!(args, strings(&["-n", "5", "--verbose"]));
    assert_eq!(run_words("run p.xtl").1, Vec::<String>::new());
}

#[test]
fn xetals_own_options_after_file_are_the_programs_too() {
    let line = "--draw d run --seed 3 --context c.xtl p.xtl --seed 4 --draw e --help";
    let parsed = cli(line);
    assert_eq!(parsed.draw.as_deref(), Some("d"));
    match parsed.command {
        Some(Command::Run {
            file,
            seed,
            context,
            args,
            ..
        }) => {
            assert_eq!((file.as_str(), seed), ("p.xtl", Some(3)));
            assert_eq!(context.as_deref(), Some("c.xtl"));
            assert_eq!(args, strings(&["--seed", "4", "--draw", "e", "--help"]));
        }
        _ => panic!("not a run"),
    }
}

#[test]
fn a_double_dash_after_file_is_kept_and_one_before_it_ends_the_options() {
    assert_eq!(run_words("run p.xtl -- -x").1, strings(&["--", "-x"]));
    let (file, args) = run_words("run -- p.xtl -x");
    assert_eq!((file.as_str(), args), ("p.xtl", strings(&["-x"])));
}

#[test]
fn a_bare_script_takes_its_words_as_run_does() {
    let parsed = cli("--ascii p.xtl -n 5 --ascii");
    assert!(parsed.ascii);
    assert_eq!(parsed.script.as_deref(), Some("p.xtl"));
    assert_eq!(parsed.script_args, strings(&["-n", "5", "--ascii"]));
    match Command::script(parsed.script.unwrap(), parsed.script_args) {
        Command::Run { file, args, .. } => {
            assert_eq!((file, args), run_words("run p.xtl -n 5 --ascii"));
        }
        _ => panic!("a script is a run"),
    }
}

#[test]
fn other_commands_take_no_words_after_their_file() {
    assert!(parse(words("lint k.xtl -x")).is_err());
}

/// Files kept in memory, as a browser's store keeps them.
struct Memory(HashMap<&'static str, &'static str>);

impl Files for Memory {
    fn read(&self, path: &str) -> Result<String, String> {
        self.0
            .get(path)
            .map(|t| t.to_string())
            .ok_or_else(|| format!("{path}: no such file"))
    }
}

/// What `line` printed, run against `files`.
fn output(line: &str, files: &Memory) -> String {
    let command = cli(line).command.expect("a subcommand");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut host = Host {
        files,
        out: &mut out,
        err: &mut err,
        seed: Some(7),
    };
    run(&command, &mut host).expect("it runs");
    String::from_utf8_lossy(&out).into_owned()
}

// One test, so no other test's run changes []ARGS between these.
#[test]
fn a_run_reads_its_words_and_the_next_command_starts_without_them() {
    let files = Memory(HashMap::from([
        ("count.xtl", "t_ally []ARGS\n"),
        ("first.xtl", "d_isclose f_irst []ARGS\n"),
    ]));
    assert_eq!(output("run first.xtl -n 5", &files), "-n\n");
    assert_eq!(output("run count.xtl -n 5", &files), "2\n");
    assert_eq!(output("run count.xtl", &files), "0\n");
    assert_eq!(output("run first.xtl --", &files), "--\n");
    assert_eq!(output("eval count.xtl", &files), "0\n");
}
