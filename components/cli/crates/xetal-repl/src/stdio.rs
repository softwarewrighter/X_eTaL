//! The session on standard input and output. On a terminal the line is
//! edited live, drawn decorated as it is typed, with history
//! (`xetal-line`); otherwise lines are read plainly (a prompt only when
//! input is a terminal), so piped sessions print just results.

use std::io::{BufRead, IsTerminal, Write};

use crate::{Reply, Session};

/// The session with the live line editor.
fn live() -> std::io::Result<()> {
    let (mut session, mut line, mut more) =
        (Session::default(), xetal_line::Line::default(), false);
    let (settings, wrong) = xetal_line::Settings::load(xetal_line::Host::Repl);
    line.complete_as(settings);
    wrong.iter().for_each(|w| eprintln!("settings: {w}"));
    loop {
        let prompt = if more { "    ...  " } else { "xetal> " };
        let Some(text) = xetal_line::read_line(&mut line, prompt)? else {
            return Ok(());
        };
        if let Some(reply) = line.command(&text).filter(|_| !more) {
            print!("{reply}");
            continue;
        }
        for import in line.take_imports() {
            println!("+ {import}");
            if let Reply::Done { out, err } = session.feed(&import) {
                print!("{out}");
                eprint!("{err}");
            }
        }
        more = match session.feed(&text) {
            Reply::More => true,
            Reply::Done { out, err } => {
                print!("{out}");
                eprint!("{err}");
                false
            }
        };
        line.set_session(&session.accepted);
    }
}

fn prompt(more: bool) {
    print!("{}", if more { "    ...  " } else { "xetal> " });
    let _ = std::io::stdout().flush();
}

/// Read lines until end of input; results go to stdout, warnings and
/// errors to stderr.
pub fn stdio() -> std::io::Result<()> {
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        return live();
    }
    let tty = std::io::stdin().is_terminal();
    let mut session = Session::default();
    if tty {
        prompt(false);
    }
    for line in std::io::stdin().lock().lines() {
        let more = match session.feed(&line?) {
            Reply::More => true,
            Reply::Done { out, err } => {
                print!("{out}");
                eprint!("{err}");
                false
            }
        };
        if tty {
            prompt(more);
        }
    }
    Ok(())
}
