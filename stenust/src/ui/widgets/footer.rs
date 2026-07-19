use std::path::Path;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::ui::theme::Theme;

const AUTHOR: &str = "Gabriel-c0Nsp";
const AUTHOR_URL: &str = "https://github.com/Gabriel-c0Nsp/stenust";
const CREDITS_PREFIX: &str = "considere deixar uma estrela :)   ";
const CREDITS_GAP: &str = "   ";
const HYPERLINK_CLOSE: &str = "\x1b]8;;\x07";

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
        let suffix = format!("{CREDITS_GAP}v{version}");
        let credits_width = (CREDITS_PREFIX.len() + AUTHOR.len() + suffix.len()) as u16;
        let credits = Line::from(vec![
            Span::styled(CREDITS_PREFIX, self.theme.footer),
            Span::styled(AUTHOR, self.theme.link),
            Span::styled(suffix, self.theme.footer),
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
        hyperlink_author(buf, credits_area, credits_width);

        if let Some(line) = dictionary_line {
            Paragraph::new(line).render(dictionary_area, buf);
        }
    }
}

fn hyperlink_author(buf: &mut Buffer, area: Rect, credits_width: u16) {
    if area.height == 0 || area.width < credits_width {
        return;
    }

    let y = area.y;
    let author_x = area.x + area.width - credits_width + CREDITS_PREFIX.len() as u16;
    let after_author_x = author_x + AUTHOR.len() as u16;

    // Ratatui measures a cell by its whole symbol, so a symbol carrying an escape
    // sequence makes it skip the next cell. Each patched symbol therefore has to
    // carry the character it displaces. `tests/footer_terminal_output.rs` asserts
    // the bytes that actually reach the terminal, and fails if this changes.
    buf[(author_x, y)].set_symbol(&format!("\x1b]8;;{AUTHOR_URL}\x07{}", &AUTHOR[..2]));
    buf[(after_author_x, y)].set_symbol(&format!("{HYPERLINK_CLOSE}{}", &CREDITS_GAP[..2]));
}
