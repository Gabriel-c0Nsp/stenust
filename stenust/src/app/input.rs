use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::message::Message;
use crate::app::model::{AppFlow, Model};
use crate::app::text_input::EditOp;

pub fn map_key(model: &Model, key: KeyEvent) -> Option<Message> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    match model.flow {
        AppFlow::Browsing => map_menu_key(key),
        AppFlow::AddMenu { .. } => map_add_menu_key(key),
        AppFlow::AddingEntry(_) => map_add_entry_key(key),
        AppFlow::SuggestingPlural(_) => map_plural_key(key),
        AppFlow::SuggestingFeminine(_) => map_feminine_key(key),
        AppFlow::ConjugatingVerb(_) => map_conjugation_key(key),
        AppFlow::ReviewingBatch { .. } => map_review_key(key),
        AppFlow::Searching(_) => map_search_key(key),
        AppFlow::ResolvingConflict => map_menu_key(key),
    }
}

fn map_menu_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => Some(Message::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
        KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
        KeyCode::Enter => Some(Message::MenuActivate),
        _ => None,
    }
}

fn map_add_menu_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Char('q') => Some(Message::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
        KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
        KeyCode::Enter => Some(Message::MenuActivate),
        _ => None,
    }
}

fn map_add_entry_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::ConfirmEntry),
        KeyCode::Tab => Some(Message::ToggleField),
        KeyCode::Backspace => Some(Message::EditInput(EditOp::Backspace)),
        KeyCode::Delete => Some(Message::EditInput(EditOp::Delete)),
        KeyCode::Left => Some(Message::EditInput(EditOp::Left)),
        KeyCode::Right => Some(Message::EditInput(EditOp::Right)),
        KeyCode::Home => Some(Message::EditInput(EditOp::Home)),
        KeyCode::End => Some(Message::EditInput(EditOp::End)),
        KeyCode::Char(c) => Some(Message::EditInput(EditOp::Insert(c))),
        _ => None,
    }
}

fn map_search_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Tab => Some(Message::ToggleStenoForm),
        KeyCode::Up => Some(Message::ScrollUp),
        KeyCode::Down => Some(Message::ScrollDown),
        KeyCode::PageUp => Some(Message::ScrollPageUp),
        KeyCode::PageDown => Some(Message::ScrollPageDown),
        KeyCode::Backspace => Some(Message::EditInput(EditOp::Backspace)),
        KeyCode::Delete => Some(Message::EditInput(EditOp::Delete)),
        KeyCode::Left => Some(Message::EditInput(EditOp::Left)),
        KeyCode::Right => Some(Message::EditInput(EditOp::Right)),
        KeyCode::Home => Some(Message::EditInput(EditOp::Home)),
        KeyCode::End => Some(Message::EditInput(EditOp::End)),
        KeyCode::Char(c) => Some(Message::EditInput(EditOp::Insert(c))),
        _ => None,
    }
}

fn map_review_key(key: KeyEvent) -> Option<Message> {
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Up | KeyCode::Char('k') => Some(Message::MenuUp),
        KeyCode::Down | KeyCode::Char('j') => Some(Message::MenuDown),
        KeyCode::Enter => Some(Message::MenuActivate),
        KeyCode::PageUp => Some(Message::ScrollPageUp),
        KeyCode::PageDown => Some(Message::ScrollPageDown),
        _ => None,
    }
}

fn map_conjugation_key(key: KeyEvent) -> Option<Message> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipConjugacao),
            KeyCode::Left => Some(Message::PreviousConjugacao),
            KeyCode::Down => Some(Message::NextSuggestion),
            KeyCode::Up => Some(Message::PreviousSuggestion),
            _ => None,
        };
    }
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::AdvanceConjugacao),
        KeyCode::Tab => Some(Message::ToggleField),
        KeyCode::Backspace => Some(Message::EditInput(EditOp::Backspace)),
        KeyCode::Delete => Some(Message::EditInput(EditOp::Delete)),
        KeyCode::Left => Some(Message::EditInput(EditOp::Left)),
        KeyCode::Right => Some(Message::EditInput(EditOp::Right)),
        KeyCode::Home => Some(Message::EditInput(EditOp::Home)),
        KeyCode::End => Some(Message::EditInput(EditOp::End)),
        KeyCode::Char(c) => Some(Message::EditInput(EditOp::Insert(c))),
        _ => None,
    }
}

fn map_feminine_key(key: KeyEvent) -> Option<Message> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipFeminino),
            KeyCode::Left => Some(Message::PreviousFeminino),
            _ => None,
        };
    }
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::AdvanceFeminino),
        KeyCode::Tab => Some(Message::ToggleField),
        KeyCode::Backspace => Some(Message::EditInput(EditOp::Backspace)),
        KeyCode::Delete => Some(Message::EditInput(EditOp::Delete)),
        KeyCode::Left => Some(Message::EditInput(EditOp::Left)),
        KeyCode::Right => Some(Message::EditInput(EditOp::Right)),
        KeyCode::Home => Some(Message::EditInput(EditOp::Home)),
        KeyCode::End => Some(Message::EditInput(EditOp::End)),
        KeyCode::Char(c) => Some(Message::EditInput(EditOp::Insert(c))),
        _ => None,
    }
}

fn map_plural_key(key: KeyEvent) -> Option<Message> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return match key.code {
            KeyCode::Right => Some(Message::SkipFlexao),
            KeyCode::Left => Some(Message::PreviousFlexao),
            KeyCode::Down => Some(Message::NextSuggestion),
            KeyCode::Up => Some(Message::PreviousSuggestion),
            _ => None,
        };
    }
    match key.code {
        KeyCode::Esc => Some(Message::Cancel),
        KeyCode::Enter => Some(Message::AdvanceFlexao),
        KeyCode::Tab => Some(Message::ToggleField),
        KeyCode::Backspace => Some(Message::EditInput(EditOp::Backspace)),
        KeyCode::Delete => Some(Message::EditInput(EditOp::Delete)),
        KeyCode::Left => Some(Message::EditInput(EditOp::Left)),
        KeyCode::Right => Some(Message::EditInput(EditOp::Right)),
        KeyCode::Home => Some(Message::EditInput(EditOp::Home)),
        KeyCode::End => Some(Message::EditInput(EditOp::End)),
        KeyCode::Char(c) => Some(Message::EditInput(EditOp::Insert(c))),
        _ => None,
    }
}
