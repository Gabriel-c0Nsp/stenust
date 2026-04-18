mod model;
mod setup;
mod view;

use crate::model::{Model, RunningState};
use crate::view::view;
use color_eyre::Result;

fn main() -> Result<()> {
    let mut model = Model::default();
    let mut terminal = setup::init()?;

    while model.running_state == RunningState::Running {
        terminal.draw(|frame| view(&model, frame))?;

        if crossterm::event::read()?.is_key_press() {
            let new_model = Model {
                running_state: RunningState::Done,
            };
            model = new_model;
        }
    }

    Ok(())
}
