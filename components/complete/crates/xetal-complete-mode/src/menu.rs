//! The list's keys and the pauses, the same in every host: the host
//! maps its key to a [`Press`], does what the [`Act`] says, and asks
//! [`Menu::due`] while typing pauses.

use crate::mode::Mode;
use crate::settings::Settings;

/// A key, as the list sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Tab,
    Enter,
    Up,
    Down,
    Escape,
    CtrlG,
    Other,
}

/// What the host does after a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Write candidate `n` (the list is closed).
    Accept(usize),
    /// Candidate `n` is now the chosen one.
    Chose(usize),
    /// The list closed; the key is taken.
    Closed,
    /// No list: complete the word now, every tier (Tab in `tab`, or in
    /// `auto` before the pause; after Escape or Ctrl-G Tab is the host's).
    Complete,
    /// The mode stepped down for the session (Ctrl-G with no list): say so.
    Stepped(Mode),
    /// Not the list's: the host handles the key (the list, if it was
    /// open, is closed).
    Pass,
}

/// The list's state in a host: the mode for this session, the list open
/// (its word's start, its length, the chosen candidate), the word Escape
/// closed it for, and how far the pause has come.
#[derive(Debug, Clone)]
pub struct Menu {
    pub settings: Settings,
    pub(crate) mode: Mode,
    pub(crate) open: Option<(usize, usize, usize)>,
    pub(crate) muted: Option<usize>,
    /// 0: waiting for the pause; 1: shown without the index; 2: done.
    pub(crate) stage: u8,
}

impl Menu {
    pub fn new(settings: Settings) -> Menu {
        Menu {
            settings,
            mode: settings.mode,
            open: None,
            muted: None,
            stage: 2,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Set the mode for this session (`)complete tab`); the list closes.
    pub fn set_mode(&mut self, mode: Mode) {
        (self.mode, self.open, self.stage) = (mode, None, 2);
    }

    /// The chosen candidate, when the list is open.
    pub fn chosen(&self) -> Option<usize> {
        self.open.map(|(_, _, i)| i)
    }

    /// Open the list for the word at `start` with `len` candidates; false
    /// (and closed) when there are none or Escape closed it for that word.
    pub fn show(&mut self, start: usize, len: usize) -> bool {
        let shown = len > 0 && self.muted != Some(start) && self.mode != Mode::Off;
        self.open = shown.then_some((start, len, 0));
        shown
    }

    pub fn close(&mut self) {
        self.open = None;
    }
}
