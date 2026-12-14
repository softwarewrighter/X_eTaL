//! Files of bytes (T12): a range read from the disk by seeking, and
//! bytes that are not UTF-8 kept by a store that keeps text.

use xetal_store::{Disk, Memory, Store};

#[test]
fn the_disk_reads_a_range_and_the_length() {
    let dir = std::env::temp_dir().join(format!("xetal-bytes-{}", std::process::id()));
    let path = dir.join("range.bin").display().to_string();
    let all: Vec<u8> = (0..=255).collect();
    Disk.put_bytes(&path, &all).unwrap();
    let part = Disk.get_bytes(&path, Some((250, 10))).unwrap();
    assert_eq!(
        (part.bytes, part.size),
        (vec![250, 251, 252, 253, 254, 255], 256)
    );
    assert_eq!(Disk.get_bytes(&path, None).unwrap().bytes, all);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_text_store_keeps_any_bytes() {
    let store = Memory::default();
    let bytes = [0xc3, 0x28, 0xff, 0x00];
    store.put_bytes("b.bin", &bytes).unwrap();
    assert_eq!(store.get_bytes("b.bin", None).unwrap().bytes, bytes);
    assert_eq!(
        store.get_bytes("b.bin", Some((1, 2))).unwrap().bytes,
        [0x28, 0xff]
    );
    store.put_bytes("t.txt", b"text").unwrap();
    assert_eq!(store.get("t.txt").unwrap(), "text");
}
