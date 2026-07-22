use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct SuggestionColumn<'a> {
    header: &'a str,
    candidates: &'a [String],
    selected: Option<usize>,
    focused: bool,
    theme: &'a Theme,
}

impl<'a> SuggestionColumn<'a> {
    pub fn new(
        header: &'a str,
        candidates: &'a [String],
        selected: Option<usize>,
        focused: bool,
        theme: &'a Theme,
    ) -> Self {
        Self {
            header,
            candidates,
            selected,
            focused,
            theme,
        }
    }
}

impl Widget for SuggestionColumn<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let header_style = if self.focused {
            self.theme.selected
        } else {
            self.theme.normal
        };

        let mut lines = vec![Line::styled(self.header, header_style), Line::raw("")];

        for (index, candidate) in self.candidates.iter().enumerate() {
            let active = self.focused && self.selected == Some(index);
            let prefix = if active { "> " } else { "  " };
            let style = if active {
                self.theme.selected
            } else {
                self.theme.description
            };
            lines.push(Line::from(vec![
                Span::styled(prefix, header_style),
                Span::styled(candidate.as_str(), style),
            ]));
        }

        Paragraph::new(lines).render(area, buf);
    }
}
