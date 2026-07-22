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

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let selection = match model.flow {
        AppFlow::ReviewingBatch { selection, .. } => selection,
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

    frame.render_widget(
        Paragraph::new(Line::styled(header(model), theme.description)),
        indent(header_area),
    );

    let lines: Vec<Line> = model
        .pending
        .iter()
        .map(|entry| {
            Line::from(vec![
                Span::styled(quote(&entry.steno), theme.selected),
                Span::styled(": ", theme.description),
                Span::styled(quote(&entry.translation), theme.normal),
            ])
        })
        .collect();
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
        MenuItem::new("salvar", Some("grava o lote no dicionario".into())),
        MenuItem::new("voltar a editar", None),
        MenuItem::new("cancelar", None),
    ]
}

fn header(model: &Model) -> String {
    let count = model.pending.len();
    let noun = if count == 1 { "entrada" } else { "entradas" };
    match model.dictionary.path() {
        Some(path) => format!("{count} {noun} a salvar em {}:", path.display()),
        None => format!("{count} {noun} a salvar:"),
    }
}

fn indent(area: Rect) -> Rect {
    let [_left, inner] =
        Layout::horizontal([Constraint::Length(INDENT), Constraint::Min(0)]).areas(area);
    inner
}
