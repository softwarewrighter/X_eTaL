//! A field's key as a leaf name (N1: a letter, then letters and digits).

/// The key `key` in camel case, to follow its object's name: its runs
/// of ASCII letters and digits, each but the first capitalized, then
/// the first too (`user-id` gives `UserId`). None when the key has no
/// letter or digit.
pub(crate) fn camel(key: &str) -> Option<String> {
    let parts: Vec<&str> = key
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let out: String = parts.iter().map(|p| capital(p)).collect();
    (!out.is_empty()).then_some(out)
}

/// `p` with its first character upper case.
fn capital(p: &str) -> String {
    let mut cs = p.chars();
    cs.next()
        .map(|c| c.to_ascii_uppercase().to_string() + cs.as_str())
        .unwrap_or_default()
}
