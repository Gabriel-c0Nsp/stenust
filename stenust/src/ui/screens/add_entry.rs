use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, Model};
use crate::domain::conflict::detect_conflict;
use crate::ui::theme::Theme;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use crate::ui::widgets::title_banner::TitleBanner;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::AddingEntry(state) => state,
        _ => return,
    };

    let [
        _top_pad,
        title_area,
        _gap,
        warn_area,
        fields_area,
        hint_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(TitleBanner::HEIGHT),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(TitleBanner::new(theme), title_area);

    let conflict = detect_conflict(
        &model.dictionary,
        state.steno.value(),
        state.translation.value(),
    );

    if let Some(ref c) = conflict {
        let line = Line::styled(
            format!("{} = {} (conflitando...)", c.steno, c.existing_translation),
            theme.conflict,
        );
        frame.render_widget(Paragraph::new(line), warn_area);
    }

    let [steno_area, palavra_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(fields_area);

    let steno_visual = if conflict.is_some() {
        InputVisual::Conflict
    } else if state.focused == AddField::Steno {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };
    let palavra_visual = if state.focused == AddField::Translation {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };

    frame.render_widget(
        TextInput::new(&state.steno, "esteno", steno_visual, theme),
        steno_area,
    );
    frame.render_widget(
        TextInput::new(&state.translation, "palavra", palavra_visual, theme),
        palavra_area,
    );

    frame.render_widget(
        Paragraph::new(Line::styled("Abortar: <Esc>", theme.link)),
        hint_area,
    );

    let (cx, cy) = match state.focused {
        AddField::Steno => cursor_position(steno_area, &state.steno),
        AddField::Translation => cursor_position(palavra_area, &state.translation),
    };
    frame.set_cursor_position((cx, cy));
}
