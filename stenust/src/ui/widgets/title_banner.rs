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
        Paragraph::new(Text::raw(uniform_art()))
            .style(self.theme.title)
            .centered()
            .render(area, buf);
    }
}

fn uniform_art() -> String {
    let width = ART
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    ART.lines()
        .map(|line| {
            let padding = width - line.chars().count();
            format!("{line}{}", " ".repeat(padding))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
