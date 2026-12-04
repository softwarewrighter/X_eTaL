//! Files as bytes: the disk store, which reads and writes them as they
//! are, and bytes through the store in use (a text in an encoding,
//! ST7).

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

    fn get_bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(path).map_err(|e| format!("{path}: {e}"))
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
    crate::current::current().get_bytes(path)
}

/// Write `bytes` to `path` in the store in use; a run gone back to an
/// earlier point does not write again (as `write`).
pub fn write_bytes(path: &str, bytes: &[u8]) -> Result<(), String> {
    match xetal_replay::admit_write(path) {
        true => crate::current::current().put_bytes(path, bytes),
        false => Ok(()),
    }
}
