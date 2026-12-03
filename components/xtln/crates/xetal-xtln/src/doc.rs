//! Doc comments (XN4): the `##` lines just above an entry, and the
//! file's own block (`##` lines at the top, then a blank line).

/// The text of a `##` line, or `None` for any other line.
fn doc_text(line: &str) -> Option<String> {
    let rest = line.trim_start().strip_prefix("##")?;
    Some(
        rest.strip_prefix(' ')
            .unwrap_or(rest)
            .trim_end()
            .to_string(),
    )
}

/// The `##` lines directly above byte `at` of `src` (on the line it
/// starts), in order.
pub(crate) fn above(src: &str, at: usize) -> Vec<String> {
    let before = &src[..at.min(src.len())];
    let start = before.rfind('\n').map_or(0, |i| i + 1);
    let mut out: Vec<String> = before[..start].lines().rev().map_while(doc_text).collect();
    out.reverse();
    out
}

/// The file's own block: the `##` lines it starts with, when a blank
/// line follows them (else they document the first entry).
pub(crate) fn file(src: &str) -> Vec<String> {
    let lines: Vec<&str> = src.lines().collect();
    let n = lines.iter().take_while(|l| doc_text(l).is_some()).count();
    match lines.get(n) {
        Some(l) if n > 0 && l.trim().is_empty() => {
            lines[..n].iter().filter_map(|l| doc_text(l)).collect()
        }
        _ => Vec::new(),
    }
}
