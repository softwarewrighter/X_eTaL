//! The `xetal` command line as a library (X_eTaL-extensions' ask E3):
//! the arguments parsed into a [`Command`] and each command run against
//! a [`Host`], which says where files are read from, where output and
//! errors go, and what seed a run rolls from when none is given. The
//! binary is a thin shell over it with the process's files, standard
//! output and error; the browser's terminal gives it the page's store,
//! its screen and a seed of its own. The interactive commands (`repl`,
//! `edit`) are the host's: [`run`] reports them unsupported. A host
//! with libraries of its own gives their directories with
//! [`set_library_path`].

mod args;
mod echo;
mod host;
mod live;
mod once;
mod stages;

pub use args::{Cli, Command, DataArgs, DocArgs, EvalArgs, Input, LintArgs, RenderArgs};
pub use host::{Files, Host, Local};
pub use stages::run;
/// The directories of a host's own libraries, searched after
/// XETAL_PATH's and before the standard libraries: given once, before
/// [`run`], by a host that brings libraries with it (X_eTaL-VizForge's
/// ask VX1), in place of setting XETAL_PATH and running itself again.
pub use xetal_lookup::{library_path, set_library_path};

/// The command line `args` (the program's name first) parsed; a clap
/// error (help and version among them) is given back to print. Every
/// word after a program's FILE is the program's (QD10): a `--` put
/// after FILE keeps clap from reading any of them as xetal's.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Cli, clap::Error> {
    use clap::Parser;
    let mut words: Vec<String> = args.into_iter().collect();
    if let Some(at) = file_at(&words).filter(|at| at + 1 < words.len()) {
        words.insert(at + 1, "--".into());
    }
    Cli::try_parse_from(words)
}

/// Where a program's FILE is among `words`: the first word that is
/// neither an option nor an option's value, at the top (a bare script)
/// or after `run`; none for another subcommand, or when a `--` before
/// FILE already ends xetal's options.
fn file_at(words: &[String]) -> Option<usize> {
    use clap::CommandFactory;
    let top = Cli::command();
    let mut run = None;
    let mut at = 1;
    while at < words.len() {
        let word = words[at].as_str();
        if word == "--" {
            return None;
        }
        if word.len() > 1 && word.starts_with('-') {
            at += 1 + usize::from(takes_value(word, &top, run));
            continue;
        }
        match (run, top.find_subcommand(word)) {
            (Some(_), _) | (None, None) => return Some(at),
            (None, Some(sub)) if sub.get_name() == "run" => run = Some(sub),
            (None, Some(_)) => return None,
        }
        at += 1;
    }
    None
}

/// Whether the option `word`, as typed, takes the next word as its
/// value: an option of `run` or of the top that takes one and was not
/// given it with `=` or attached.
fn takes_value(word: &str, top: &clap::Command, run: Option<&clap::Command>) -> bool {
    let named = |a: &&clap::Arg| match word.strip_prefix("--") {
        Some(long) => a.get_long() == Some(long),
        None => word.len() == 2 && a.get_short() == word.chars().nth(1),
    };
    run.into_iter()
        .chain([top])
        .find_map(|c| c.get_arguments().find(named))
        .is_some_and(|a| a.get_action().takes_values())
}
