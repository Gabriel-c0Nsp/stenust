use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::domain::dictionary::Dictionary;
use crate::domain::entry::quote;
use crate::domain::steno::StenoForm;
use crate::ui::theme::Theme;

pub struct ResultList<'a> {
    dictionary: &'a Dictionary,
    results: &'a [usize],
    scroll: usize,
    form: StenoForm,
    theme: &'a Theme,
}

impl<'a> ResultList<'a> {
    pub fn new(
        dictionary: &'a Dictionary,
        results: &'a [usize],
        scroll: usize,
        form: StenoForm,
        theme: &'a Theme,
    ) -> Self {
        Self {
            dictionary,
            results,
            scroll,
            form,
            theme,
        }
    }
}

impl Widget for ResultList<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if self.results.is_empty() {
            Paragraph::new(Line::styled("nenhum resultado", self.theme.description))
                .render(area, buf);
            return;
        }

        let entries = self.dictionary.entries();
        let start = self.scroll.min(self.results.len());
        let end = start
            .saturating_add(area.height as usize)
            .min(self.results.len());

        let lines: Vec<Line> = self.results[start..end]
            .iter()
            .filter_map(|&index| entries.get(index).map(|entry| (index, entry)))
            .map(|(index, entry)| {
                Line::from(vec![
                    Span::styled(format!("{:>5} ", index + 2), self.theme.description),
                    Span::styled("│ ", self.theme.description),
                    Span::styled(quote(&self.form.display(&entry.steno)), self.theme.selected),
                    Span::styled(": ", self.theme.description),
                    Span::styled(quote(&entry.translation), self.theme.normal),
                ])
            })
            .collect();

        Paragraph::new(lines).render(area, buf);
    }
}
