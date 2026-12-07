//! Indices and cuts (D242): `s_elect`, `a_mend`, `t_ake`, `d_rop` and
//! the checked `t_akeExact`, `d_ropExact`. Where the lint knows the
//! array's leading extent and the index or count, it proves an index
//! outside the array (`index-out-of-range`, an error at run time), a
//! plain cut past the end (`cut-past-end`, padding or emptying: the
//! pedantic lint), and a_mend values that cannot fill their positions.

use xetal_base::{Diagnostic, Span};

use crate::ext::{Ext, Fact, Shape};

/// The result of cut `rule` on `[left, right]`, reporting what it proves.
pub(crate) fn dyadic(rule: &str, [l, r]: [Fact; 2], span: Span, out: &mut Vec<Diagnostic>) -> Fact {
    let mut say = |code: &str, message: String| {
        out.push(Diagnostic::warning(code, message).with_span(span));
    };
    match rule {
        "select" => {
            if let Some(bad) = outside(l.value.as_deref(), leading(&r)) {
                say("index-out-of-range", bad);
            }
            Fact::shaped(l.shape.zip(rest(&r)).map(|(i, c)| [i, c].concat()))
        }
        "amend" => amend(l, r, &mut say),
        _ => cut(rule, single(&l), r, &mut say),
    }
}

/// `t_ake`, `d_rop` and their checked forms with count `n`.
fn cut(rule: &str, n: Option<i64>, r: Fact, say: &mut impl FnMut(&str, String)) -> Fact {
    let (Some(n), Some(rest)) = (n, rest(&r)) else {
        return Fact::default();
    };
    let (k, len) = (
        i64::try_from(n.unsigned_abs()).unwrap_or(i64::MAX),
        leading(&r),
    );
    let past = len.is_some_and(|len| k > len);
    let checked = rule.ends_with("Exact");
    let name = format!("{}_{}", &rule[..1], &rule[1..]);
    if past {
        let len = len.unwrap_or_default();
        let (code, what) = match checked {
            true => (
                "index-out-of-range",
                "so this fails at run time (error[index])",
            ),
            false if rule == "take" => ("cut-past-end", "so it pads; t_akeExact fails instead"),
            false => ("cut-past-end", "so it is empty; d_ropExact fails instead"),
        };
        say(
            code,
            format!("{n} {name} cuts {k} major cells of {len}, {what}"),
        );
        if checked {
            return Fact::default();
        }
    }
    let first = match rule.starts_with("take") {
        true => Some(k),
        false => len.map(|len| (len - k).max(0)),
    };
    Fact::shaped(first.map(|f| [vec![Ext::Num(f)], rest].concat()))
}

/// `s a_mend (p, v)`: positions inside `s`, and `v` one cell or one per position.
fn amend(s: Fact, pv: Fact, say: &mut impl FnMut(&str, String)) -> Fact {
    let parts = pv.parts.unwrap_or_default();
    let vector = |f: &Fact| leading(f).filter(|_| f.shape.as_ref().is_some_and(|s| s.len() == 1));
    let ranks = |a: &Fact, b: &Fact| Some(a.shape.as_ref()?.len() == b.shape.as_ref()?.len());
    if let [p, v] = &parts[..] {
        if let Some(bad) = outside(p.value.as_deref(), leading(&s)) {
            say("index-out-of-range", bad);
        }
        if let (Some(k), Some(m), Some(true)) = (vector(p), leading(v), ranks(&s, v))
            && k != m
        {
            let message = format!(
                "a_mend puts {m} values at {k} positions: one value, or one per position, so this fails at run time"
            );
            say("shape-mismatch", message);
        }
    }
    Fact::shaped(s.shape)
}

/// The first index of `values` outside `1..len`, as a finding.
fn outside(values: Option<&[Ext]>, len: Option<i64>) -> Option<String> {
    let len = len?;
    let bad = values?.iter().find_map(|v| match v {
        Ext::Num(i) if !(1..=len).contains(i) => Some(*i),
        _ => None,
    })?;
    Some(format!(
        "index {bad} is outside 1..{len}, so this fails at run time (error[index])"
    ))
}

/// A fact's single known number (a count, an index).
fn single(f: &Fact) -> Option<i64> {
    match (f.shape.as_deref(), f.value.as_deref()) {
        (Some([]), Some([Ext::Num(n)])) => Some(*n),
        _ => None,
    }
}

/// The known number of major cells.
fn leading(f: &Fact) -> Option<i64> {
    match f.shape.as_deref() {
        Some([Ext::Num(n), ..]) => Some(*n),
        _ => None,
    }
}

/// The shape of one major cell, when the rank is known (an array, not a scalar).
fn rest(f: &Fact) -> Option<Shape> {
    f.shape
        .as_ref()
        .filter(|s| !s.is_empty())
        .map(|s| s[1..].to_vec())
}
