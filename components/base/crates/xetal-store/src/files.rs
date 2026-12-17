//! Files as bytes: the disk store, which reads and writes them as they
//! are, and bytes through the store in use (a text in an encoding,
//! ST7).

use xetal_binary::Part;

use crate::Store;

/// The file system; writing makes missing directories.
pub struct Disk;

impl Store for Disk {
    fn get(&self, path: &str) -> Result<String, String> {
        std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
    }

    fn put(&self, path: &str, text: &str) -> Result<(), String> {
        self.put_bytes(path, text.as_bytes())
    }

    /// All of it is read to its end, whatever its length says (a pipe's
    /// is 0). A range of a file is read by seeking, never reading the
    /// rest (RX1); a pipe or a device cannot seek and has no length, so
    /// a range of one is read in order, as far as the range goes.
    fn get_bytes(&self, path: &str, part: Option<(u64, u64)>) -> Result<Part, String> {
        use std::io::{Read, Seek, SeekFrom};
        let fail = |e: std::io::Error| format!("{path}: {e}");
        let Some((at, len)) = part else {
            let bytes = std::fs::read(path).map_err(fail)?;
            return Ok(Part::cut(bytes, None));
        };
        let mut file = std::fs::File::open(path).map_err(fail)?;
        let about = file.metadata().map_err(fail)?;
        let mut bytes = Vec::new();
        if about.is_file() {
            let size = about.len();
            file.seek(SeekFrom::Start(at.min(size))).map_err(fail)?;
            file.take(len).read_to_end(&mut bytes).map_err(fail)?;
            return Ok(Part { bytes, size });
        }
        if len == 0 {
            return Err(format!("{path}: not a regular file, so it has no size"));
        }
        let end = at.saturating_add(len);
        file.take(end).read_to_end(&mut bytes).map_err(fail)?;
        Ok(Part::cut(bytes, part))
    }

    fn put_bytes(&self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let dir = std::path::Path::new(path).parent();
        if let Some(dir) = dir.filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| format!("{path}: {e}"))?;
        }
        std::fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))
    }
}

/// The bytes of the file at `path` in the store in use.
pub fn read_bytes(path: &str) -> Result<Vec<u8>, String> {
    read_part(path, None).map(|p| p.bytes)
}

/// The range `part` (offset, length) of the file at `path`, or all of
/// it, with the file's length, in the store in use (T12).
pub fn read_part(path: &str, part: Option<(u64, u64)>) -> Result<Part, String> {
    crate::current::current().get_bytes(path, part)
}

/// Write `bytes` to `path` in the store in use; a run gone back to an
/// earlier point does not write again (as `write`).
pub fn write_bytes(path: &str, bytes: &[u8]) -> Result<(), String> {
    match xetal_replay::admit_write(path) {
        true => crate::current::current().put_bytes(path, bytes),
        false => Ok(()),
    }
}
