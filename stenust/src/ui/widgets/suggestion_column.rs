use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct SuggestionColumn<'a> {
    candidates: &'a [String],
    selected: Option<usize>,
    focused: bool,
    theme: &'a Theme,
}

impl<'a> SuggestionColumn<'a> {
    pub fn new(
        candidates: &'a [String],
        selected: Option<usize>,
        focused: bool,
        theme: &'a Theme,
    ) -> Self {
        Self {
            candidates,
            selected,
            focused,
            theme,
        }
    }
}

impl Widget for SuggestionColumn<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let marker_style = if self.focused {
            self.theme.selected
        } else {
            self.theme.normal
        };

        let mut lines = Vec::with_capacity(self.candidates.len());

        for (index, candidate) in self.candidates.iter().enumerate() {
            let active = self.focused && self.selected == Some(index);
            let prefix = if active { "> " } else { "  " };
            let style = if active {
                self.theme.selected
            } else {
                self.theme.description
            };
            lines.push(Line::from(vec![
                Span::styled(prefix, marker_style),
                Span::styled(candidate.as_str(), style),
            ]));
        }

        Paragraph::new(lines).render(area, buf);
    }
}
