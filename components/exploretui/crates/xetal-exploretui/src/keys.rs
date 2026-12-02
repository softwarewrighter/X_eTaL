//! The keys: typing and moving in the text (the focus follows the
//! cursor), Tab to the values and back, Ctrl-T the tree, Enter on a
//! value goes to its expression, Esc or Ctrl-Q quits.

use xetal_keys::{Code, Key};

use crate::{Flow, Pane, Session};

impl Session {
    /// One key: an edit, a move, a choice among the values, or quit.
    pub fn handle(&mut self, key: Key) -> Flow {
        match (key.code, key.ctrl) {
            (Code::Esc, _) | (Code::Char('q'), true) => return Flow::Quit,
            (Code::Tab | Code::BackTab, _) => self.switch(),
            (Code::Char('t'), true) => self.tree = !self.tree,
            _ if self.pane == Pane::Values => self.choose(key.code),
            _ => self.edit(key),
        }
        Flow::Go
    }

    /// To the values at the expression in focus, or back to the text.
    fn switch(&mut self) {
        self.pane = match self.pane {
            Pane::Text => {
                self.row = self.focus_row().unwrap_or(self.row);
                Pane::Values
            }
            Pane::Values => Pane::Text,
        };
    }

    /// Up and down the values; Enter goes to the row's expression.
    fn choose(&mut self, code: Code) {
        let last = self.rows().saturating_sub(1);
        self.row = match code {
            Code::Up => self.row.saturating_sub(1),
            Code::Down => (self.row + 1).min(last),
            Code::PageUp => self.row.saturating_sub(10),
            Code::PageDown => (self.row + 10).min(last),
            Code::Home => 0,
            Code::End => last,
            Code::Enter => return self.go_to_row(),
            _ => self.row,
        };
    }

    /// Back to the text, the cursor at the chosen expression's start.
    fn go_to_row(&mut self) {
        let start = self.focus().map_or(0, |n| n.start);
        let text = self.buffer.text();
        self.buffer = xetal_buffer::Buffer::new(&text);
        for _ in text.get(..start).unwrap_or("").chars() {
            self.buffer.right();
        }
        self.pane = Pane::Text;
    }

    /// A key in the text: an edit marks it to run again; a move only
    /// moves the focus.
    fn edit(&mut self, key: Key) {
        let b = &mut self.buffer;
        match key.code {
            Code::Char(c) if !key.ctrl => b.insert(c),
            Code::Enter => b.newline(),
            Code::Backspace => b.backspace(),
            Code::Delete => b.delete(),
            Code::Left => return b.left(),
            Code::Right => return b.right(),
            Code::Up => return b.up(),
            Code::Down => return b.down(),
            Code::Home => return b.home(),
            Code::End => return b.end(),
            _ => return,
        }
        self.stale = true;
    }
}
