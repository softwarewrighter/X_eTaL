//! A file cut into statements, each read as one `name := value` entry.

use xetal_base::Span;
use xetal_token::{Token, TokenKind};
use xetal_xtln_data::{Data, Document, Entry, hidden};

use crate::cursor::Parser;
use crate::refuse::Budget;
use crate::{Limits, ReadError, doc};

/// The file `src` as a document, within `limits`.
pub(crate) fn document(src: &str, limits: &Limits) -> Result<Document, ReadError> {
    precheck(src, limits)?;
    let tokens = xetal_lex::lex(src).map_err(|e| ReadError::new(e.message, e.span))?;
    strings(&tokens, limits)?;
    let mut budget = Budget { limits, items: 0 };
    let mut out = Document {
        doc: doc::file(src),
        entries: Vec::new(),
    };
    for st in statements(&tokens)? {
        let e = entry(src, &st, &mut budget)?;
        if out.get(&e.name).is_some() {
            return Err(ReadError::new(
                format!("`{}` is bound twice (M1)", e.name),
                st[0].span,
            ));
        }
        out.entries.push(e);
    }
    Ok(out)
}

/// A text holding one value and nothing else, as `[]X_READ` reads it
/// (X26): the forms, checks and limits of an entry's value.
pub(crate) fn bare(src: &str, limits: &Limits) -> Result<Data, ReadError> {
    precheck(src, limits)?;
    let tokens = xetal_lex::lex(src).map_err(|e| ReadError::new(e.message, e.span))?;
    strings(&tokens, limits)?;
    let mut budget = Budget { limits, items: 0 };
    let st = match statements(&tokens)?.as_slice() {
        [] => {
            return Err(ReadError::new(
                "no value: the text is empty",
                Span::new(0, 0),
            ));
        }
        [_, second, ..] => {
            return Err(ReadError::new(
                "a second value: the text holds one",
                second[0].span,
            ));
        }
        [st] => st.clone(),
    };
    if let Some(t) = st.get(1).filter(|t| t.kind == TokenKind::Assign) {
        let value = src[t.span.end..].trim();
        let message = format!("an entry, `name := value`: write the value alone, `{value}`");
        return Err(ReadError::new(message, st[0].span));
    }
    let end = st[st.len() - 1].span;
    let mut p = Parser::new(src, &st, &mut budget, Span::new(end.end, end.end));
    let value = p.value()?;
    p.finish()?;
    Ok(value)
}

/// The file's size, and no character it may not hold (`hidden`).
fn precheck(src: &str, limits: &Limits) -> Result<(), ReadError> {
    if src.len() > limits.bytes {
        let message = format!(
            "the file has more than {} bytes (the reader's limit)",
            limits.bytes
        );
        return Err(ReadError::new(message, Span::new(0, 0)));
    }
    let bad = src
        .char_indices()
        .find_map(|(at, c)| hidden(c).map(|what| (at, c, what)));
    match bad {
        Some((at, c, what)) => Err(ReadError::new(
            format!(
                "{what} (U+{:04X}): a .xtln file may not hold one (XN14)",
                u32::from(c)
            ),
            Span::new(at, at + c.len_utf8()),
        )),
        None => Ok(()),
    }
}

/// No string longer than the limit.
fn strings(tokens: &[Token], limits: &Limits) -> Result<(), ReadError> {
    for t in tokens {
        if let TokenKind::Str(s) = &t.kind
            && s.chars().count() > limits.string
        {
            let message = format!(
                "a string of more than {} characters (the reader's limit)",
                limits.string
            );
            return Err(ReadError::new(message, t.span));
        }
    }
    Ok(())
}

/// The statements: the tokens between newlines and `;`, a newline
/// inside parentheses ending nothing.
fn statements(tokens: &[Token]) -> Result<Vec<Vec<Token>>, ReadError> {
    let (mut out, mut st, mut depth) = (Vec::new(), Vec::new(), 0usize);
    for t in tokens {
        match t.kind {
            TokenKind::Newline | TokenKind::Semi if depth == 0 => out.push(std::mem::take(&mut st)),
            TokenKind::Newline => continue,
            TokenKind::LParen => depth += 1,
            TokenKind::RParen if depth == 0 => {
                return Err(ReadError::new("a `)` with no `(`", t.span));
            }
            TokenKind::RParen => depth -= 1,
            _ => {}
        }
        if !matches!(t.kind, TokenKind::Newline | TokenKind::Semi) || depth > 0 {
            st.push(t.clone());
        }
    }
    out.push(st);
    Ok(out.into_iter().filter(|s| !s.is_empty()).collect())
}

/// One statement, `name := value`, with its doc lines.
fn entry(src: &str, st: &[Token], budget: &mut Budget) -> Result<Entry, ReadError> {
    let name = match (&st[0].kind, st.get(1).map(|t| &t.kind)) {
        (TokenKind::Var(v), Some(TokenKind::Assign)) if v.ns.is_none() && !v.mutable => {
            v.name.clone()
        }
        _ => {
            return Err(ReadError::new(
                "expected an entry, `name := value`",
                st[0].span,
            ));
        }
    };
    let end = st[st.len() - 1].span;
    let mut p = Parser::new(src, &st[2..], budget, Span::new(end.end, end.end));
    let value = p.value()?;
    p.finish()?;
    Ok(Entry {
        name,
        doc: doc::above(src, st[0].span.start),
        value,
    })
}
