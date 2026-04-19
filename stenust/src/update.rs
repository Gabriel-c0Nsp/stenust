use crate::model::RunningState;
use crate::model::{Message, Model};

pub fn handle_messages(model: Model, message: Message) -> Model {
    match message {
        Message::HandleInput(input) => handle_input(model, input),
    }
}

pub fn handle_input(model: Model, input: char) -> Model {
    match input {
        'q' => Model {
            running_state: RunningState::Done,
            ..model
        },
        'a' => Model {
            input: 'a',
            ..model
        },
        _ => model,
    }
}
