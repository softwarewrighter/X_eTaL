//! The demos' own libraries, seeded among your files, and the versions
//! earlier releases seeded (seeded.txt), so a returning visitor's copy
//! that was never edited is brought up to date while an edited one is
//! kept. `seed` puts them, and the collection's demos' data, there.

/// The libraries the demos import that are not standard ones.
pub const OWN_LIBRARIES: &[(&str, &str)] = &[
    (
        "Hello.xtl",
        include_str!("../../../../../userlibs/Hello.xtl"),
    ),
    (
        "Greetings.xtl",
        include_str!("../../../../../userlibs/Greetings.xtl"),
    ),
    (
        "Repeat.xtlm",
        include_str!("../../../../../userlibs/Repeat.xtlm"),
    ),
    (
        "Apply.xtlm",
        include_str!("../../../../../userlibs/Apply.xtlm"),
    ),
];

/// The versions shipped, a line `path hash` each.
const SHIPPED: &str = include_str!("seeded.txt");

/// Whether `text` is a version of `path` that a release seeded.
pub fn shipped(path: &str, text: &str) -> bool {
    let line = format!("{path} {}", hash(text));
    SHIPPED.lines().any(|l| l == line)
}

/// FNV-1a 64 of the text, in hex, as seeded.txt lists it.
pub fn hash(text: &str) -> String {
    let h = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
}

/// Put the demos' own libraries among your files: `hello-library.xtl`
/// imports `Hello.xtl` from there, as it would from beside it on disk;
/// and the collection's demos' data (`cities.csv`). One already there
/// is kept (your edits), unless it is a version an earlier release
/// seeded, which today's replaces.
pub fn seed() {
    for (path, text) in OWN_LIBRARIES.iter().chain(xetal_collection::DATA) {
        let stale = match xetal_store::read(path) {
            Err(_) => true,
            Ok(stored) => stored != *text && shipped(path, &stored),
        };
        if stale {
            let _ = xetal_store::write(path, text);
        }
    }
}
