//! An applied group (F5) holding only a function's name, quoted or not.

use xetal_base::{Diagnostic, Span};
use xetal_lex::{Token, TokenKind, lex};

/// The applied groups of `text` that hold only a function's name and
/// are applied to something: each is the name alone. A text that does
/// not lex has none (loading it reports why).
pub fn needless(text: &str) -> Vec<Diagnostic> {
    let tokens = lex(text).unwrap_or_default();
    (0..tokens.len())
        .filter_map(|i| group(text, &tokens, i))
        .collect()
}

/// The group opening at token `i`, if it is one to report. A symbol is
/// not: `('-)_ 10` is a partial application and `- 10` is an error.
fn group(text: &str, tokens: &[Token], i: usize) -> Option<Diagnostic> {
    let quoted = usize::from(tokens.get(i + 1)?.kind == TokenKind::Quote);
    let [open, .., name, close, apply, next] = tokens.get(i..i + 5 + quoted)? else {
        return None;
    };
    let shape = open.kind == TokenKind::LParen
        && matches!(name.kind, TokenKind::Func(_))
        && close.kind == TokenKind::RParen
        && apply.kind == TokenKind::Apply
        && starts_a_value(&next.kind);
    let before = i.checked_sub(1).and_then(|p| tokens.get(p));
    if !shape || before.is_some_and(|b| b.kind == TokenKind::Quote) {
        return None;
    }
    let written = text.get(name.span.start..name.span.end)?;
    let space = |touches: bool| if touches { " " } else { "" };
    let touched = before.is_some_and(|b| b.span.end == open.span.start && !opens(&b.kind));
    let fixed = format!(
        "{}{written}{}",
        space(touched),
        space(next.span.start == apply.span.end)
    );
    let message = format!(
        "`{written}` is a function already: write `{written}`, not a group applied with `)_` (that is for a value holding a function)"
    );
    let span = Span::new(open.span.start, apply.span.end);
    Some(
        Diagnostic::warning("needless-apply", message)
            .with_span(span)
            .with_fixes([(span, fixed)]),
    )
}

/// Whether a token can begin the argument a function is applied to.
fn starts_a_value(kind: &TokenKind) -> bool {
    use TokenKind::*;
    matches!(
        kind,
        Var(_)
            | Func(_)
            | LamArg { .. }
            | Num(_)
            | Str(_)
            | Code(_)
            | Quote
            | Unit
            | LParen
            | LBrace
            | LBracket
    )
}

/// Whether a token opens a bracket, after which a name needs no space.
fn opens(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LParen | TokenKind::LBrace | TokenKind::LBracket | TokenKind::Newline
    )
}
