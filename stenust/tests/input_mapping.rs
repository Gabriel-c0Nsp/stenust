use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::{AddEntryState, AppFlow, Model};
use stenust::app::text_input::EditOp;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
}

fn key_kind(code: KeyCode, kind: KeyEventKind) -> KeyEvent {
    let mut event = KeyEvent::from(code);
    event.kind = kind;
    event
}

#[test]
fn browsing_arrows_and_vim_keys_map_to_menu_navigation() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('j'))),
        Some(Message::MenuDown)
    );
    assert_eq!(map_key(&model, key(KeyCode::Up)), Some(Message::MenuUp));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('k'))),
        Some(Message::MenuUp)
    );
}

#[test]
fn enter_activates_and_q_or_esc_quit() {
    let model = Model::default();
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::MenuActivate)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::Quit)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Quit));
}

#[test]
fn unmapped_key_yields_nothing() {
    let model = Model::default();
    assert_eq!(map_key(&model, key(KeyCode::Char('z'))), None);
}

#[test]
fn non_press_key_events_are_ignored() {
    let model = Model::default();
    assert_eq!(
        map_key(&model, key_kind(KeyCode::Down, KeyEventKind::Release)),
        None
    );
    assert_eq!(
        map_key(&model, key_kind(KeyCode::Down, KeyEventKind::Repeat)),
        Some(Message::MenuDown)
    );
}

#[test]
fn add_menu_keys_navigate_and_cancel() {
    let model = Model {
        flow: AppFlow::AddMenu { selection: 0 },
        ..Model::default()
    };
    assert_eq!(map_key(&model, key(KeyCode::Down)), Some(Message::MenuDown));
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::MenuActivate)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::Quit)
    );
}

#[test]
fn add_entry_treats_q_as_a_typed_character() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Char('q'))),
        Some(Message::EditInput(EditOp::Insert('q')))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Char('a'))),
        Some(Message::EditInput(EditOp::Insert('a')))
    );
}

#[test]
fn add_entry_maps_editing_keys() {
    let model = Model {
        flow: AppFlow::AddingEntry(AddEntryState::default()),
        ..Model::default()
    };
    assert_eq!(
        map_key(&model, key(KeyCode::Backspace)),
        Some(Message::EditInput(EditOp::Backspace))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Left)),
        Some(Message::EditInput(EditOp::Left))
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Tab)),
        Some(Message::ToggleField)
    );
    assert_eq!(
        map_key(&model, key(KeyCode::Enter)),
        Some(Message::ConfirmEntry)
    );
    assert_eq!(map_key(&model, key(KeyCode::Esc)), Some(Message::Cancel));
}
