//! The modes and the settings file (`~/.config/xetal/config.toml`):
//!
//! ```toml
//! [complete]
//! mode = "auto"          # every host
//! pause_ms = 300         # the list opens after this pause (auto)
//! index_pause_ms = 1000  # libraries not imported join it after this; 0: Tab only
//! [complete.repl]
//! mode = "tab"           # one host's own mode (repl, edit)
//! ```

use std::path::PathBuf;

use crate::mode::{Host, Mode};

/// A host's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub mode: Mode,
    pub pause_ms: u64,
    pub index_pause_ms: u64,
}

impl Settings {
    /// The defaults: `tab` at the REPL, `auto` in the editors; 300 ms
    /// and 1000 ms.
    pub fn default_for(host: Host) -> Settings {
        let mode = match host {
            Host::Repl => Mode::Tab,
            Host::Edit | Host::Web => Mode::Auto,
        };
        Settings {
            mode,
            pause_ms: 300,
            index_pause_ms: 1000,
        }
    }

    /// The settings in `text` (a settings file) for `host`, and what in
    /// it was wrong (ignored, the default kept).
    pub fn parse(text: &str, host: Host) -> (Settings, Vec<String>) {
        let mut s = Settings::default_for(host);
        let mut wrong = Vec::new();
        let table = match text.parse::<toml::Table>() {
            Ok(t) => t,
            Err(e) => {
                return (
                    s,
                    vec![format!("the settings file is not TOML: {}", e.message())],
                );
            }
        };
        let Some(complete) = table.get("complete").and_then(|v| v.as_table()) else {
            return (s, wrong);
        };
        let own = match host {
            Host::Repl => "repl",
            Host::Edit => "edit",
            Host::Web => "web",
        };
        let own = complete.get(own).and_then(|v| v.as_table());
        for t in [Some(complete), own].into_iter().flatten() {
            s.read(t, &mut wrong);
        }
        (s, wrong)
    }

    fn read(&mut self, t: &toml::Table, wrong: &mut Vec<String>) {
        if let Some(v) = t.get("mode") {
            match v.as_str().and_then(Mode::parse) {
                Some(m) => self.mode = m,
                None => {
                    let shown = v
                        .as_str()
                        .map_or_else(|| v.type_str().to_string(), |s| format!("\"{s}\""));
                    wrong.push(format!("[complete] mode is auto, tab or off, not {shown}"))
                }
            }
        }
        for (key, slot) in [
            ("pause_ms", &mut self.pause_ms),
            ("index_pause_ms", &mut self.index_pause_ms),
        ] {
            match t
                .get(key)
                .map(|v| v.as_integer().and_then(|n| u64::try_from(n).ok()))
            {
                Some(Some(n)) => *slot = n,
                Some(None) => wrong.push(format!("[complete] {key} is a number of milliseconds")),
                None => {}
            }
        }
    }

    /// The settings file: `$XDG_CONFIG_HOME/xetal/config.toml`, else
    /// `~/.config/xetal/config.toml`.
    pub fn path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(base.join("xetal").join("config.toml"))
    }

    /// The settings for `host` from the settings file (the defaults when
    /// there is none), and what in it was wrong.
    pub fn load(host: Host) -> (Settings, Vec<String>) {
        match Settings::path().and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(text) => Settings::parse(&text, host),
            None => (Settings::default_for(host), Vec::new()),
        }
    }
}
