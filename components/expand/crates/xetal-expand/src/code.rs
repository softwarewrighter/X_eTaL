//! Code strings checked with the file (ST5, step 112): the inside of
//! every code string is lexed and parsed (a code string standing as a
//! value too, step 227), and one passed to a macro is checked against
//! the macro's contract (`## takes: @ code`), before any macro runs; an
//! error is placed inside the string, where it was written.

use xetal_base::{Diagnostic, Span};
use xetal_lex::{Token, TokenKind, lex};
use xetal_mapped::Mapped;

/// The inside of the string literal at `span`: escapes replaced, or a
/// raw string's text as written (`r"..."`, `r#"..."#`, ST4).
pub(crate) fn inside(src: &Mapped, span: Span) -> Mapped {
    let written = &src.text()[span.start..span.end];
    // A raw string, or a code string's verbatim form (ST4, ST5): the text
    // between the quotes as it is. A code string's escaped form and a
    // plain string: the escapes resolved.
    let verbatim = written
        .strip_prefix('r')
        .or_else(|| written.strip_prefix("c#").map(|_| &written[1..]));
    match verbatim {
        Some(raw) => {
            let hashes = raw.len() - raw.trim_start_matches('#').len();
            src.slice(span.start + 2 + hashes..span.end - 1 - hashes)
        }
        None => {
            let open = 1 + usize::from(written.starts_with('c'));
            src.slice(span.start + open..span.end - 1).unescape()
        }
    }
}

/// Each code string among `tokens` (of `text`) lexes and, unless it is
/// a pipeline's text, parses, but for those at `sides` (a macro call's arguments, checked with the
/// macro's contract in hand, [`lexes`] and [`parsed`]): the first that
/// does not is its lexer's or parser's error, placed in `text`.
pub(crate) fn lexed(text: &str, tokens: &[Token], sides: &[Span]) -> Result<(), Diagnostic> {
    let whole = Mapped::new(text);
    for t in tokens
        .iter()
        .filter(|t| matches!(t.kind, TokenKind::Code(_)) && !sides.contains(&t.span))
    {
        let code = inside(&whole, t.span);
        let inner = lex(code.text()).map_err(|d| placed(&code, d.into()))?;
        // A pipeline's text (its `|>` joints, its `$` labels) is code
        // only to its macro, which checks it when it is passed.
        let pipeline = inner
            .iter()
            .any(|t| matches!(t.kind, TokenKind::Pipe | TokenKind::Label));
        if !pipeline {
            xetal_syntax::parse_body(code.text()).map_err(|d| placed(&code, d))?;
        }
    }
    Ok(())
}

/// The code string at `span` of `src` lexes: its lexer's error, placed
/// in `src`'s text.
pub(crate) fn lexes(src: &str, span: Span) -> Result<(), Diagnostic> {
    let code = inside(&Mapped::new(src), span);
    lex(code.text())
        .map(drop)
        .map_err(|d| placed(&code, d.into()))
}

/// A code string on a side its macro takes as text or as a notation
/// (B2): the side need not be X_eTaL, so its inside not lexing is the
/// advice to write it as a plain string, with the fix that drops the
/// `c` (the same value; `c#"..."#` becomes the raw `r#"..."#`).
pub(crate) fn respelled(macro_name: &str, right: bool, notation: bool, span: Span) -> Diagnostic {
    let side = if right { "right" } else { "left" };
    let kind = if notation { "a notation" } else { "text" };
    let message = format!(
        "{macro_name} takes {kind} on its {side}, not X_eTaL: write it as a plain string (drop the c; the value is the same)"
    );
    let c = Span::new(span.start, span.start + 1);
    Diagnostic::new("string-kind", message)
        .with_span(span)
        .with_fixes([(c, String::new())])
}

/// The code string at `span` of `src` parses (as a lambda's body,
/// where its macro puts it, so a guard and `_r` may stand): its
/// parser's error, placed in `src`'s text.
pub(crate) fn parsed(src: &str, span: Span) -> Result<(), Diagnostic> {
    let code = inside(&Mapped::new(src), span);
    xetal_syntax::parse_body(code.text())
        .map(drop)
        .map_err(|d| placed(&code, d))
}

/// `d`, found in `code`, placed where `code` was written.
fn placed(code: &Mapped, mut d: Diagnostic) -> Diagnostic {
    d.span = d.span.map(|s| code.span(s));
    d
}
