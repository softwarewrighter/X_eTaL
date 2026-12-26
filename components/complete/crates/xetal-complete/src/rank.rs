//! The order of the candidates (docs/completion-design.md 2.4), the
//! likeliest first so Tab takes it: parts compared in order, so the
//! order is fixed and testable.

use std::cmp::Reverse;

use crate::word::{Candidate, Kind};

/// What the ranking reads: the word typed, the texts where names are
/// used (the session, then the text), the history and the cursor's
/// line in the text (from 1).
pub(crate) struct Usage<'a> {
    pub typed: &'a str,
    pub texts: [&'a str; 2],
    pub history: &'a [String],
    pub line: usize,
}

/// The fit, the uses (more first), the nearness, the kind, the length
/// and the label, in that order.
type Key = (bool, Reverse<usize>, (bool, usize), Kind, usize, String);

/// `candidates` in order, the likeliest first: a name used but not
/// bound first (2.5); one needing an import never first while anything
/// else is offered (2.4).
pub(crate) fn rank(candidates: &mut [Candidate], usage: &Usage) {
    let others = candidates.iter().any(|c| c.kind != Kind::Path);
    let group = |k: Kind| match k {
        Kind::Unbound => 0,
        Kind::Path if others => 2,
        _ => 1,
    };
    candidates.sort_by_cached_key(|c| (group(c.kind), key(c, usage)));
}

fn key(c: &Candidate, u: &Usage) -> Key {
    let fit = !c.label.starts_with(u.typed);
    let near = match c.at {
        Some(at) if at <= u.line => (false, u.line - at),
        Some(at) => (true, at - u.line),
        None => (true, usize::MAX),
    };
    let len = c.label.chars().count();
    (
        fit,
        Reverse(uses(&c.label, u)),
        near,
        c.kind,
        len,
        c.label.clone(),
    )
}

/// How often `name` is used: each whole-word use in the texts, and in
/// the history, where the last ten lines count twice.
fn uses(name: &str, u: &Usage) -> usize {
    let texts: usize = u.texts.iter().map(|t| count(t, name)).sum();
    let recent = u.history.len().saturating_sub(10);
    let past = u.history.iter().enumerate().map(|(i, line)| {
        let weight = if i >= recent { 2 } else { 1 };
        weight * count(line, name)
    });
    texts + past.sum::<usize>()
}

/// The whole-word uses of `name` in `text`.
fn count(text: &str, name: &str) -> usize {
    let part = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '!' | '<');
    text.match_indices(name)
        .filter(|(at, _)| {
            let before = text[..*at].chars().next_back();
            let after = text[at + name.len()..].chars().next();
            !before.is_some_and(part) && !after.is_some_and(part)
        })
        .count()
}
