use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::{Model, RunningState};
use stenust::app::update::update;
use stenust::ui::view::view;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, Model::default());
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, mut model: Model) -> Result<()> {
    while model.running_state == RunningState::Running {
        terminal.draw(|frame| view(&model, frame))?;
        if let Some(message) = poll_message(&model)? {
            let (next, _effect) = update(model, message);
            model = next;
        }
    }
    Ok(())
}

fn poll_message(model: &Model) -> Result<Option<Message>> {
    if event::poll(Duration::from_millis(50))?
        && let Event::Key(key) = event::read()?
    {
        return Ok(map_key(model, key));
    }
    Ok(None)
}
