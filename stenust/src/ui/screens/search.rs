use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::result_list::ResultList;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};

const INDENT: u16 = 6;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::Searching(state) => state,
        _ => return,
    };

    let [_top_pad, input_area, count_area, _gap, list_area, hint_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let input_inner = indent(input_area);
    let count_inner = indent(count_area);
    let list_inner = indent(list_area);
    let hint_inner = indent(hint_area);

    frame.render_widget(
        TextInput::new(&state.query, "buscar", InputVisual::Focused, theme),
        input_inner,
    );

    let noun = if state.results.len() == 1 {
        "resultado"
    } else {
        "resultados"
    };
    frame.render_widget(
        Paragraph::new(Line::styled(
            format!("{} {noun}", state.results.len()),
            theme.description,
        )),
        count_inner,
    );

    frame.render_widget(
        ResultList::new(&model.dictionary, &state.results, state.scroll, theme),
        list_inner,
    );

    frame.render_widget(
        Paragraph::new(Line::styled("Voltar: <Esc>   Rolar: <setas>", theme.link)),
        hint_inner,
    );

    let (cx, cy) = cursor_position(input_inner, &state.query);
    frame.set_cursor_position((cx, cy));
}

fn indent(area: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let [_left, inner] =
        Layout::horizontal([Constraint::Length(INDENT), Constraint::Min(0)]).areas(area);
    inner
}
