use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};

use crate::app::model::Model;
use crate::ui::theme::Theme;
use crate::ui::widgets::footer::Footer;
use crate::ui::widgets::menu::{Menu, MenuItem};
use crate::ui::widgets::title_banner::TitleBanner;

pub fn render(model: &Model, theme: &Theme, frame: &mut Frame) {
    let [
        _top_pad,
        title_area,
        _top_gap,
        menu_area,
        _bottom_gap,
        footer_area,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(TitleBanner::HEIGHT),
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(TitleBanner::new(theme), title_area);

    let items = menu_items();
    let [_indent, menu_inner] =
        Layout::horizontal([Constraint::Length(6), Constraint::Min(0)]).areas(menu_area);
    frame.render_widget(Menu::new(&items, model.menu_selection, theme), menu_inner);

    frame.render_widget(
        Footer::new(theme, model.dictionary.path(), model.dictionary.len()),
        footer_area,
    );
}

pub fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new(
            "adicionar",
            Some("adicione novas palavras ao dicionário".into()),
        ),
        MenuItem::new("buscar", None),
        MenuItem::new("sair", None),
    ]
}
