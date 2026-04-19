use ratatui::Frame;
use ratatui::text::Line;
use crate::model::Model;

pub fn view (model: &Model, frame: &mut Frame) {
    let welcome_phrase = Line::from(vec![
        "Welcome to stenust! ".into(),
        "You typed: ".into(),
        model.input.to_string().into()
    ]);

    frame.render_widget(welcome_phrase, frame.area());
}