//! The REPL's completion modes and list (docs/completion-design.md
//! section 3), on the shared [`Menu`]: in `tab` (the REPL's default) Tab
//! completes and cycles; in `auto` the candidates show in a row under
//! the line once typing pauses, Up and Down choose, Tab or Enter
//! accepts; Escape closes it for the word, Ctrl-G closes it or steps
//! the mode down; in `off` Tab indents. `)complete` shows and sets it.

use xetal_complete_mode::{Act, Host, Menu, Mode, Press, Settings};
use xetal_complete_words::word_start;
use xetal_keys::{Code, Key};

use crate::{Line, Outcome};

/// The REPL's menu, with the REPL's defaults.
#[derive(Debug, Clone)]
pub(crate) struct ReplMenu(pub Menu);

impl Default for ReplMenu {
    fn default() -> Self {
        ReplMenu(Menu::new(Settings::default_for(Host::Repl)))
    }
}

impl Line {
    /// Complete as `settings` say (the REPL reads the settings file).
    pub fn complete_as(&mut self, settings: Settings) {
        self.menu = ReplMenu(Menu::new(settings));
    }

    /// The reply to `)complete [auto|tab|off]`, if `input` is one: the
    /// mode and pauses, or the mode set for this session.
    pub fn command(&mut self, input: &str) -> Option<String> {
        let words: Vec<&str> = input.split_whitespace().collect();
        let s = self.menu.0.settings;
        match words.as_slice() {
            [")complete"] => Some(format!(
                "completion: {} (the list after {} ms, the libraries after {} ms); )complete auto, tab or off sets it\n",
                self.menu.0.mode().name(),
                s.pause_ms,
                s.index_pause_ms
            )),
            [")complete", name] => Some(match Mode::parse(name) {
                Some(mode) => {
                    self.menu.0.set_mode(mode);
                    self.list = None;
                    format!("completion: {name} for this session\n")
                }
                None => format!("`)complete {name}`: the mode is auto, tab or off\n"),
            }),
            _ => None,
        }
    }

    /// Typing has paused for `quiet` milliseconds: in `auto`, show the
    /// candidates when due. True when the row under the line changed.
    pub fn idle(&mut self, quiet: u64) -> bool {
        let Some(index) = self.menu.0.due(quiet) else {
            return false;
        };
        self.list = self
            .found(index)
            .filter(|c| self.menu.0.show(c.start, c.candidates.len()))
            .map(|c| (c, index));
        true
    }

    /// The row under the line: the candidates, the chosen one in
    /// brackets, or a notice (Ctrl-G's).
    pub fn below(&self) -> Option<String> {
        if let Some(notice) = &self.notice {
            return Some(notice.clone());
        }
        let (c, _) = self.list.as_ref()?;
        let chosen = self.menu.0.chosen().unwrap_or(0);
        let shown = c
            .candidates
            .iter()
            .take(8)
            .enumerate()
            .map(|(i, k)| match i == chosen {
                true => format!("[{}]", k.label),
                false => k.label.clone(),
            });
        Some(shown.collect::<Vec<_>>().join("  "))
    }

    /// Handle one key (a terminal's event, or a [`Key`] the host made):
    /// the list's first, then the line editor's.
    pub fn handle(&mut self, key: impl Into<Key>) -> Outcome {
        let key = key.into();
        self.notice = None;
        let press = match (key.code, key.ctrl) {
            (Code::Char('g'), true) => Press::CtrlG,
            (Code::Tab, _) if self.cycle.is_some() => return self.edit_key(key),
            (Code::Tab, _) => Press::Tab,
            (Code::Enter | Code::Up | Code::Down | Code::Esc, _) if self.list.is_none() => {
                Press::Other
            }
            (Code::Enter, _) => Press::Enter,
            (Code::Up, _) => Press::Up,
            (Code::Down, _) => Press::Down,
            (Code::Esc, _) => Press::Escape,
            _ => Press::Other,
        };
        match self.menu.0.key(press) {
            Act::Accept(i) => self.write(i),
            Act::Chose(_) => {}
            Act::Closed => self.list = None,
            Act::Complete => return self.edit_key(key),
            Act::Stepped(mode) => {
                self.notice = Some(format!(
                    "completion: {} for this session (Ctrl-G)",
                    mode.name()
                ))
            }
            Act::Pass if press == Press::Tab => "  ".chars().for_each(|c| self.buffer.insert(c)),
            Act::Pass => {
                self.list = None;
                let out = self.edit_key(key);
                self.edited(key);
                return out;
            }
        }
        Outcome::Editing
    }

    /// After the line editor took `key`: a name being typed waits for
    /// the pause, or refines the list open.
    fn edited(&mut self, key: Key) {
        let named = matches!(key.code, Code::Char(c) if !key.ctrl && (c.is_ascii_alphanumeric() || "_:[]!<".contains(c)));
        let text = self.text();
        let word = named
            .then(|| word_start(&text, self.buffer.offset()))
            .flatten();
        self.menu.0.edited(word);
        if let (Some(index), Some(_)) = (self.list.as_ref().map(|(_, i)| *i), word) {
            self.list = self
                .found(index)
                .filter(|c| self.menu.0.show(c.start, c.candidates.len()))
                .map(|c| (c, index));
        }
    }
}
