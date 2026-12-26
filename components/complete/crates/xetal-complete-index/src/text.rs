//! What a text binds, and the doc comment above a line.

/// The names `text` binds with `:=`, each with its line number (from
/// 1): `u:k_eep := ...`, `x := 2`, `l:m_ean := ...`.
pub fn defined(text: &str) -> Vec<(String, usize)> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '!' | '<');
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let line = line.trim_start();
            let end = line.find(|c: char| !is_name(c)).unwrap_or(line.len());
            let (name, rest) = line.split_at(end);
            let bound = rest.trim_start().starts_with(":=");
            let starts = name
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
            (bound && starts).then(|| (name.to_string(), i + 1))
        })
        .collect()
}

/// The first line of the `##` doc comment block just above line number
/// `line` (from 1), if there is one.
pub fn doc_above(lines: &[&str], line: usize) -> Option<String> {
    let block: Vec<&&str> = lines[..line.saturating_sub(1).min(lines.len())]
        .iter()
        .rev()
        .take_while(|l| l.trim_start().starts_with("##"))
        .collect();
    let first = block.last()?;
    Some(first.trim().trim_start_matches('#').trim().to_string())
}
