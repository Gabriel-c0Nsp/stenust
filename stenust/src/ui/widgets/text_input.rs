use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Span;
use ratatui::widgets::{Block, BorderType, Paragraph, Widget};

use crate::app::text_input::TextInput as TextInputState;
use crate::ui::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputVisual {
    Idle,
    Focused,
    Conflict,
}

pub struct TextInput<'a> {
    state: &'a TextInputState,
    label: &'a str,
    visual: InputVisual,
    theme: &'a Theme,
}

impl<'a> TextInput<'a> {
    pub fn new(
        state: &'a TextInputState,
        label: &'a str,
        visual: InputVisual,
        theme: &'a Theme,
    ) -> Self {
        Self {
            state,
            label,
            visual,
            theme,
        }
    }
}

impl Widget for TextInput<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border_style = match self.visual {
            InputVisual::Idle => self.theme.normal,
            InputVisual::Focused => self.theme.selected,
            InputVisual::Conflict => self.theme.conflict,
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title(self.label);
        Paragraph::new(self.state.value())
            .block(block)
            .render(area, buf);
    }
}

pub fn cursor_position(area: Rect, state: &TextInputState) -> (u16, u16) {
    let prefix = &state.value()[..state.cursor_byte()];
    let width = Span::raw(prefix).width() as u16;
    let max_x = area.x + area.width.saturating_sub(2);
    let x = (area.x + 1 + width).min(max_x);
    (x, area.y + 1)
}
