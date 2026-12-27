//! Reading one line on a terminal: raw mode only while the line is
//! being typed, the line redrawn in place after every key, and the
//! completion row under it when typing pauses (`auto`).

use std::io::{self, Write};

use std::time::{Duration, Instant};

use ratatui::crossterm::cursor::{MoveToColumn, MoveUp};
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::terminal::{self, Clear, ClearType};
use ratatui::crossterm::{execute, queue};

use crate::{Line, Outcome};

/// Read a line after `prompt`; `None` at the end of input (Ctrl-D).
pub fn read_line(line: &mut Line, prompt: &str) -> io::Result<Option<String>> {
    terminal::enable_raw_mode()?;
    let result = edit(line, prompt);
    terminal::disable_raw_mode()?;
    println!();
    result
}

fn edit(line: &mut Line, prompt: &str) -> io::Result<Option<String>> {
    let mut out = io::stdout();
    let (mut last, mut changed) = (Instant::now(), true);
    loop {
        if changed {
            draw(&mut out, line, prompt)?;
        }
        if !event::poll(Duration::from_millis(50))? {
            changed = line.idle(last.elapsed().as_millis() as u64);
            continue;
        }
        (last, changed) = (Instant::now(), true);
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        let done = match line.handle(key) {
            Outcome::Editing => continue,
            Outcome::Submit(text) => Some(text),
            Outcome::End => None,
        };
        execute!(out, Clear(ClearType::FromCursorDown))?;
        return Ok(done);
    }
}

/// The line, and under it the candidates (or a notice) when there are
/// any, the cursor back on the line.
fn draw(out: &mut io::Stdout, line: &Line, prompt: &str) -> io::Result<()> {
    let (text, col) = line.draw(prompt);
    queue!(out, MoveToColumn(0), Clear(ClearType::FromCursorDown))?;
    write!(out, "{text}")?;
    if let Some(below) = line.below() {
        write!(out, "\r\n\x1b[2m{below}\x1b[0m")?;
        queue!(out, MoveUp(1))?;
    }
    execute!(out, MoveToColumn(col as u16))
}
