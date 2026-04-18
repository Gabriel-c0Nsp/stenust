use ratatui::Frame;
use ratatui::widgets::Paragraph;
use crate::model::Model;

pub fn view (model: &Model, frame: &mut Frame) {
    frame.render_widget(Paragraph::new("Welcome to Stenust"), frame.area());
}