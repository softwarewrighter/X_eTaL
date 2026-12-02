//! The screen: the text as typed and as rendered on top (the focus's
//! expression marked), the focus and the values (a list or the tree)
//! below, the run's output or error under them, a status line of keys.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::Paragraph;
use xetal_panes::{Focus, Panes};

use crate::{Pane, Session};

const KEYS: &str = "type to edit (it runs when you pause)  arrows: the focus follows the cursor  Tab: the values  Ctrl-T: tree  Enter: go to the value's expression  Esc: quit";

impl Session {
    /// Draw the session into `frame`.
    pub fn draw(&self, frame: &mut Frame) {
        let [top, middle, bottom, status] = Layout::vertical([
            Constraint::Percentage(35),
            Constraint::Min(6),
            Constraint::Length(7),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let mark = self
            .focus()
            .filter(|_| self.live())
            .map(|n| (n.start, n.end));
        let mut panes = Panes::new(&self.buffer, mark, &[]);
        panes.focus = (self.pane == Pane::Text).then_some(Focus::Source);
        panes.follow(top);
        frame.render_widget(&panes, top);
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(36), Constraint::Percentage(64)])
                .areas(middle);
        frame.render_widget(self.focus_box(), left);
        frame.render_widget(self.values_box(right.height), right);
        frame.render_widget(self.output_box(bottom.height), bottom);
        let dim = Style::default().add_modifier(Modifier::DIM);
        frame.render_widget(Paragraph::new(KEYS).style(dim), status);
    }
}
