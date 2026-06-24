use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub title: Style,
    pub selected: Style,
    pub description: Style,
    pub normal: Style,
    pub footer: Style,
    pub link: Style,
    pub conflict: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            title: Style::new().fg(Color::Rgb(255, 122, 92)),
            selected: Style::new().fg(Color::Rgb(74, 222, 128)),
            description: Style::new().fg(Color::Rgb(156, 163, 175)),
            normal: Style::new().fg(Color::Rgb(229, 231, 235)),
            footer: Style::new().fg(Color::Rgb(209, 213, 219)),
            link: Style::new()
                .fg(Color::Rgb(96, 165, 250))
                .add_modifier(Modifier::UNDERLINED),
            conflict: Style::new().fg(Color::Rgb(248, 113, 107)),
        }
    }
}
