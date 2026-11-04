use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::model::{AddField, AppFlow, ConjugationState, Model, VerbStep};
use crate::ui::theme::Theme;
use crate::ui::widgets::suggestion_column::SuggestionColumn;
use crate::ui::widgets::text_input::{InputVisual, TextInput, cursor_position};
use crate::ui::widgets::title_banner::TitleBanner;

const HINT: &str = "Aceitar: <Enter>  Pular: Ctrl+→  Voltar: Ctrl+←  Campo: <Tab>  Abortar: <Esc>";
const HINT_COM_CANDIDATAS: &str =
    "Aceitar: <Enter> Pular: Ctrl+→ Voltar: Ctrl+← Sugestões: Ctrl+↑/↓ Abortar: <Esc>";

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
        Paragraph::new(Line::styled(step_label(state), theme.description)),
        label_area,
    );

    if state.word_candidates.len() > 1 {
        let [_steno_column, word_column] =
            Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(columns_area);
        let selected = state
            .word_candidates
            .iter()
            .position(|candidate| candidate == state.translation.value());
        frame.render_widget(
            SuggestionColumn::new(
                &state.word_candidates,
                selected,
                state.focused == AddField::Translation,
                theme,
            ),
            word_column,
        );
    }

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

    let hint = if state.word_candidates.len() > 1 {
        HINT_COM_CANDIDATAS
    } else {
        HINT
    };
    frame.render_widget(Paragraph::new(Line::styled(hint, theme.link)), hint_area);

    let (cx, cy) = match state.focused {
        AddField::Steno => cursor_position(steno_area, &state.steno),
        AddField::Translation => cursor_position(word_area, &state.translation),
    };
    frame.set_cursor_position((cx, cy));
}

fn step_label(state: &ConjugationState) -> String {
    let total = state.total_steps();
    let pos = (state.index + 1).min(total);
    match state.current_step() {
        Some(VerbStep::Flexao(flexao)) => format!("Flexão {pos}/{total}: {}", flexao.slot),
        Some(VerbStep::Substantivacao) => format!("Substantivação {pos}/{total}"),
        Some(VerbStep::PluralSubstantivacao) => {
            format!("Plural da substantivação {pos}/{total}")
        }
        None => String::new(),
    }
}
