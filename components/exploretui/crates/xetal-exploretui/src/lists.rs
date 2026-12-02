//! What the boxes under the text hold: the expression in focus (as
//! rendered, its type, value and runs), the values as a list or as
//! the tree (the focus's row marked), and the run's output or error.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use xetal_explore_tree::nodes;
use xetal_panes::{frame, style};

use crate::{Pane, Session};

impl Session {
    /// The expression in focus.
    pub(crate) fn focus_box(&self) -> Paragraph<'static> {
        let block = frame("Focus", false);
        let Some(n) = self.focus() else {
            let hint = match (self.live(), self.stale) {
                (true, _) => "Move the cursor onto a part of the expression.",
                (false, true) => "The text has changed; it runs again when you pause.",
                (false, false) => {
                    "The text has an error (below); Tab to see the last good run's values."
                }
            };
            return Paragraph::new(hint).block(block).wrap(Wrap { trim: true });
        };
        let ty = n
            .static_type
            .clone()
            .map(|t| format!(": {t}"))
            .unwrap_or_default();
        let runs = match n.runs {
            0 => "not evaluated".to_string(),
            1 => "evaluated once".to_string(),
            r => format!("evaluated {r} times; the first value"),
        };
        let mut lines = vec![
            code(self.slice(n.start, n.end)),
            Line::from(ty),
            Line::from(""),
        ];
        lines.extend(
            n.value
                .iter()
                .flat_map(|v| v.lines())
                .map(|l| Line::from(l.to_string())),
        );
        lines.push(Line::styled(
            runs,
            Style::default().add_modifier(Modifier::DIM),
        ));
        Paragraph::new(lines).block(block)
    }

    /// The values: every node in order (indented by depth, its
    /// expression rendered, its value), or the tree's outline.
    pub(crate) fn values_box(&self, height: u16) -> Paragraph<'static> {
        let tree = &self.kept.tree;
        let lines: Vec<Line<'static>> = match self.tree {
            true => xetal_explore_tree::text(tree)
                .lines()
                .map(|l| Line::from(l.to_string()))
                .collect(),
            false => self.value_lines(),
        };
        let row = self.focus_row();
        let marked = |(i, l): (usize, Line<'static>)| match (Some(i) == row, self.pane) {
            (true, Pane::Values) => {
                l.patch_style(Style::default().add_modifier(Modifier::REVERSED))
            }
            (true, Pane::Text) => l.patch_style(Style::default().bg(Color::Rgb(60, 60, 0))),
            (false, _) => l,
        };
        let lines: Vec<Line<'static>> = lines.into_iter().enumerate().map(marked).collect();
        let inner = height.saturating_sub(2) as usize;
        let top = row
            .unwrap_or(0)
            .saturating_sub(inner / 2)
            .min(lines.len().saturating_sub(inner));
        let title = if self.tree {
            "Tree (Ctrl-T: list)"
        } else {
            "Values (Ctrl-T: tree)"
        };
        Paragraph::new(lines)
            .block(frame(title, self.pane == Pane::Values))
            .scroll((top as u16, 0))
    }

    /// The run's output, its newest lines; or the error from its top,
    /// under a note when the values shown are an earlier run's.
    pub(crate) fn output_box(&self, height: u16) -> Paragraph<'static> {
        let run = &self.kept.tree.run;
        let dim = Style::default().add_modifier(Modifier::DIM);
        if let Some(e) = &self.kept.error {
            let note = self
                .kept
                .earlier
                .then(|| Line::styled("The values are from the last run without an error.", dim));
            let red = Style::default().fg(Color::Red);
            let lines = note
                .into_iter()
                .chain(e.lines().map(|l| Line::styled(l.to_string(), red)));
            return Paragraph::new(lines.collect::<Vec<_>>()).block(frame("Error", false));
        }
        let mut lines: Vec<Line<'static>> = run
            .output
            .lines()
            .map(|l| Line::from(l.to_string()))
            .collect();
        if !run.complete {
            let note = format!(
                "stopped after {} steps: the values reached so far",
                run.steps
            );
            lines.push(Line::styled(note, dim));
        }
        let skip = lines
            .len()
            .saturating_sub(height.saturating_sub(2) as usize);
        Paragraph::new(lines)
            .block(frame("Output", false))
            .scroll((skip as u16, 0))
    }

    /// Each node's expression, indented by depth and rendered, then its
    /// value in an aligned column.
    fn value_lines(&self) -> Vec<Line<'static>> {
        let rows: Vec<(Line<'static>, String)> = nodes(&self.kept.tree)
            .iter()
            .map(|(depth, n)| {
                let mut spans = vec![Span::raw("  ".repeat(*depth))];
                spans.extend(code(self.slice(n.start, n.end)).spans);
                (Line::from(spans), n.value.clone().unwrap_or_default())
            })
            .collect();
        let width = rows.iter().map(|(l, _)| l.width()).max().unwrap_or(0);
        rows.into_iter()
            .map(|(mut line, value)| {
                let pad = width - line.width() + 2;
                line.spans
                    .push(Span::raw(format!("{}{value}", " ".repeat(pad))));
                line
            })
            .collect()
    }

    /// The kept text from `start` to `end`.
    fn slice(&self, start: usize, end: usize) -> &str {
        self.kept.src.get(start..end).unwrap_or("")
    }
}

/// A piece of source as rendered, on one line, colored by token class.
fn code(text: &str) -> Line<'static> {
    let spans = xetal_view::view(text)
        .into_iter()
        .map(|s| Span::styled(s.text.replace('\n', " "), style(s.class)));
    Line::from(spans.collect::<Vec<_>>())
}
