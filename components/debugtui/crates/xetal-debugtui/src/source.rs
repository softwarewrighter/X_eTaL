//! The source pane's lines: the tab's text, each line after a margin
//! with a breakpoint's mark, the stop's arrow and its number; the stop's
//! line highlighted, the cursor's marked.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use crate::{Session, Tab};

impl Session {
    /// The tab's text: as written (also the decorated tab's source), or
    /// the expansion.
    pub(crate) fn text(&self) -> String {
        match self.tab {
            Tab::Expanded => self
                .dbg
                .expansion(&self.file)
                .map_or(String::new(), |e| e.text),
            _ => self.written.clone(),
        }
    }

    /// The breakpoint lines of the tab shown.
    fn marks(&self) -> Vec<usize> {
        let file = match self.tab {
            Tab::Expanded => xetal_debug::expanded(&self.file),
            _ => self.file.clone(),
        };
        self.breakpoints
            .get(&file)
            .map_or(Vec::new(), |s| s.iter().copied().collect())
    }

    /// `height` lines of the tab around the cursor, with their margins.
    pub(crate) fn source_lines(&self, height: usize) -> Vec<Line<'static>> {
        let text = self.text();
        let lines = xetal_panes::source_lines(&text, self.tab == Tab::Rendered);
        let (marks, stop) = (self.marks(), self.stop_line());
        let top = self
            .cursor
            .saturating_sub(height / 2 + 1)
            .min(lines.len().saturating_sub(height));
        let row = |(i, line): (usize, Line<'static>)| {
            let n = i + 1;
            let mark = if marks.contains(&n) { "*" } else { " " };
            let arrow = if stop == Some(n) { ">" } else { " " };
            let mut style = Style::default().fg(Color::DarkGray);
            if n == self.cursor {
                style = style.add_modifier(Modifier::REVERSED);
            }
            let mut spans = vec![Span::styled(format!("{mark}{arrow}{n:>4} "), style)];
            let here = stop == Some(n);
            spans.extend(line.spans.into_iter().map(|s| match here {
                true => s.patch_style(Style::default().bg(Color::Rgb(60, 60, 0))),
                false => s,
            }));
            Line::from(spans)
        };
        lines
            .into_iter()
            .enumerate()
            .skip(top)
            .take(height)
            .map(row)
            .collect()
    }
}
