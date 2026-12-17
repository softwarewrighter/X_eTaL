//! What is not a regular file has no length and cannot be sought in: a
//! pipe (`cat f | xetal run p.xtl`, read as `/dev/stdin`) is read to its
//! end, and a range of it in order.
#![cfg(unix)]

use std::io::{Read, Write};
use std::os::fd::AsRawFd;

use xetal_store::{Disk, Store};

/// What `read` gives for the path of a pipe holding "abcdef".
fn piped<T>(read: impl Fn(&str) -> T) -> T {
    let (reader, mut writer) = std::io::pipe().unwrap();
    writer.write_all(b"abcdef").unwrap();
    drop(writer);
    read(&format!("/dev/fd/{}", reader.as_raw_fd()))
}

#[test]
fn a_whole_pipe_is_read_to_its_end() {
    let part = piped(|p| Disk.get_bytes(p, None)).unwrap();
    assert_eq!((part.bytes, part.size), (b"abcdef".to_vec(), 6));
}

#[test]
fn a_range_of_a_pipe_is_read_in_order() {
    let part = piped(|p| Disk.get_bytes(p, Some((2, 3)))).unwrap();
    assert_eq!(part.bytes, b"cde");
    assert!(part.size >= 5);
    // Past its end: what there is, and how long it was.
    let part = piped(|p| Disk.get_bytes(p, Some((4, 9)))).unwrap();
    assert_eq!((part.bytes, part.size), (b"ef".to_vec(), 6));
}

#[test]
fn a_pipe_has_no_size() {
    let error = piped(|p| Disk.get_bytes(p, Some((0, 0)))).unwrap_err();
    assert!(error.contains("no size"), "{error}");
}

/// A redirected file is read from where it has been read to, as any
/// program reads its standard input.
#[test]
fn a_whole_read_goes_on_from_where_the_file_is() {
    let path = std::env::temp_dir().join(format!("xetal-pipes-{}", std::process::id()));
    std::fs::write(&path, "abcdef").unwrap();
    let mut file = std::fs::File::open(&path).unwrap();
    file.read_exact(&mut [0; 2]).unwrap();
    let fd = format!("/dev/fd/{}", file.as_raw_fd());
    let part = Disk.get_bytes(&fd, None).unwrap();
    std::fs::remove_file(&path).unwrap();
    // Linux opens the file anew (from its start); macOS shares the place.
    let want: &[u8] = if cfg!(target_os = "linux") {
        b"abcdef"
    } else {
        b"cdef"
    };
    assert_eq!(part.bytes, want);
}
