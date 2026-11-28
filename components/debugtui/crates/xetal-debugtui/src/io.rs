//! The session's ends: the program's output kept for the output pane,
//! and the lines it reads given on the command line (the terminal is
//! the debugger's own).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Write;
use std::rc::Rc;
use std::sync::Mutex;

use xetal_store::{Disk, Store};

/// The program's output, kept for the output pane.
pub(crate) struct Kept(pub(crate) Rc<RefCell<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The disk, with the lines `--input` gives for `[]R_EAD` (the terminal
/// is the debugger's).
pub(crate) struct Typed(pub(crate) Mutex<VecDeque<String>>);

impl Store for Typed {
    fn get(&self, path: &str) -> Result<String, String> {
        Disk.get(path)
    }

    fn put(&self, path: &str, text: &str) -> Result<(), String> {
        Disk.put(path, text)
    }

    fn line(&self) -> Result<String, String> {
        let mut lines = self.0.lock().map_err(|e| e.to_string())?;
        lines
            .pop_front()
            .ok_or_else(|| "no more input: give the lines it reads with --input".into())
    }
}
