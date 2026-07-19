use std::path::Path;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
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
        Some(format!("{} ({} {noun})", path.display(), self.entry_count))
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

        Paragraph::new(credits).render(area, buf);

        if let Some(active) = self.active_dictionary() {
            let line = Line::from(Span::styled(active, self.theme.description));
            Paragraph::new(line).render(area, buf);
        }
    }
}
