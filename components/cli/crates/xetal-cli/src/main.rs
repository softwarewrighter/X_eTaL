//! The `xetal` binary: a thin shell over `xetal-command`, which parses
//! the arguments and runs each command against a host; here the host
//! is the process (its files, standard output and error), and the
//! interactive commands (`repl`, `edit`) take the terminal.

use std::process::ExitCode;

mod terminal;

use xetal_base::Diagnostic;
use xetal_command::{Cli, Command, Host, Local};

fn main() -> ExitCode {
    // A closed stdout (`xetal run FILE | head`) ends the run quietly, as
    // it does for cat or grep: Rust ignores SIGPIPE by default, which
    // turns every later write into a panic or an error[io]; the default
    // disposition ends the process with the signal instead.
    sigpipe::reset();
    xetal_tty::install(std::sync::Arc::new(xetal_line::Terminal));
    let cli = xetal_command::parse(words()).unwrap_or_else(|e| e.exit());
    let draw = cli.draw.clone();
    let events = cli.events.clone();
    xetal_grid::set_ascii(cli.ascii);
    xetal_grid::set_boxed(cli.boxed);
    xetal_system::set_flags(cli.cfg.clone());
    let command = command(cli.command, cli.script, cli.script_args);
    install_drawing(draw, events, &command);
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let mut host = Host {
        files: &Local,
        out: &mut out,
        err: &mut err,
        seed: None,
    };
    match run(&command, &mut host) {
        Ok(text) => {
            if !text.is_empty() {
                println!("{text}");
            }
            ExitCode::SUCCESS
        }
        // An exit (`[]E_XIT n`, ER5) prints nothing: the status is n.
        Err(diag) if let Some(status) = xetal_base::exit_status(&diag) => ExitCode::from(status),
        Err(diag) => {
            eprintln!("{}", placed(diag, &command, &host));
            ExitCode::FAILURE
        }
    }
}

/// The interactive commands on this terminal; the rest through the
/// library.
fn run(command: &Command, host: &mut Host) -> Result<String, Diagnostic> {
    match command {
        Command::Repl => {
            xetal_repl::stdio().map_err(|e| Diagnostic::new("io", e.to_string()))?;
            Ok(String::new())
        }
        Command::Dap { lines } => {
            let framing = match lines {
                true => xetal_dap::Framing::Lines,
                false => xetal_dap::Framing::Headers,
            };
            let (input, mut output) = (std::io::stdin(), std::io::stdout());
            xetal_dap::serve(&mut input.lock(), &mut output, framing)
                .map_err(|e| Diagnostic::new("io", e.to_string()))?;
            Ok(String::new())
        }
        _ => terminal::run(command).unwrap_or_else(|| xetal_command::run(command, host)),
    }
}

/// `d` with its file, line and column, if it has a span not yet placed
/// (a stage that reads the source alone: lex, parse, render, ...).
fn placed(d: Diagnostic, command: &Command, host: &Host) -> Diagnostic {
    match (d.place(), d.span, command.source(host)) {
        (None, Some(_), Some(Ok(text))) => d.placed_in(&command.origin(), &text),
        _ => d,
    }
}

/// The command line's words. One that is not UTF-8 stops the run
/// before it starts, with its position, never silently replaced
/// (QD10: a program's arguments are text).
fn words() -> Vec<String> {
    let text = |(at, word): (usize, std::ffi::OsString)| {
        word.into_string().unwrap_or_else(|w| {
            let shown = w.to_string_lossy();
            eprintln!(
                "error[args]: the command line's word {at} after xetal is not UTF-8: {shown}"
            );
            std::process::exit(2)
        })
    };
    std::env::args_os().enumerate().map(text).collect()
}

/// The command to run: a subcommand, or `run` for a bare script.
fn command(command: Option<Command>, script: Option<String>, words: Vec<String>) -> Command {
    match (command, script) {
        // Options such as --draw may come before or after the subcommand
        // (they are global); a bare script cannot go with one.
        (Some(_), Some(script)) => {
            use clap::CommandFactory;
            Cli::command()
                .error(
                    clap::error::ErrorKind::ArgumentConflict,
                    format!("give a subcommand or a script, not both ({script})"),
                )
                .exit()
        }
        (Some(command), None) => command,
        (None, Some(file)) => Command::script(file, words),
        (None, None) => {
            use clap::CommandFactory;
            Cli::command()
                .error(
                    clap::error::ErrorKind::MissingSubcommand,
                    "give a subcommand or a script FILE",
                )
                .exit()
        }
    }
}

/// Pictures shown with `[]S_HOW` go to numbered files named after the
/// program (`life.xtl` draws `life-1.svg`, ...; `-e` text draws
/// `eval-1.svg`) in `--draw DIR`, else `XETAL_DRAW`, else the current
/// directory; each path written is reported on stderr.
fn install_drawing(draw: Option<String>, events: Option<String>, command: &Command) {
    let dir = draw
        .or_else(|| std::env::var("XETAL_DRAW").ok())
        .unwrap_or_else(|| ".".into());
    let file = match command {
        Command::Run { file, .. } => Some(file.as_str()),
        Command::Eval(args) => args.input.file.as_deref(),
        _ => None,
    };
    let stem = file
        .and_then(|f| std::path::Path::new(f).file_stem())
        .map_or_else(
            || command.stage().to_string(),
            |s| s.to_string_lossy().into_owned(),
        );
    let notify = |path: &std::path::Path| eprintln!("drawn {}", path.display());
    let script = match events.map(std::fs::read_to_string) {
        Some(Ok(lines)) => Some(lines),
        Some(Err(e)) => {
            eprintln!("error[io]: --events: {e}");
            std::process::exit(2);
        }
        None => None,
    };
    let store = xetal_store::Drawing::new(dir, &stem, notify, script.as_deref());
    xetal_store::install(std::sync::Arc::new(store));
}
