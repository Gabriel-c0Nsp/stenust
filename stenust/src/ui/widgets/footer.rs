use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct Footer<'a> {
    theme: &'a Theme,
}

impl<'a> Footer<'a> {
    pub fn new(theme: &'a Theme) -> Self {
        Self { theme }
    }
}

impl Widget for Footer<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let version = env!("CARGO_PKG_VERSION");
        let line = Line::from(vec![
            Span::styled("considere deixar uma estrela :)   ", self.theme.footer),
            Span::styled("Gabriel-c0Nsp", self.theme.link),
            Span::styled(format!("   v{version}"), self.theme.footer),
        ])
        .right_aligned();

        Paragraph::new(line).render(area, buf);
    }
}
