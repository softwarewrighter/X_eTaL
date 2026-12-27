//! The modes, and the hosts that read the settings.

/// When completion offers itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The list opens by itself after the pause.
    Auto,
    /// Nothing opens by itself; Tab completes.
    Tab,
    /// No completion; Tab does what it did before.
    Off,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Auto => "auto",
            Mode::Tab => "tab",
            Mode::Off => "off",
        }
    }

    pub fn parse(name: &str) -> Option<Mode> {
        [Mode::Auto, Mode::Tab, Mode::Off]
            .into_iter()
            .find(|m| m.name() == name)
    }

    /// One step quieter (Ctrl-G): auto becomes tab; tab and off stay.
    pub fn down(self) -> Mode {
        match self {
            Mode::Auto => Mode::Tab,
            m => m,
        }
    }
}

/// Which host reads the settings: its default mode and its own table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Host {
    Repl,
    Edit,
    Web,
}
