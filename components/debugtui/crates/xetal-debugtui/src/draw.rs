//! The screen: the source pane and the output (or the viewer) below it
//! on the left; the stack, variables, watches and breakpoints on the
//! right; a status line of keys (or the watch being typed).

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use xetal_panes::frame;

use crate::{Session, Tab};

const KEYS: &str = "F5/c continue  F10/n over  F11/s in  S-F11/o out  S-F5/b back  r reverse  F9/space break  w watch  x unwatch  v view  Tab source  q quit";

impl Session {
    /// Draw the session into `frame`.
    pub fn draw(&self, frame: &mut Frame) {
        let [main, status] =
            Layout::vertical([Constraint::Min(4), Constraint::Length(1)]).areas(frame.area());
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(64), Constraint::Percentage(36)])
                .areas(main);
        let [source, below] =
            Layout::vertical([Constraint::Min(4), Constraint::Length(9)]).areas(left);
        self.source(frame, source);
        let (title, body) = match &self.shown.viewer {
            Some(text) => (
                "Viewer (v: next view)".to_string(),
                text.lines().map(String::from).collect(),
            ),
            None => ("Output".to_string(), self.output()),
        };
        boxed(frame, below, &title, &body, true);
        let parts = Layout::vertical([25, 40, 20, 15].map(Constraint::Percentage)).split(right);
        boxed(frame, parts[0], "Stack", &self.shown.frames, false);
        boxed(frame, parts[1], "Variables", &self.shown.vars, false);
        boxed(
            frame,
            parts[2],
            "Watches (w add, x remove)",
            &self.shown.watches,
            false,
        );
        boxed(
            frame,
            parts[3],
            "Breakpoints (F9)",
            &self.breakpoint_list(),
            false,
        );
        let line = match &self.prompt {
            Some(text) => format!("watch: {text}_"),
            None => KEYS.to_string(),
        };
        frame.render_widget(Paragraph::new(line), status);
    }

    /// The source pane, its title naming the file, the tab and the stop.
    fn source(&self, frame: &mut Frame, area: Rect) {
        let name = std::path::Path::new(&self.file)
            .file_name()
            .map_or(self.file.clone(), |n| n.to_string_lossy().into_owned());
        let tab = match self.tab {
            Tab::Written => "as written",
            Tab::Rendered => "rendered",
            Tab::Expanded => "expanded",
        };
        let title = format!("{name} ({tab}): {}", self.why());
        let block = frame_for(&title, true);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let lines = self.source_lines(usize::from(inner.height));
        frame.render_widget(Paragraph::new(lines), inner);
    }

    /// The program's output, its last lines.
    fn output(&self) -> Vec<String> {
        let out = String::from_utf8_lossy(&self.out.borrow()).into_owned();
        let lines: Vec<String> = out.lines().map(String::from).collect();
        lines[lines.len().saturating_sub(7)..].to_vec()
    }

    fn breakpoint_list(&self) -> Vec<String> {
        let each = |(f, lines): (&String, &std::collections::BTreeSet<usize>)| {
            let name = std::path::Path::new(f)
                .file_name()
                .map_or(f.clone(), |n| n.to_string_lossy().into_owned());
            lines
                .iter()
                .map(move |l| format!("{name}:{l}"))
                .collect::<Vec<_>>()
        };
        self.breakpoints.iter().flat_map(each).collect()
    }
}

/// A pane's frame (xetal-panes' style).
fn frame_for(title: &str, focused: bool) -> ratatui::widgets::Block<'static> {
    frame(title, focused)
}

/// A framed list of lines.
fn boxed(frame: &mut Frame, area: Rect, title: &str, lines: &[String], focused: bool) {
    let shown: Vec<Line> = lines.iter().map(|l| Line::from(l.clone())).collect();
    frame.render_widget(Paragraph::new(shown).block(frame_for(title, focused)), area);
}
