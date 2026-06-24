use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Text;
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

const ART: &str = include_str!("../../../stenust.txt");

pub struct TitleBanner<'a> {
    theme: &'a Theme,
}

impl<'a> TitleBanner<'a> {
    pub const HEIGHT: u16 = 7;

    pub fn new(theme: &'a Theme) -> Self {
        Self { theme }
    }
}

impl Widget for TitleBanner<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(Text::raw(ART))
            .style(self.theme.title)
            .centered()
            .render(area, buf);
    }
}
