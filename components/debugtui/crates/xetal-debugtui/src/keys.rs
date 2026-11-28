//! The keys: the stepping keys of most debuggers (F5 continue, F10
//! over, F11 in, Shift-F11 out, Shift-F5 back, F9 a breakpoint), each
//! with a letter for terminals that keep the F keys; the cursor; the
//! source tabs; watches typed at a prompt; the viewer.

use xetal_arrayview::Kind;
use xetal_keys::{Code, Key};

use crate::{Flow, Session, Tab};

impl Session {
    /// One key: a step, a breakpoint, a move, a watch, a view, or quit.
    pub fn handle(&mut self, key: Key) -> Flow {
        if self.prompt.is_some() {
            self.typed(key);
            return Flow::Go;
        }
        let step = |s: &mut Session, f: fn(&mut Session)| {
            f(s);
            s.stopped();
        };
        match (key.code, key.shift, key.ctrl) {
            (Code::Char('q'), _, _) => return Flow::Quit,
            (Code::F(5), true, _) | (Code::Char('b'), false, false) => {
                step(self, |s| s.stop = s.dbg.step_back())
            }
            (Code::F(5), false, _) | (Code::Char('c'), false, false) => {
                step(self, |s| s.stop = s.dbg.resume())
            }
            (Code::F(10), ..) | (Code::Char('n'), false, false) => {
                step(self, |s| s.stop = s.dbg.step_over())
            }
            (Code::F(11), true, _) | (Code::Char('o'), false, false) => {
                step(self, |s| s.stop = s.dbg.step_out())
            }
            (Code::F(11), false, _) | (Code::Char('s'), false, false) => {
                step(self, |s| s.stop = s.dbg.step_in())
            }
            (Code::Char('r'), false, false) => step(self, |s| s.stop = s.dbg.reverse_continue()),
            (Code::F(9), ..) | (Code::Char(' '), ..) => self.toggle(),
            (Code::Char('w'), false, false) => self.prompt = Some(String::new()),
            (Code::Char('x'), false, false) => {
                self.watches.pop();
                self.stopped();
            }
            (Code::Char('v'), false, false) => self.cycle_view(),
            (Code::Tab, ..) => self.next_tab(),
            _ => self.moved(key.code),
        }
        Flow::Go
    }

    /// A key at the watch prompt: typing, Enter adds it, Escape drops it.
    fn typed(&mut self, key: Key) {
        let Some(text) = self.prompt.as_mut() else {
            return;
        };
        match key.code {
            Code::Char(c) if !key.ctrl => text.push(c),
            Code::Backspace => drop(text.pop()),
            Code::Enter => {
                let w = std::mem::take(text);
                self.prompt = None;
                if !w.trim().is_empty() {
                    self.watches.push(w.trim().to_string());
                }
                self.stopped();
            }
            Code::Esc => self.prompt = None,
            _ => {}
        }
    }

    /// A breakpoint set or cleared on the cursor's line, in the file or,
    /// in the expanded tab, in its expansion.
    fn toggle(&mut self) {
        let file = match self.tab {
            Tab::Expanded => xetal_debug::expanded(&self.file),
            _ => self.file.clone(),
        };
        let lines = self.breakpoints.entry(file.clone()).or_default();
        if !lines.remove(&self.cursor) {
            lines.insert(self.cursor);
        }
        let lines: Vec<usize> = lines.iter().copied().collect();
        self.dbg.set_breakpoints(&file, &lines);
    }

    /// The cursor moved by a line, a page, or to an end.
    fn moved(&mut self, code: Code) {
        let last = self.text().lines().count().max(1);
        self.cursor = match code {
            Code::Up => self.cursor.saturating_sub(1),
            Code::Down => self.cursor + 1,
            Code::PageUp => self.cursor.saturating_sub(10),
            Code::PageDown => self.cursor + 10,
            Code::Home => 1,
            Code::End => last,
            _ => self.cursor,
        }
        .clamp(1, last);
    }

    /// The next source tab: written, decorated, then the expansion when
    /// the file has macro calls.
    fn next_tab(&mut self) {
        let expanded = self.dbg.expansion(&self.file).is_some();
        self.tab = match self.tab {
            Tab::Written => Tab::Rendered,
            Tab::Rendered if expanded => Tab::Expanded,
            _ => Tab::Written,
        };
        if let Some(line) = self.stop_line() {
            self.cursor = line;
        }
    }

    /// The viewer: closed, a grid, slices, then closed again.
    fn cycle_view(&mut self) {
        self.viewer = match self.viewer {
            None => Some(Kind::Grid),
            Some(Kind::Grid) => Some(Kind::Slices),
            Some(_) => None,
        };
        self.stopped();
    }
}
