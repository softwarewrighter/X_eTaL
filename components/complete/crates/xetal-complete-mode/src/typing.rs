//! How typing and keys move the menu: the pause after a name is typed,
//! and what each key does to the list.

use crate::menu::{Act, Menu, Press};
use crate::mode::Mode;

impl Menu {
    /// The text changed; `word` is the start of the word at the cursor,
    /// if a name is being typed. In `auto` the pause starts again.
    pub fn edited(&mut self, word: Option<usize>) {
        if self.muted.is_some() && self.muted != word {
            self.muted = None;
        }
        let waiting = word.is_some() && self.mode == Mode::Auto && self.muted.is_none();
        self.stage = if waiting { 0 } else { 2 };
        if word.is_none() {
            self.open = None;
        }
    }

    /// After `quiet` milliseconds without a key: `Some(false)` to open the
    /// list without the library index, `Some(true)` to open it with the
    /// index, once each; `None` while there is nothing to do.
    pub fn due(&mut self, quiet: u64) -> Option<bool> {
        let s = self.settings;
        let index = s.index_pause_ms > 0 && quiet >= s.index_pause_ms.max(s.pause_ms);
        match self.stage {
            0 | 1 if index => {
                self.stage = 2;
                Some(true)
            }
            0 if quiet >= s.pause_ms => {
                self.stage = 1;
                Some(false)
            }
            _ => None,
        }
    }

    /// A key: what the host does with it.
    pub fn key(&mut self, press: Press) -> Act {
        let Some((start, len, i)) = self.open else {
            return match press {
                Press::CtrlG => {
                    self.mode = self.mode.down();
                    self.stage = 2;
                    Act::Stepped(self.mode)
                }
                Press::Tab if self.mode == Mode::Tab || self.stage < 2 => Act::Complete,
                _ => Act::Pass,
            };
        };
        let act = match press {
            Press::Tab | Press::Enter => Act::Accept(i),
            Press::Down => Act::Chose((i + 1) % len),
            Press::Up => Act::Chose((i + len - 1) % len),
            Press::Escape | Press::CtrlG => {
                (self.muted, self.stage) = (Some(start), 2);
                Act::Closed
            }
            Press::Other => Act::Pass,
        };
        self.open = match act {
            Act::Chose(n) => Some((start, len, n)),
            _ => None,
        };
        act
    }
}
