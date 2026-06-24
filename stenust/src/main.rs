mod ui;

use std::time::Duration;

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;
use stenust::app::message::Message;
use stenust::app::model::{Model, RunningState};
use stenust::app::update::update;
use ui::view::view;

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
        if let Some(message) = poll_message()? {
            model = update(model, message);
        }
    }
    Ok(())
}

fn poll_message() -> Result<Option<Message>> {
    if event::poll(Duration::from_millis(50))? {
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                return Ok(Some(Message::Quit));
            }
        }
    }
    Ok(None)
}
