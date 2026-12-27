//! Words outside strings, the names used but not bound, and the words
//! by nearness.

/// Characters of a word: a name with its namespace and marks.
fn part(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '!' | '<')
}

/// Each word of `line` outside its strings, with its byte offset.
pub fn tokens(line: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let (mut quoted, mut from) = (false, None);
    for (i, c) in line.char_indices().chain([(line.len(), ' ')]) {
        match (part(c) && !quoted, from) {
            (true, None) => from = Some(i),
            (false, Some(f)) => {
                out.push((f, &line[f..i]));
                from = None;
            }
            _ => {}
        }
        quoted ^= c == '"';
    }
    out
}

/// The `u:` names `text` uses on code lines (not in comments or
/// strings), none of `bound`, that `want` accepts: each with the lines
/// (from 1) using it.
pub fn unbound(
    text: &str,
    bound: &[String],
    want: impl Fn(&str) -> bool,
) -> Vec<(String, Vec<usize>)> {
    let mut uses: Vec<(String, Vec<usize>)> = Vec::new();
    let code = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with('#'));
    for (i, line) in code {
        for (_, name) in tokens(line) {
            let fresh =
                name.len() > 2 && name.starts_with("u:") && !bound.iter().any(|b| b == name);
            match uses.iter_mut().find(|(n, _)| n == name) {
                Some((_, lines)) if !lines.contains(&(i + 1)) => lines.push(i + 1),
                Some(_) => {}
                None if fresh && want(name) => uses.push((name.to_string(), vec![i + 1])),
                None => {}
            }
        }
    }
    uses
}

/// The words starting with `word` (not `word` itself), once each, with
/// where they were found: `text`'s (the cursor at byte `at`, the nearest
/// first), then `buffers`', then `history`'s (the latest first).
pub fn words(
    text: &str,
    at: usize,
    buffers: &[String],
    history: &[String],
    word: &str,
) -> Vec<(String, &'static str)> {
    let mut near: Vec<(usize, &str)> = Vec::new();
    let mut offset = 0;
    for line in text.split('\n') {
        near.extend(
            tokens(line)
                .into_iter()
                .map(|(i, w)| ((offset + i).abs_diff(at), w)),
        );
        offset += line.len() + 1;
    }
    near.sort_by_key(|(d, _)| *d);
    let all = near.into_iter().map(|(_, w)| (w, "a word in the text"));
    let others = buffers.iter().flat_map(|b| b.split('\n').flat_map(tokens));
    let others = others.map(|(_, w)| (w, "a word in another buffer"));
    let past = history.iter().rev().flat_map(|l| tokens(l));
    let past = past.map(|(_, w)| (w, "a word in the history"));
    let mut out: Vec<(String, &'static str)> = Vec::new();
    for (w, place) in all.chain(others).chain(past) {
        if w.starts_with(word) && w != word && !out.iter().any(|(o, _)| o == w) {
            out.push((w.to_string(), place));
        }
    }
    out
}

/// The start of the name being typed at byte `cursor` of `text` (its
/// namespace, marks and a system function's brackets included), if the
/// cursor ends one.
pub fn word_start(text: &str, cursor: usize) -> Option<usize> {
    let before = text.get(..cursor)?;
    let name = |c: char| part(c) || matches!(c, '[' | ']');
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| name(*c))
        .last()
        .map(|(i, _)| i)?;
    Some(start)
}
