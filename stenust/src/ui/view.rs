use ratatui::Frame;
use ratatui::text::Line;
use stenust::app::model::{Model, RunningState};

pub fn view(model: &Model, frame: &mut Frame) {
    let status = match model.running_state {
        RunningState::Running => "running",
        RunningState::Done => "done",
    };
    let line = Line::from(format!(
        "stenust [{status}] entries: {}",
        model.dictionary.len()
    ));
    frame.render_widget(line, frame.area());
}
