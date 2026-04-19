mod model;
mod terminal_setup;
mod update;
mod view;


use std::time::Duration;
use crate::model::{Message, Model, RunningState};
use crate::view::view;
use color_eyre::Result;
use crossterm::event;
use crossterm::event::{poll, Event, KeyCode};

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut model = Model::default();
    let mut terminal = terminal_setup::init_terminal()?;

    loop {
        if let Some(ch) = get_input() {
            model = update::handle_messages(model, Message::HandleInput(ch));
        }

        match model.running_state {
            RunningState::Running => {
                terminal.draw(|frame| view(&model, frame))?;
            }
            RunningState::Done => {
                terminal_setup::restore_terminal()?;
                break;
            }
        }
    }    Ok(())
}

// Only for testing purposes
fn get_input() -> Option<char> {
    if poll(Duration::from_millis(50)).ok()? {
        if let Event::Key(event) = event::read().ok()? {
            if let KeyCode::Char(c) = event.code {
                return Some(c);
            }
        }
    }
    None
}