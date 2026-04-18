mod model;
mod running_state;
mod setup;

use crate::model::Model;
use crate::running_state::RunningState;
use color_eyre::{Result};
use ratatui::widgets::Paragraph;

fn main() -> Result<()> {
    let mut model = Model::default();
    let mut terminal = setup::init();

    while model.running_state == RunningState::Running {
        terminal.draw(|frame| frame.render_widget(Paragraph::new("Welcome to Stenust"), frame.area()))?;

        if crossterm::event::read()?.is_key_press() {
            model.running_state = RunningState::Done
        }
    }

    Ok(())
}
