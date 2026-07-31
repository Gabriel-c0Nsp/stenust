use ratatui::Frame;
use ratatui::widgets::Paragraph;

use crate::app::model::{AppFlow, Model};
use crate::ui::screens::{
    add_entry, add_menu, conjugation_step, feminine_step, main_menu, plural_step, review_batch,
    search,
};
use crate::ui::theme::Theme;

pub fn view(model: &Model, frame: &mut Frame) {
    let theme = Theme::default();
    match model.flow {
        AppFlow::Browsing => main_menu::render(model, &theme, frame),
        AppFlow::AddMenu { .. } => add_menu::render(model, &theme, frame),
        AppFlow::AddingEntry(_) => add_entry::render(model, &theme, frame),
        AppFlow::SuggestingPlural(_) => plural_step::render(model, &theme, frame),
        AppFlow::SuggestingFeminine(_) => feminine_step::render(model, &theme, frame),
        AppFlow::ConjugatingVerb(_) => conjugation_step::render(model, &theme, frame),
        AppFlow::ReviewingBatch { .. } => review_batch::render(model, &theme, frame),
        AppFlow::Searching(_) => search::render(model, &theme, frame),
        AppFlow::ResolvingConflict => placeholder(frame),
    }
}

fn placeholder(frame: &mut Frame) {
    let area = frame.area();
    frame.render_widget(Paragraph::new("em construção - <q> para sair"), area);
}
