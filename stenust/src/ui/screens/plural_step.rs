use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::suggestion_column::SuggestionColumn;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use crate::ui::widgets::title_banner::TitleBanner;

const LABEL: &str = "Sugestoes (pluralizacao):";
const HINT: &str =
    "Aceitar: <Enter> Pular: Ctrl+→ Voltar: Ctrl+← Sugestoes: Ctrl+↑/↓ Abortar: <Esc>";

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::SuggestingPlural(state) => state,
        _ => return,
    };

    let [
        _top_pad,
        title_area,
        _title_gap,
        label_area,
        _label_gap,
        columns_area,
        warn_area,
        fields_area,
        hint_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(TitleBanner::HEIGHT),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(TitleBanner::new(theme), title_area);
    frame.render_widget(
        Paragraph::new(Line::styled(LABEL, theme.description)),
        label_area,
    );

    let [steno_column, word_column] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(columns_area);

    let steno_selected = state
        .steno_candidates
        .iter()
        .position(|c| c == state.steno.value());
    let word_selected = state
        .word_candidates
        .iter()
        .position(|c| c == state.translation.value());

    frame.render_widget(
        SuggestionColumn::new(
            "[1]",
            &state.steno_candidates,
            steno_selected,
            state.focused == AddField::Steno,
            theme,
        ),
        steno_column,
    );
    frame.render_widget(
        SuggestionColumn::new(
            "[2]",
            &state.word_candidates,
            word_selected,
            state.focused == AddField::Translation,
            theme,
        ),
        word_column,
    );

    let conflict = model.conflicts.first();
    if let Some(c) = conflict {
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!("{} = {} (conflitando...)", c.steno, c.existing_translation),
                theme.conflict,
            )),
            warn_area,
        );
    }

    let [steno_area, word_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(fields_area);

    let steno_visual = if conflict.is_some() {
        InputVisual::Conflict
    } else if state.focused == AddField::Steno {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };
    let word_visual = if state.focused == AddField::Translation {
        InputVisual::Focused
    } else {
        InputVisual::Idle
    };

    frame.render_widget(
        TextInput::new(&state.steno, "esteno", steno_visual, theme),
        steno_area,
    );
    frame.render_widget(
        TextInput::new(&state.translation, "palavra", word_visual, theme),
        word_area,
    );

    frame.render_widget(Paragraph::new(Line::styled(HINT, theme.link)), hint_area);

    let (cx, cy) = match state.focused {
        AddField::Steno => cursor_position(steno_area, &state.steno),
        AddField::Translation => cursor_position(word_area, &state.translation),
    };
    frame.set_cursor_position((cx, cy));
}
