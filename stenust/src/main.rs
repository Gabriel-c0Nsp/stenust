mod model;
mod terminal_setup;
mod update;
mod view;

use crate::model::{Model, RunningState};
use crate::view::view;
use color_eyre::Result;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut model = Model::default();
    let mut terminal = terminal_setup::init_terminal()?;

    loop {
        match model.running_state {
            RunningState::Done => {
                terminal_setup::restore_terminal()?;
                break;
            }
            RunningState::Running => {
                terminal.draw(|frame| view(&model, frame))?;

                if crossterm::event::read()?.is_key_press() {
                    let new_model = Model {
                        running_state: RunningState::Done,
                    };
                    model = new_model;
                }
            }
        }
    }
    Ok(())
}
