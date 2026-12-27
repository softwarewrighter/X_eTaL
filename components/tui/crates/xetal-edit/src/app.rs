//! Running the editor on the terminal: the settings file read, and the
//! loop that hands it keys and tells it when typing pauses.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use xetal_complete_mode::{Host, Settings};

use crate::{Editor, Flow};

impl Editor {
    /// Complete as `settings` say (`xetal edit` reads the settings file;
    /// a test or the browser keeps the defaults); `wrong` is what the
    /// file had wrong, shown on the status line.
    pub fn complete_as(&mut self, settings: Settings, wrong: &[String]) {
        self.menu = xetal_complete_mode::Menu::new(settings);
        if let Some(first) = wrong.first() {
            self.status = format!("settings: {first}");
        }
    }
}

/// Edit `path` until the user quits.
pub fn run(path: &Path) -> io::Result<()> {
    let mut editor = Editor::open(path)?;
    let (settings, wrong) = Settings::load(Host::Edit);
    editor.complete_as(settings, &wrong);
    xetal_term::with_terminal(|terminal| {
        let (mut last, mut changed) = (Instant::now(), true);
        loop {
            if changed {
                terminal.draw(|f| editor.draw(f))?;
            }
            if !event::poll(Duration::from_millis(50))? {
                changed = editor.idle(last.elapsed().as_millis() as u64);
                continue;
            }
            (last, changed) = (Instant::now(), true);
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
                && editor.handle(key) == Flow::Quit
            {
                return Ok(());
            }
        }
    })
}
