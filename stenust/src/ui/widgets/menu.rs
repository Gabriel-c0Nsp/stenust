use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

pub struct MenuItem {
    pub label: String,
    pub description: Option<String>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, description: Option<String>) -> Self {
        Self {
            label: label.into(),
            description,
        }
    }
}

pub struct Menu<'a> {
    items: &'a [MenuItem],
    selected: usize,
    theme: &'a Theme,
}

impl<'a> Menu<'a> {
    pub fn new(items: &'a [MenuItem], selected: usize, theme: &'a Theme) -> Self {
        Self {
            items,
            selected,
            theme,
        }
    }
}

impl Widget for Menu<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let lines: Vec<Line> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let active = index == self.selected;
                let (prefix, label_style) = if active {
                    ("> ", self.theme.selected)
                } else {
                    ("  ", self.theme.normal)
                };
                let mut spans = vec![
                    Span::styled(prefix, self.theme.selected),
                    Span::styled(item.label.clone(), label_style),
                ];
                if active {
                    if let Some(description) = &item.description {
                        spans.push(Span::raw("    "));
                        spans.push(Span::styled(description.clone(), self.theme.description));
                    }
                }
                Line::from(spans)
            })
            .collect();

        Paragraph::new(lines).render(area, buf);
    }
}
