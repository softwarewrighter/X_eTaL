//! The word at the cursor, which situation it is in, and the
//! completion for it.

use crate::directive::directive;
use crate::library::aliases;
use crate::library::{exports, libraries};
use crate::names::{arguments, names};
use crate::rank::{Usage, rank};

/// What a candidate is, in the order the ranking prefers them (2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A name the text binds.
    Local,
    /// A name bound earlier in the session (the REPL's inputs).
    Session,
    /// An alias the text imports (`st:`), or a library's own `l:`, `h:`.
    Alias,
    /// An imported library's export (`st:m_ean`).
    Export,
    Builtin,
    /// A system macro (`i_f<`).
    System,
    /// A library's name, in the string after `u_se<`.
    Library,
    /// A lambda argument (`_r`).
    Argument,
    /// A lint level or name, after `# lint:`.
    Lint,
}

/// One candidate: what the list shows, what is written in place of the
/// word, what it is (a type, a doc line), its kind, and the line of the
/// text (from 1) that binds it, if the text does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub label: String,
    pub insert: String,
    pub detail: String,
    pub kind: Kind,
    pub at: Option<usize>,
}

impl Candidate {
    /// `name`, written as it is shown.
    pub fn of(name: &str, detail: impl Into<String>, kind: Kind) -> Candidate {
        Candidate {
            label: name.to_string(),
            insert: name.to_string(),
            detail: detail.into(),
            kind,
            at: None,
        }
    }
}

/// The candidates for `text[start..end]`, the word being typed (the
/// cursor is at `end`); accepting one writes its `insert` over it.
/// Names are ranked the likeliest first; a fixed list (lint levels and
/// names, lambda arguments, library names) is in label order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub start: usize,
    pub end: usize,
    pub candidates: Vec<Candidate>,
}

/// What the host knows: the saved files (`Name.xtl`, `Name.xtlm`), a
/// library's text by name (as the loader finds it), what came before
/// the text (the REPL's accepted inputs; empty in an editor) and the
/// lines entered before (the REPL's history, the latest last).
pub struct Context<'a> {
    pub files: &'a [String],
    pub library: &'a dyn Fn(&str) -> Option<String>,
    pub session: &'a str,
    pub history: &'a [String],
}

/// Characters a word is made of: a name with its namespace and marks,
/// or a system function.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '!' | '<' | '[' | ']')
}

/// The completion at `cursor` (a byte offset) in `text`, if there is
/// one: none when nothing is being typed, or nothing matches.
pub fn complete(text: &str, cursor: usize, ctx: &Context) -> Option<Completion> {
    let before = text.get(..cursor)?;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let line = &before[line_start..];
    let usage = |typed| Usage {
        typed,
        texts: [ctx.session, text],
        history: ctx.history,
        line: before.matches('\n').count() + 1,
    };
    if let Some((start, candidates)) = directive(line) {
        return finish(line_start + start, cursor, candidates, None);
    }
    if let Some((start, prefix)) = in_use_string(line) {
        return finish(line_start + start, cursor, libraries(prefix, ctx), None);
    }
    let start = line
        .rfind(|c: char| !is_word(c))
        .map_or(0, |i| i + c_len(line, i));
    let word = &line[start..];
    let start = line_start + start;
    if word.is_empty() {
        return None;
    }
    if word == "_" {
        return finish(start, cursor, arguments(before), None);
    }
    let candidates = match word.split_once(':') {
        Some((alias, rest)) if !alias.is_empty() && alias != "u" => exports(text, alias, rest, ctx),
        _ => [
            names(text, ctx.session, word),
            aliases(text, ctx.session, word),
        ]
        .concat(),
    };
    finish(start, cursor, candidates, Some(&usage(word)))
}

/// The byte length of the character at `i`.
fn c_len(s: &str, i: usize) -> usize {
    s[i..].chars().next().map_or(1, char::len_utf8)
}

/// The start of a library name being typed in the string after
/// `u_se<`, and that prefix: `"x:" u_se< "St` gives `St`.
fn in_use_string(line: &str) -> Option<(usize, &str)> {
    let quote = line.rfind('"')?;
    let (head, prefix) = (line[..quote].trim_end(), &line[quote + 1..]);
    if !head.ends_with("u_se<") || prefix.contains('"') {
        return None;
    }
    Some((quote + 1, prefix))
}

fn finish(
    start: usize,
    end: usize,
    mut candidates: Vec<Candidate>,
    usage: Option<&Usage>,
) -> Option<Completion> {
    candidates.sort_by(|a, b| (&a.label, a.kind).cmp(&(&b.label, b.kind)));
    candidates.dedup_by(|a, b| a.label == b.label);
    if let Some(usage) = usage {
        rank(&mut candidates, usage);
    }
    (!candidates.is_empty()).then_some(Completion {
        start,
        end,
        candidates,
    })
}
