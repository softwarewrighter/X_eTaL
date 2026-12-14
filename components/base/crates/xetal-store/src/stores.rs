//! What a store is.

use std::io::BufRead;

use xetal_binary::Part;

/// A place files are read from and written to, by path, and where a
/// line typed at the keyboard comes from (`[]R_EAD`).
pub trait Store: Send + Sync {
    fn get(&self, path: &str) -> Result<String, String>;
    fn put(&self, path: &str, text: &str) -> Result<(), String>;

    /// The file's bytes, all of them or the range `part` (offset,
    /// length; clipped to the end), with the file's length: for a text
    /// in another encoding (ST7) and files of bytes (T12). A store that
    /// keeps text gives its text's UTF-8, or the bytes it marked.
    fn get_bytes(&self, path: &str, part: Option<(u64, u64)>) -> Result<Part, String> {
        let text = self.get(path)?;
        Ok(Part::cut(xetal_binary::from_text(text), part))
    }

    /// Write bytes. A store that keeps text keeps UTF-8 as text and
    /// other bytes marked (`xetal_binary::to_text`).
    fn put_bytes(&self, path: &str, bytes: &[u8]) -> Result<(), String> {
        self.put(path, &xetal_binary::to_text(bytes))
    }

    /// A line typed at the keyboard, without its newline; standard
    /// input unless the store knows better (the browser asks).
    fn line(&self) -> Result<String, String> {
        let mut line = String::new();
        match std::io::stdin().lock().read_line(&mut line) {
            Ok(0) => Err("no more input".into()),
            Ok(_) => Ok(line.trim_end_matches(['\n', '\r']).to_string()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Show a picture (an SVG document, `[]S_HOW`): the host decides
    /// how (numbered files on the command line, a pane in the browser).
    fn show(&self, _svg: &str) -> Result<(), String> {
        Err("this host has no place to show pictures".into())
    }

    /// The pictures shown since they were last taken, in order; a store
    /// that keeps none (files on disk) gives none.
    fn take_shown(&self) -> Vec<String> {
        Vec::new()
    }
}
