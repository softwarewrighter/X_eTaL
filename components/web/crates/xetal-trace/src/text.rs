//! A step's text as written: the operation's span widened to the
//! parentheses it is inside of and that it leaves open (a parenthesized
//! argument's span starts inside the parentheses), and where it starts.

/// How far the text at `start..end` of `src` goes below its own start
/// (closings without an opening: openings it needs before it), and how
/// many openings are left at its end (closings it needs after). A
/// parenthesis inside a string literal does not count.
fn unmatched(text: &str) -> (usize, usize) {
    let (mut depth, mut low, mut quoted) = (0i64, 0i64, false);
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                low = low.min(depth);
            }
            _ => {}
        }
    }
    ((-low) as usize, (depth - low) as usize)
}

/// From `at`, step over blanks in the direction given and over one `c`;
/// the new offset, or None if `c` is not there.
fn over(src: &str, at: usize, c: char, back: bool) -> Option<usize> {
    let s = src.as_bytes();
    let mut i = at;
    if back {
        while i > 0 && s[i - 1] == b' ' {
            i -= 1;
        }
        (i > 0 && s[i - 1] == c as u8).then(|| i - 1)
    } else {
        while i < s.len() && s[i] == b' ' {
            i += 1;
        }
        (i < s.len() && s[i] == c as u8).then(|| i + 1)
    }
}

/// The text `start..end` of `src` with its parentheses balanced, and its
/// line and column (from 1, in characters).
pub(crate) fn written(src: &str, start: usize, end: usize) -> (String, usize, usize) {
    let (mut start, mut end) = (start.min(src.len()), end.min(src.len()).max(start));
    let (open, close) = unmatched(src.get(start..end).unwrap_or_default());
    for _ in 0..open {
        start = over(src, start, '(', true).unwrap_or(start);
    }
    for _ in 0..close {
        end = over(src, end, ')', false).unwrap_or(end);
    }
    let before = src.get(..start).unwrap_or_default();
    let line_start = before.rfind('\n').map_or(0, |n| n + 1);
    let text = src.get(start..end).unwrap_or_default().trim().to_string();
    let col = before[line_start..].chars().count() + 1;
    (text, before.matches('\n').count() + 1, col)
}
