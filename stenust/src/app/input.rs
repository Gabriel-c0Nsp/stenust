use crossterm::event::{KeyCode, KeyEvent};

use crate::app::message::Message;
use crate::app::model::{AppFlow, Model};

pub fn map_key(model: &Model, key: KeyEvent) -> Option<Message> {
    if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
        return Some(Message::Quit);
    }

    match model.flow {
        AppFlow::Browsing => match key.code {
            KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
            KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
            KeyCode::Enter => Some(Message::MenuActivate),
            _ => None,
        },
        _ => None,
    }
}
