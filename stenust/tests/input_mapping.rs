use crossterm::event::{KeyCode, KeyEvent};
use stenust::app::input::map_key;
use stenust::app::message::Message;
use stenust::app::model::Model;

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::from(code)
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
