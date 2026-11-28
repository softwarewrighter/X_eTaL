//! The `xetal` binary: a thin shell over `xetal-command`, which parses
//! the arguments and runs each command against a host; here the host
//! is the process (its files, standard output and error), and the
//! interactive commands (`repl`, `edit`) take the terminal.

use std::process::ExitCode;

use xetal_base::Diagnostic;
use xetal_command::{Cli, Command, Host, Local};

fn main() -> ExitCode {
    // A closed stdout (`xetal run FILE | head`) ends the run quietly, as
    // it does for cat or grep: Rust ignores SIGPIPE by default, which
    // turns every later write into a panic or an error[io]; the default
    // disposition ends the process with the signal instead.
    sigpipe::reset();
    xetal_tty::install(std::sync::Arc::new(xetal_line::Terminal));
    let cli = xetal_command::parse(std::env::args()).unwrap_or_else(|e| e.exit());
    let draw = cli.draw.clone();
    let events = cli.events.clone();
    xetal_grid::set_ascii(cli.ascii);
    xetal_grid::set_boxed(cli.boxed);
    xetal_system::set_flags(cli.cfg.clone());
    let command = command(cli.command, cli.script);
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
        Command::Debug {
            file,
            seed,
            input,
            screen,
            keys,
            size,
        } => debug(
            file,
            *seed,
            input.clone(),
            (*screen, keys.as_deref().unwrap_or(""), size),
        ),
        Command::Edit {
            file,
            screen: true,
            keys,
            size,
        } => screen(file, keys.as_deref().unwrap_or(""), size),
        Command::Edit { file, .. } => {
            use std::io::IsTerminal;
            if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
                return Err(Diagnostic::new(
                    "no-terminal",
                    "xetal edit needs a terminal",
                ));
            }
            xetal_edit::run(std::path::Path::new(file))
                .map_err(|e| Diagnostic::new("io", e.to_string()))?;
            Ok(String::new())
        }
        _ => xetal_command::run(command, host),
    }
}

/// `xetal edit FILE --screen --keys KEYS --size COLSxROWS`: the
/// editor's screen after the keys, as text.
fn screen(file: &str, keys: &str, size: &str) -> Result<String, Diagnostic> {
    let bad = |m: String| Diagnostic::new("bad-screen", m);
    let size = size
        .split_once('x')
        .and_then(|(c, r)| Some((c.parse::<u16>().ok()?, r.parse::<u16>().ok()?)))
        .filter(|(c, r)| *c > 0 && *r > 0)
        .ok_or_else(|| bad(format!("--size must be COLSxROWS, as 100x32, got {size:?}")))?;
    let keys = xetal_keys::keys(keys).map_err(bad)?;
    let editor = xetal_edit::Editor::open(std::path::Path::new(file))
        .map_err(|e| Diagnostic::new("io", format!("cannot read {file}: {e}")))?;
    Ok(xetal_shell::screen(editor, &keys, size).join("\n"))
}

/// `xetal debug FILE`: on this terminal, or with --screen the screen
/// as text after the keys.
fn debug(
    file: &str,
    seed: u64,
    input: Vec<String>,
    (screen, keys, size): (bool, &str, &str),
) -> Result<String, Diagnostic> {
    let session = xetal_debugtui::Session::open(file, seed, input)
        .map_err(|m| Diagnostic::new("debug", m))?;
    if screen {
        let bad = |m: String| Diagnostic::new("bad-screen", m);
        let size = size
            .split_once('x')
            .and_then(|(c, r)| Some((c.parse::<u16>().ok()?, r.parse::<u16>().ok()?)))
            .filter(|(c, r)| *c > 0 && *r > 0)
            .ok_or_else(|| bad(format!("--size must be COLSxROWS, as 120x32, got {size:?}")))?;
        let keys = xetal_keys::keys(keys).map_err(bad)?;
        return Ok(xetal_debugtui::screen(session, &keys, size).join("\n"));
    }
    use std::io::IsTerminal;
    if !(std::io::stdin().is_terminal() && std::io::stdout().is_terminal()) {
        return Err(Diagnostic::new(
            "no-terminal",
            "xetal debug needs a terminal (or --screen)",
        ));
    }
    xetal_debugtui::run(session).map_err(|e| Diagnostic::new("io", e.to_string()))?;
    Ok(String::new())
}

/// `d` with its file, line and column, if it has a span not yet placed
/// (a stage that reads the source alone: lex, parse, render, ...).
fn placed(d: Diagnostic, command: &Command, host: &Host) -> Diagnostic {
    match (d.place(), d.span, command.source(host)) {
        (None, Some(_), Some(Ok(text))) => d.placed_in(&command.origin(), &text),
        _ => d,
    }
}

/// The command to run: a subcommand, or `run` for a bare script.
fn command(command: Option<Command>, script: Option<String>) -> Command {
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
        (None, Some(file)) => Command::Run {
            file,
            untyped: false,
            seed: None,
            echo: false,
            delay: None,
            context: None,
        },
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
    let store = xetal_store::Drawing::new(dir, &stem, notify);
    let store = match events.map(std::fs::read_to_string) {
        Some(Ok(lines)) => store.scripted(&lines),
        Some(Err(e)) => {
            eprintln!("error[io]: --events: {e}");
            std::process::exit(2);
        }
        None => store,
    };
    xetal_store::install(std::sync::Arc::new(store));
}
