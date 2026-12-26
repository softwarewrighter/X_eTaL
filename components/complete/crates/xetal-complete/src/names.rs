//! Names: the built-ins of the catalog, the system macros, the names
//! the text defines, and the lambda arguments.

use xetal_catalog::BUILTINS;

use crate::word::{Candidate, Completion, Context, Kind};
use xetal_complete_index::{defined, doc_above};

/// A name without its underlines, so `ran` finds `r_ange` and `r_a`
/// does too.
fn plain(name: &str) -> String {
    name.replace('_', "")
}

/// Whether `name` is offered for the `prefix` typed: the same letters
/// so far, underlines aside, and not the whole name already.
pub(crate) fn offered(name: &str, prefix: &str) -> bool {
    name != prefix && (name.starts_with(prefix) || plain(name).starts_with(&plain(prefix)))
}

/// The built-ins, the system macros, the text's own definitions and the
/// session's (what came before the text) matching `prefix`.
pub(crate) fn names(text: &str, session: &str, prefix: &str) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = BUILTINS
        .iter()
        .filter(|b| b.implemented && offered(b.name, prefix))
        .map(|b| Candidate::of(b.name, b.sig, Kind::Builtin))
        .collect();
    out.extend(defined(text).into_iter().filter_map(|(name, line)| {
        let c = Candidate::of(&name, format!("defined on line {line}"), Kind::Local);
        offered(&name, prefix).then_some(Candidate {
            at: Some(line),
            ..c
        })
    }));
    out.extend(defined(session).into_iter().filter_map(|(name, _)| {
        let c = Candidate::of(&name, "defined earlier in the session", Kind::Session);
        offered(&name, prefix).then_some(c)
    }));
    out.extend(system(prefix));
    out
}

/// The system macros (System.xtlm's `s:` definitions, called
/// unprefixed: `i_f<`, `a_ssert<`) matching `prefix`, each with the
/// first line of its doc comment.
fn system(prefix: &str) -> Vec<Candidate> {
    let Some(source) = xetal_libs::standard_macros("System") else {
        return Vec::new();
    };
    let lines: Vec<&str> = source.lines().collect();
    defined(source)
        .into_iter()
        .filter_map(|(name, line)| {
            let name = name.strip_prefix("s:")?.to_string();
            let doc = doc_above(&lines, line).unwrap_or_else(|| "a system macro".into());
            offered(&name, prefix).then(|| Candidate::of(&name, doc, Kind::System))
        })
        .collect()
}

/// After a lone `_` inside a block: the lambda arguments.
pub(crate) fn arguments(before: &str) -> Vec<Candidate> {
    let opened = before.matches('{').count() > before.matches('}').count();
    if !opened {
        return Vec::new();
    }
    [
        ("_l", "the left argument (drawn as alpha)"),
        ("_r", "the right argument (drawn as omega)"),
        ("_u", "a parameter nothing reads (a parameter list only)"),
    ]
    .iter()
    .map(|(name, what)| Candidate::of(name, *what, Kind::Argument))
    .collect()
}

/// The `u:` names the text uses but neither it nor the session binds,
/// when the word starts a line (2.5); accepting one writes `u:name := `.
pub(crate) fn unbound(first: bool, text: &str, session: &str, word: &str) -> Vec<Candidate> {
    if !first || !word.starts_with("u:") {
        return Vec::new();
    }
    let bound: Vec<String> = [defined(text), defined(session)]
        .concat()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    let found = xetal_complete_words::unbound(text, &bound, |n| offered(n, word));
    found
        .into_iter()
        .map(|(name, lines)| {
            let lines: Vec<String> = lines.iter().map(usize::to_string).collect();
            let detail = format!("used on lines {}", lines.join(", "));
            Candidate {
                insert: format!("{name} := "),
                ..Candidate::of(&name, detail, Kind::Unbound)
            }
        })
        .collect()
}

/// The words of the text (the word at `span`), the other buffers and
/// the history starting with `word`, the nearest first (tier T3).
pub(crate) fn words(
    text: &str,
    span: (usize, usize),
    word: &str,
    ctx: &Context,
) -> Option<Completion> {
    let found = xetal_complete_words::words(text, span.0, ctx.buffers, ctx.history, word);
    let candidates: Vec<Candidate> = found
        .iter()
        .map(|(w, place)| Candidate::of(w, *place, Kind::Word))
        .collect();
    (!candidates.is_empty()).then_some(Completion {
        start: span.0,
        end: span.1,
        candidates,
    })
}
