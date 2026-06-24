use ratatui::Frame;
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::ui::screens::{add_menu, main_menu};
use crate::ui::theme::Theme;

pub fn view(model: &Model, frame: &mut Frame) {
    let theme = Theme::default();
    match model.flow {
        AppFlow::Browsing => main_menu::render(model, &theme, frame),
        AppFlow::AddMenu { .. } => add_menu::render(model, &theme, frame),
        _ => placeholder(frame),
    }
}

fn placeholder(frame: &mut Frame) {
    let area = frame.area();
    frame.render_widget(Paragraph::new("em construcao - <q> para sair"), area);
}
