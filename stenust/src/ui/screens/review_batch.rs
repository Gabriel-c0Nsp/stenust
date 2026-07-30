use std::path::Path;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::domain::entry::quote;
use crate::ui::theme::Theme;
use crate::ui::widgets::menu::{Menu, MenuItem};

const INDENT: u16 = 3;
const HINT: &str = "Salvar: <Enter>   Navegar: <setas>   Cancelar: <Esc>";
const ELLIPSIS: &str = "...";

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let (selection, scroll) = match model.flow {
        AppFlow::ReviewingBatch {
            selection, scroll, ..
        } => (selection, scroll),
        _ => return,
    };

    let [
        _top_pad,
        header_area,
        _header_gap,
        list_area,
        _list_gap,
        menu_area,
        hint_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let header_width = header_area.width.saturating_sub(INDENT);
    frame.render_widget(
        Paragraph::new(Line::styled(header(model, header_width), theme.description)),
        indent(header_area),
    );

    let visible = list_area.height as usize;
    let total = model.pending.len();
    let overflow = total > visible;
    let capacity = if overflow {
        visible.saturating_sub(1)
    } else {
        visible
    };
    let start = scroll.min(total.saturating_sub(1));
    let mut lines: Vec<Line> = model
        .pending
        .iter()
        .skip(start)
        .take(capacity)
        .map(|entry| {
            Line::from(vec![
                Span::styled(quote(&entry.steno), theme.selected),
                Span::styled(": ", theme.description),
                Span::styled(quote(&entry.translation), theme.normal),
            ])
        })
        .collect();
    if overflow {
        lines.push(Line::styled(
            format!("... {total} entradas (PgUp/PgDn)"),
            theme.description,
        ));
    }
    frame.render_widget(Paragraph::new(lines), indent(list_area));

    let items = menu_items();
    frame.render_widget(Menu::new(&items, selection, theme), indent(menu_area));

    frame.render_widget(
        Paragraph::new(Line::styled(HINT, theme.link)),
        indent(hint_area),
    );
}

pub fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("salvar", Some("grava o lote no dicionário".into())),
        MenuItem::new("voltar a editar", None),
        MenuItem::new("cancelar", None),
    ]
}

fn header(model: &Model, width: u16) -> String {
    let count = model.pending.len();
    let noun = if count == 1 { "entrada" } else { "entradas" };
    let text = match model.dictionary.path() {
        Some(path) => format!("{count} {noun} a salvar em {}:", abbreviate_home(path)),
        None => format!("{count} {noun} a salvar:"),
    };
    truncate_left(&text, width as usize)
}

fn abbreviate_home(path: &Path) -> String {
    let Some(home) = dirs::home_dir() else {
        return path.display().to_string();
    };
    let Ok(rest) = path.strip_prefix(&home) else {
        return path.display().to_string();
    };
    let rest_display = rest.display().to_string();
    if rest_display.is_empty() {
        "~".to_string()
    } else {
        format!("~{}{rest_display}", std::path::MAIN_SEPARATOR)
    }
}

fn truncate_left(text: &str, width: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= width {
        return text.to_string();
    }

    let ellipsis_len = ELLIPSIS.chars().count();
    if width <= ellipsis_len {
        let start = chars.len() - width;
        return chars[start..].iter().collect();
    }

    let tail_len = width - ellipsis_len;
    let start = chars.len() - tail_len;
    format!("{ELLIPSIS}{}", chars[start..].iter().collect::<String>())
}

fn indent(area: Rect) -> Rect {
    let [_left, inner] =
        Layout::horizontal([Constraint::Length(INDENT), Constraint::Min(0)]).areas(area);
    inner
}
