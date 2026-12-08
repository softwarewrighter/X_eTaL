//! Lambdas (L1-L7) and trains (TR1-TR3).

use xetal_base::{Diagnostic, Span};
use xetal_lex::{Token, TokenKind};

use crate::expr::{Item, bind_operands};
use crate::parser::{Parser, err};
use xetal_ast::{Fun, FunKind, Lambda, Param, Params, Target, stmt_args};

impl Parser {
    /// `{ [params ->] body }`.
    pub(crate) fn lambda(&mut self, open: Span) -> Result<Fun, Diagnostic> {
        self.enter(open)?;
        self.newline_is_space.push(false);
        let result = self.lambda_inner(open);
        self.newline_is_space.pop();
        self.leave();
        result
    }

    fn lambda_inner(&mut self, open: Span) -> Result<Fun, Diagnostic> {
        while self
            .tokens
            .get(self.pos)
            .is_some_and(|t| t.kind == TokenKind::Newline)
        {
            self.pos += 1;
        }
        let named = self.params()?;
        let body = self.statements(true)?;
        let span = match self.next() {
            Some(t) if t.kind == TokenKind::RBrace => open.join(t.span),
            Some(t) => return Err(err("unexpected-token", t.span, "expected `}`")),
            None => return Err(err("unclosed", open, "this `{` is never closed")),
        };
        let (left, right) = body.iter().fold((false, false), |acc, s| stmt_args(s, acc));
        let params = match (named, left, right) {
            (Some(_), true, _) | (Some(_), _, true) => {
                return Err(err(
                    "bad-lambda",
                    span,
                    "do not mix named parameters with _l / _r",
                ));
            }
            (Some(p), _, _) => p,
            (None, false, true) => Params::Right,
            (None, true, true) => Params::LeftRight,
            (None, true, false) => {
                return Err(err(
                    "bad-lambda",
                    span,
                    "a lambda using _l must also use _r; otherwise name the parameters",
                ));
            }
            (None, false, false) => {
                return Err(err(
                    "bad-lambda",
                    span,
                    "a lambda needs _r, _l and _r, named parameters, or `@ ->` for a niladic function",
                ));
            }
        };
        let kind = FunKind::Lambda(Lambda { params, body });
        Ok(Fun::new(kind, span))
    }

    /// Named parameters before `->`, if the lambda has them. Inside
    /// their `( )` a newline is whitespace, as inside any (S2, ask M21).
    fn params(&mut self) -> Result<Option<Params>, Diagnostic> {
        let mut i = self.pos;
        let mut depth = 0usize;
        while self.tokens.get(i).is_some_and(|t| {
            depth = match t.kind {
                TokenKind::LParen => depth + 1,
                TokenKind::RParen => depth.saturating_sub(1),
                _ => depth,
            };
            (depth > 0 && t.kind == TokenKind::Newline)
                || matches!(
                    t.kind,
                    TokenKind::Lazy
                        | TokenKind::Var(_)
                        | TokenKind::Func(_)
                        | TokenKind::Unit
                        | TokenKind::Num(_)
                        | TokenKind::LParen
                        | TokenKind::RParen
                        | TokenKind::Comma
                        | TokenKind::Wild
                        | TokenKind::Unused
                )
        }) {
            i += 1;
        }
        if self
            .tokens
            .get(i)
            .is_none_or(|t| t.kind != TokenKind::Arrow)
        {
            return Ok(None);
        }
        let tokens: Vec<_> = self.tokens[self.pos..i]
            .iter()
            .filter(|t| t.kind != TokenKind::Newline)
            .cloned()
            .collect();
        self.pos = i + 1;
        if tokens.len() == 1 && tokens[0].kind == TokenKind::Unit {
            return Ok(Some(Params::Niladic));
        }
        Ok(Some(Params::Named(named(tokens)?)))
    }

    /// `[F G H]` fork, `[F G]` atop; longer trains group from the right.
    pub(crate) fn train(&mut self, open: Span) -> Result<Fun, Diagnostic> {
        self.enter(open)?;
        self.newline_is_space.push(true);
        let items = self.items();
        let close = self.next();
        self.newline_is_space.pop();
        self.leave();
        let items = bind_operands(items?);
        let span = match close {
            Some(t) if t.kind == TokenKind::RBracket => open.join(t.span),
            Some(t) => return Err(err("unexpected-token", t.span, "expected `]`")),
            None => return Err(err("unclosed", open, "this `[` is never closed")),
        };
        let mut funs = Vec::new();
        for item in items {
            match item {
                Item::Fun(f) => funs.push(f),
                Item::Value(v) => {
                    return Err(err("bad-train", v.span, "a train holds functions only"));
                }
                Item::Quoted(_, s) => {
                    return Err(err("bad-train", s, "a train holds functions only"));
                }
            }
        }
        if funs.len() < 2 {
            return Err(err(
                "bad-train",
                span,
                "a train needs at least two functions",
            ));
        }
        Ok(group(funs, span))
    }
}

fn group(mut funs: Vec<Fun>, span: Span) -> Fun {
    if funs.len() > 3 {
        let keep = if funs.len().is_multiple_of(2) { 1 } else { 2 };
        let rest: Vec<Fun> = funs.split_off(keep);
        let rest_span = rest[0].span.join(rest[rest.len() - 1].span);
        funs.push(group(rest, rest_span));
    }
    Fun::new(FunKind::Train(funs), span)
}

/// The parameters `tokens` name: names and tuple patterns (TU3; a `~`
/// before one makes it lazy) and `@` (a parameter that takes only
/// Unit, L6).
fn named(tokens: Vec<Token>) -> Result<Vec<Param>, Diagnostic> {
    let mut params: Vec<Param> = Vec::new();
    let mut seen = Vec::new();
    let mut lazy = None;
    let mut i = 0;
    while let Some(t) = tokens.get(i) {
        match &t.kind {
            TokenKind::Lazy if lazy.is_none() => lazy = Some(t.span),
            TokenKind::Unit if lazy.is_none() => params.push(Param {
                name: None,
                lazy: false,
                span: t.span,
            }),
            // `_u`: a parameter nothing reads (L8); it may repeat.
            TokenKind::Unused => params.push(Param {
                name: Some(Target::Wild),
                span: lazy.map_or(t.span, |l| l.join(t.span)),
                lazy: lazy.take().is_some(),
            }),
            TokenKind::LParen | TokenKind::Var(_) | TokenKind::Func(_) | TokenKind::Wild => {
                let start = t.span;
                let name = crate::tuple::pattern(&tokens, &mut i, false, start)?;
                let span = lazy
                    .map_or(start, |l| l.join(start))
                    .join(tokens[i - 1].span);
                crate::tuple::distinct(&name, &mut seen)
                    .map_err(|_| err("bad-lambda", span, "a parameter name appears twice"))?;
                params.push(Param {
                    name: Some(name),
                    lazy: lazy.take().is_some(),
                    span,
                });
                continue;
            }
            _ => return Err(err("bad-lambda", t.span, "a parameter must be a name")),
        }
        i += 1;
    }
    Ok(params)
}
