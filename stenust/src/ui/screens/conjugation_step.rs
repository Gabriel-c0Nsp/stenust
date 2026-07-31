use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, Model};
use crate::ui::theme::Theme;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use crate::ui::widgets::title_banner::TitleBanner;

const HINT: &str = "Aceitar: <Enter>  Pular: Ctrl+→  Voltar: Ctrl+←  Campo: <Tab>  Abortar: <Esc>";

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let state = match &model.flow {
        AppFlow::ConjugatingVerb(state) => state,
        _ => return,
    };

    let [
        _top_pad,
        title_area,
        _title_gap,
        label_area,
        _label_gap,
        _spacer,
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

    let total = state.flexoes.len();
    let pos = (state.index + 1).min(total);
    let nome = state
        .flexoes
        .get(state.index)
        .map(|flexao| flexao.slot.as_str())
        .unwrap_or("");
    frame.render_widget(
        Paragraph::new(Line::styled(
            format!("Flexão {pos}/{total}: {nome}"),
            theme.description,
        )),
        label_area,
    );

    let conflict = model.conflicts.first();
    if let Some(conflict) = conflict {
        frame.render_widget(
            Paragraph::new(Line::styled(
                format!(
                    "{} = {} (conflitando...)",
                    conflict.steno, conflict.existing_translation
                ),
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
