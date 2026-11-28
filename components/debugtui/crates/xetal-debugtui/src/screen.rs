//! The session on a terminal, or its screen as text after given keys
//! (`xetal debug FILE --screen --keys KEYS`), which the goldens pin.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use xetal_keys::Key;

use crate::{Flow, Session};

/// The screen, `cols` by `rows`, after `keys` (none after a quit), as
/// text: each row's cells, trailing blanks dropped.
pub fn screen(mut session: Session, keys: &[Key], (cols, rows): (u16, u16)) -> Vec<String> {
    for key in keys {
        if session.handle(*key) == Flow::Quit {
            break;
        }
    }
    let Ok(mut terminal) = Terminal::new(TestBackend::new(cols, rows));
    let _ = terminal.draw(|f| session.draw(f));
    text(terminal.backend().buffer())
}

fn text(buffer: &Buffer) -> Vec<String> {
    let area = buffer.area;
    let row = |y: u16| {
        let cells: String = (0..area.width)
            .map(|x| buffer[(area.x + x, area.y + y)].symbol())
            .collect();
        cells.trim_end().to_string()
    };
    (0..area.height).map(row).collect()
}

/// Debug on this terminal until q.
#[cfg(feature = "terminal")]
pub fn run(mut session: Session) -> std::io::Result<()> {
    use ratatui::crossterm::event::{self, Event, KeyEventKind};
    xetal_term::with_terminal(|terminal| {
        loop {
            terminal.draw(|f| session.draw(f))?;
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
                && session.handle(Key::from(key)) == Flow::Quit
            {
                return Ok(());
            }
        }
    })
}
