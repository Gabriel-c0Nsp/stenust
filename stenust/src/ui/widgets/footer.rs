use std::path::Path;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct Footer<'a> {
    theme: &'a Theme,
    dictionary_path: Option<&'a Path>,
    entry_count: usize,
}

impl<'a> Footer<'a> {
    pub fn new(theme: &'a Theme, dictionary_path: Option<&'a Path>, entry_count: usize) -> Self {
        Self {
            theme,
            dictionary_path,
            entry_count,
        }
    }

    fn active_dictionary(&self) -> Option<String> {
        let path = self.dictionary_path?;
        let noun = if self.entry_count == 1 {
            "entrada"
        } else {
            "entradas"
        };
        Some(format!("({} {noun}) {}", self.entry_count, path.display()))
    }
}

impl Widget for Footer<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let version = env!("CARGO_PKG_VERSION");
        let credits = Line::from(vec![
            Span::styled("considere deixar uma estrela :)   ", self.theme.footer),
            Span::styled("Gabriel-c0Nsp", self.theme.link),
            Span::styled(format!("   v{version}"), self.theme.footer),
        ])
        .right_aligned();

        let active = self.active_dictionary();
        let dictionary_line =
            active.map(|text| Line::from(Span::styled(text, self.theme.description)));
        let dictionary_width = dictionary_line.as_ref().map(Line::width).unwrap_or(0) as u16;

        let [dictionary_area, credits_area] =
            Layout::horizontal([Constraint::Length(dictionary_width), Constraint::Min(0)])
                .areas(area);

        Paragraph::new(credits).render(credits_area, buf);

        if let Some(line) = dictionary_line {
            Paragraph::new(line).render(dictionary_area, buf);
        }
    }
}
